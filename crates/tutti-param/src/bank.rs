//! A bank of params: many cells of which a reader learns which were written.
//!
//! A write stores the value twice, as the app's and as the cell's, then sets the cell's bit in a
//! word of 64 and, above it, one bit a word of the level below, up to one word. A drain walks down
//! the set bits only, so its cost follows the number of written cells and the depth of the tree,
//! not the number of cells.
//!
//! Only writes of the app store the app's value and set the bottom bits. What the reader alone
//! knows is its own, with no atomics: the cells it was asked to send again, when each cell was
//! last accepted, and where the next drain begins.
//!
//! The reader's [`follow`](ParamWrites::follow) writes the cell and nothing else. A write of the
//! app at the same moment may be under it, so a drain puts the app's value back in the cell of
//! every write it gives out. Each write sets its bit after it stores, and only the reader drains,
//! so a drain that comes after a follow finds the bit of any write the follow covered.
//!
//! [`store_if_unchanged`](ParamCell::store_if_unchanged) is a write that swaps the app's value
//! and then the cell's, each only from what was seen, and gives way where the second fails.

use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::fmt;
use core::sync::atomic::Ordering;
// Not loom's: it numbers the readers and is no part of the protocol.
use core::sync::atomic::AtomicU64 as Counter;

use crate::share::CellStorage;
#[cfg(feature = "notify")]
use crate::sync::fence;
use crate::sync::{AtomicF64, AtomicU64};
use crate::{Param, ParamCell, ParamValue, SeenValue};

const BITS: usize = u64::BITS as usize;

/// The number of the next reader, which its stamps carry.
static READERS: Counter = Counter::new(0);

/// Creates a bank of one cell for each value of `values`, and the one reader of its writes.
///
/// The cells are numbered from 0 in the order of `values`, which are stored numbers, as
/// [`ParamValue::to_cell`] returns them. The [`ParamBank`] hands out the cells; the
/// [`ParamWrites`] says which were written. Allocates.
///
/// # Panics
///
/// If there are more than [`u32::MAX`] values.
///
/// # Examples
///
/// ```
/// use tutti_param::bank;
/// use tutti_units::Hz;
///
/// let (params, mut writes) = bank((0..3000).map(|_| 440.0));
/// let cutoff = params.param::<Hz>(7).expect("there are 3000");
///
/// cutoff.store(Hz::new(880.0));
///
/// let mut written = Vec::new();
/// writes.drain(|index, value| {
///     written.push((index, value));
///     true
/// });
/// assert_eq!(written, [(7, 880.0)]);
/// ```
#[must_use]
pub fn bank(values: impl IntoIterator<Item = f64>) -> (ParamBank, ParamWrites) {
    let values: Vec<f64> = values.into_iter().collect();
    let len = values.len();
    assert!(
        u32::try_from(len).is_ok(),
        "a bank has u32::MAX cells at most"
    );
    let leaves = len.div_ceil(BITS).max(1);
    let zeroes = |count: usize| (0..count).map(|_| AtomicU64::new(0)).collect::<Box<[_]>>();
    // At least one level above the leaves, for what the reader sends again.
    let mut above = Vec::new();
    let mut words = leaves;
    loop {
        words = words.div_ceil(BITS);
        above.push(zeroes(words));
        if words == 1 {
            break;
        }
    }
    let marks = Arc::new(Marks {
        written: zeroes(leaves),
        above: above.into(),
        #[cfg(feature = "notify")]
        notifier: Default::default(),
    });
    let records: Arc<[Arc<Record>]> = values
        .iter()
        .enumerate()
        .map(|(index, &value)| {
            Arc::new(Record {
                value: Arc::new(CellStorage::new(value)),
                app: AtomicF64::new(value),
                marks: Arc::clone(&marks),
                index,
            })
        })
        .collect();
    let params = ParamBank {
        marks,
        records: Arc::clone(&records),
    };
    let writes = ParamWrites {
        bank: params.clone(),
        again: alloc::vec![0; leaves].into(),
        accepted: alloc::vec![0; len].into(),
        drains: 0,
        start: 0,
        reader: READERS.fetch_add(1, Ordering::Relaxed),
        forgotten: 0,
    };
    (params, writes)
}

/// The cells of a [`bank`]: it hands them out as [`Param`]s or [`ParamCell`]s.
///
/// A store to one of them, or to a clone of it, is a *write*, which the bank's [`ParamWrites`]
/// reports. A clone of the bank is the same bank.
///
/// [`Param::make_unique`] and [`ParamCell::to_unshared`] make a new cell that is in no bank, so
/// stores to it are not reported. A cell of no bank that is made to
/// [share](ParamCell::share_with) the value of one of these is the other way round: its stores are
/// writes of that cell.
///
/// # Real-time use
///
/// A write never locks, waits or allocates, so the audio thread may write, as a node does that
/// turns a signal into a setting. [`param`](Self::param) and [`cell`](Self::cell) change a
/// reference count, and dropping the last holder of a bank frees it: do these elsewhere.
///
/// Every write counts, also of the value the cell had: a node that stores a setting each block
/// has it given to the reader each block. See [`ParamWrites::drain`].
///
/// # Examples
///
/// See [`bank`].
#[derive(Clone)]
pub struct ParamBank {
    marks: Arc<Marks>,
    records: Arc<[Arc<Record>]>,
}

impl ParamBank {
    /// Returns the number of cells.
    ///
    /// ```
    /// let (params, _writes) = tutti_param::bank([0.0, 0.5]);
    /// assert_eq!(params.len(), 2);
    /// ```
    #[must_use]
    pub fn len(&self) -> usize {
        self.records.len()
    }

    /// Returns `true` if the bank has no cell.
    ///
    /// ```
    /// let (params, _writes) = tutti_param::bank([]);
    /// assert!(params.is_empty());
    /// ```
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    /// Returns the cell `index` with a unit, or `None` if there is none. See [`bank`] for an
    /// example.
    #[must_use]
    pub fn param<V: ParamValue>(&self, index: usize) -> Option<Param<V>> {
        self.records
            .get(index)
            .map(|record| Param::recorded(Arc::clone(record)))
    }

    /// Returns the cell `index` as a number, or `None` if there is none.
    ///
    /// ```
    /// use core::sync::atomic::Ordering;
    ///
    /// let (params, _writes) = tutti_param::bank([0.5]);
    /// assert_eq!(params.cell(0).map(|cell| cell.load(Ordering::Acquire)), Some(0.5));
    /// assert!(params.cell(1).is_none());
    /// ```
    #[must_use]
    pub fn cell(&self, index: usize) -> Option<ParamCell> {
        self.records
            .get(index)
            .map(|record| ParamCell::recorded(Arc::clone(record)))
    }

    /// Returns `true` if something may be waiting for the reader: a write, a cell to
    /// [send again](ParamWrites::resend), or one it refused. It costs one load.
    ///
    /// It can say `false` for a write that is still being made, whose notification comes after,
    /// and, asked from a thread other than the reader's, while a drain is going through the
    /// cells.
    ///
    /// ```
    /// use tutti_param::tutti_units::Hz;
    ///
    /// let (params, mut writes) = tutti_param::bank([440.0]);
    /// assert!(!params.has_writes());
    /// params.param::<Hz>(0).expect("one").store(Hz::new(1.0));
    /// assert!(params.has_writes());
    /// writes.drain(|_, _| true);
    /// assert!(!params.has_writes());
    /// ```
    #[must_use]
    pub fn has_writes(&self) -> bool {
        self.marks.top().load(Ordering::Acquire) != 0
    }
}

impl fmt::Debug for ParamBank {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ParamBank")
            .field("len", &self.len())
            .field("has_writes", &self.has_writes())
            .finish()
    }
}

/// The one reader of a [`bank`]'s writes.
///
/// There is one, and what changes the bank's state takes `&mut self`: that is what keeps a write
/// of the app from being lost to a [`follow`](Self::follow). To use it from two threads, such as
/// the audio thread and one that serves while no audio runs, put it behind a lock of its own,
/// which the audio thread only tries, and hold the lock for a drain or a follow, not for a block.
///
/// # Real-time use
///
/// [`drain`](Self::drain), [`follow`](Self::follow), [`resend`](Self::resend),
/// [`forget_writes`](Self::forget_writes), [`stamp`](Self::stamp) and
/// [`is_written`](Self::is_written) and [`is_newer`](Self::is_newer) never lock, wait or
/// allocate.
///
/// # Examples
///
/// A device with knobs of its own turns one: the cell follows, and is not reported back to the
/// device. A write of the app that the device does not have yet wins.
///
/// ```
/// use tutti_param::bank;
/// use tutti_units::Hz;
///
/// let (params, mut writes) = bank([440.0, 440.0]);
/// let (first, second) = (params.param::<Hz>(0).unwrap(), params.param::<Hz>(1).unwrap());
///
/// let stamp = writes.stamp(); // the device is asked for its values
/// second.store(Hz::new(100.0)); // the app
/// assert!(writes.follow(0, 880.0, stamp)); // the device
/// assert!(!writes.follow(1, 880.0, stamp)); // the app wins
///
/// assert_eq!((first.load(), second.load()), (Hz::new(880.0), Hz::new(100.0)));
/// let mut to_device = Vec::new();
/// writes.drain(|index, value| {
///     to_device.push((index, value));
///     true
/// });
/// assert_eq!(to_device, [(1, 100.0)]);
/// ```
pub struct ParamWrites {
    bank: ParamBank,
    /// The cells to send again, a bit each.
    again: Box<[u64]>,
    /// The number of the drain that last accepted each cell; 0 is none.
    accepted: Box<[u64]>,
    drains: u64,
    /// Where the next drain begins.
    start: usize,
    reader: u64,
    /// A stamp from before this drain number is too old for every cell.
    forgotten: u64,
}

/// A moment of a [`ParamWrites`], which [`follow`](ParamWrites::follow) is given: see
/// [`stamp`](ParamWrites::stamp). It means something only to the reader it came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Stamp {
    reader: u64,
    drain: u64,
}

impl ParamWrites {
    /// Returns the bank whose writes these are.
    #[must_use]
    pub fn bank(&self) -> &ParamBank {
        &self.bank
    }

    /// Calls `accept` with the index and the value of each cell that was written, or is to be
    /// [sent again](Self::resend), and has not been accepted since.
    ///
    /// A cell written twice is given once, with the later value. The cell holds the value given,
    /// also where a [`follow`](Self::follow) had written over it at the same moment as the app.
    ///
    /// Where `accept` returns `false`, as when there is no room to send the value, the cell stays
    /// written and is given again by a later drain. **No notification comes for it**: the caller
    /// has to drain again of its own accord.
    ///
    /// Cells are given in ascending order, going round from a starting point: the first cell the
    /// last drain refused, or, if that one was the first it offered and it accepted others, the
    /// next one it refused. So no cell waits for ever, also where values need different amounts of
    /// room and one needs more than there is, provided that each drain begins with the whole room
    /// and `accept` takes whatever still fits, also after it has refused one. A cell that fits is
    /// then accepted within as many drains as there are cells being written. An `accept` that takes
    /// nothing more once it has refused one breaks this: a value that never fits then keeps every
    /// cell behind it waiting.
    ///
    /// Every write counts, also of the value the cell had: a node that stores each block is given
    /// each block. To send less, compare in `accept` with what was last sent.
    ///
    /// The cost follows the number of cells given, not the number of cells; with none written it
    /// is one load. A write made while it runs is given by this drain or a later one.
    ///
    /// See [`bank`] for an example.
    pub fn drain(&mut self, mut accept: impl FnMut(usize, f64) -> bool) {
        if self.bank.marks.top().load(Ordering::Acquire) == 0 {
            return;
        }
        self.drains += 1;
        let len = self.bank.len();
        let start = core::mem::take(&mut self.start);
        let mut refused = [None; 2];
        let mut is_first_offered_refused = None;
        let mut has_accepted = false;
        for cells in [start..len, 0..start] {
            if !cells.is_empty() {
                let top = self.bank.marks.above.len() - 1;
                self.walk(top, 0, &cells, &mut |index, value, is_accepted| {
                    *is_accepted = accept(index, value);
                    is_first_offered_refused.get_or_insert(!*is_accepted);
                    if *is_accepted {
                        has_accepted = true;
                    } else if let Some(free) = refused.iter_mut().find(|cell| cell.is_none()) {
                        *free = Some(index);
                    }
                });
            }
        }
        // A cell that is refused with all the room there is gives its turn to the next.
        let [first, second] = refused;
        let next = match second {
            Some(_) if is_first_offered_refused == Some(true) && has_accepted => second,
            _ => first,
        };
        self.start = next.unwrap_or(0);
    }

    /// Goes down the set bits of the word `at` of `level` that lead to a cell of `cells`.
    fn walk(
        &mut self,
        level: usize,
        at: usize,
        cells: &core::ops::Range<usize>,
        give: &mut impl FnMut(usize, f64, &mut bool),
    ) {
        let marks = Arc::clone(&self.bank.marks);
        let word = &marks.above[level][at];
        // The cells under one bit of this level.
        let under = BITS.saturating_pow(level as u32 + 1);
        let mut bits = word.load(Ordering::Acquire);
        while bits != 0 {
            let bit = bits.trailing_zeros() as usize;
            bits &= bits - 1;
            let child = at * BITS + bit;
            let first = child.saturating_mul(under);
            if first >= cells.end || first.saturating_add(under) <= cells.start {
                continue;
            }
            // Cleared before the words under it are read, and set again if any of them keeps a
            // bit, or if `accept` panics.
            word.fetch_and(!(1 << bit), Ordering::AcqRel);
            let back = SetAgain {
                word,
                mask: 1 << bit,
            };
            let is_left = match level.checked_sub(1) {
                Some(below) => {
                    self.walk(below, child, cells, give);
                    marks.above[below][child].load(Ordering::Acquire) != 0
                }
                None => {
                    self.take(child, cells, give);
                    marks.written[child].load(Ordering::Acquire) != 0 || self.again[child] != 0
                }
            };
            if !is_left {
                core::mem::forget(back);
            }
        }
    }

    /// Gives the cells of `cells` that the leaf word `at` has.
    fn take(
        &mut self,
        at: usize,
        cells: &core::ops::Range<usize>,
        give: &mut impl FnMut(usize, f64, &mut bool),
    ) {
        let first = at * BITS;
        let from = cells.start.saturating_sub(first).min(BITS);
        let to = cells.end.saturating_sub(first).min(BITS);
        let mask = below(to) & !below(from);
        let marks = &*self.bank.marks;
        let mut taken = Taken {
            written: &marks.written[at],
            app: marks.written[at].fetch_and(!mask, Ordering::AcqRel) & mask,
            again: self.again[at] & mask,
            keep: &mut self.again[at],
        };
        *taken.keep &= !mask;
        let mut left = taken.app | taken.again;
        while left != 0 {
            let bit = 1 << left.trailing_zeros();
            let index = first + left.trailing_zeros() as usize;
            left &= left - 1;
            let Some(record) = self.bank.records.get(index) else {
                continue;
            };
            // A write of the app is given as the app's. A cell to send again is given as it is,
            // and if a write of the app is under it, that write's bit brings it here once more.
            let value = if taken.app & bit != 0 {
                record.put_back()
            } else {
                record.value.value.load(Ordering::Acquire)
            };
            let mut is_accepted = false;
            give(index, value, &mut is_accepted);
            if is_accepted {
                taken.app &= !bit;
                taken.again &= !bit;
                self.accepted[index] = self.drains;
            }
        }
    }

    /// Returns the present moment, to give to [`follow`](Self::follow) with a value: a value of a
    /// cell that is accepted after the stamp makes that value too old for the cell.
    ///
    /// Which stamp goes with a value says what the other side had seen when it spoke:
    ///
    /// - **A value you asked for**: the stamp taken as you asked, after sending what had been
    ///   drained. Follow answers in the order you asked.
    /// - **A value that comes unasked**, such as from a knob turned on a device: the stamp of the
    ///   last moment the other side is known to have caught up with. That is the stamp taken
    ///   after a drain, once the other side has answered for its values, as by saying that it has
    ///   processed the block they were in. Take what it says in the order it says it.
    ///
    /// A stamp taken as an unasked value arrives is wrong: it never refuses, and a value that
    /// crossed one of the app's on the way stays in the cell while the other side has the app's.
    ///
    /// If [`follow`](Self::follow) then returns `false` and the cell is not
    /// [written](Self::is_written), ask the other side for the value: the two may differ. (Ask only
    /// for a cell that the bank has: for any other, `follow` always returns `false`.)
    ///
    /// ```
    /// use tutti_param::tutti_units::Normalized;
    ///
    /// let (params, mut writes) = tutti_param::bank([0.0]);
    /// let gain = params.param::<Normalized>(0).expect("one");
    /// let caught_up = writes.stamp(); // the device has all that was sent
    ///
    /// gain.store(Normalized::MAX);
    /// writes.drain(|_, _| true); // 1.0 is on its way
    /// let sent = writes.stamp();
    ///
    /// // A knob said 0.4 before the 1.0 got there.
    /// assert!(!writes.follow(0, 0.4, caught_up));
    /// assert!(!writes.is_written(0)); // so ask the device what it has
    /// let asked = writes.stamp();
    ///
    /// let caught_up = sent; // the device answers for the 1.0
    /// assert!(writes.follow(0, 1.0, asked)); // and then for the question
    /// assert!(writes.follow(0, 0.4, caught_up)); // a knob turned after that
    /// ```
    #[must_use]
    pub fn stamp(&self) -> Stamp {
        Stamp {
            reader: self.reader,
            drain: self.drains,
        }
    }

    /// Writes into the cell `index` a value that comes from elsewhere than the app, such as from
    /// the device that the drained values go to. It is not a write: no drain reports it and no
    /// notifier hears of it.
    ///
    /// `since` is a [stamp](Self::stamp) that says what the other side had seen when it gave the
    /// value; see there which one to take. Returns `false`, and leaves the cell:
    ///
    /// - if the cell [is written](Self::is_written) and not yet accepted: the app's value is on
    ///   its way and wins;
    /// - if a value of it was accepted after `since`, or [`forget_writes`](Self::forget_writes)
    ///   was called after it: then ask the other side again;
    /// - if `since` is another reader's, or there is no such cell.
    ///
    /// A write made at the same moment as this call wins: this call returns `true` or `false`,
    /// and the next drain gives the app's value and puts it in the cell.
    ///
    /// To ask only whether it would refuse, use [`is_newer`](Self::is_newer).
    ///
    /// See [`ParamWrites`](Self#examples) and [`stamp`](Self::stamp) for examples.
    pub fn follow(&mut self, index: usize, value: f64, since: Stamp) -> bool {
        let Some(record) = self.bank.records.get(index) else {
            return false;
        };
        if self.is_newer(index, since) {
            return false;
        }
        record.value.value.store(value, Ordering::Release);
        true
    }

    /// Returns `true` if the app's value of the cell `index` may be newer than what was known at
    /// the stamp `than`.
    ///
    /// Use it to choose between a value from elsewhere and the app's, without changing the cell:
    /// it is `true` exactly where [`follow`](Self::follow) with that stamp would refuse a cell of
    /// the bank. That is where:
    ///
    /// - the cell [is written](Self::is_written) and not yet accepted;
    /// - a value of it was accepted after the stamp;
    /// - [`forget_writes`](Self::forget_writes) was called after the stamp. Then it is `true` for
    ///   every cell, also one that was never written;
    /// - the stamp is another reader's.
    ///
    /// Returns `false` for a cell the bank does not have, although `follow` refuses that too.
    ///
    /// ```
    /// use tutti_param::tutti_units::Normalized;
    ///
    /// let (params, mut writes) = tutti_param::bank([0.0, 0.0]);
    /// let saved = writes.stamp(); // the device's state is saved
    /// params.param::<Normalized>(1).expect("two").store(Normalized::MAX);
    ///
    /// assert!(!writes.is_newer(0, saved)); // the saved value of this cell is good
    /// assert!(writes.is_newer(1, saved)); // this one was set since
    /// writes.drain(|_, _| true);
    /// assert!(writes.is_newer(1, saved)); // accepted, and still newer than the stamp
    /// assert!(!writes.is_newer(2, saved)); // no such cell
    /// ```
    #[must_use]
    pub fn is_newer(&self, index: usize, than: Stamp) -> bool {
        index < self.bank.len()
            && (than.reader != self.reader
                || than.drain < self.forgotten
                || self.accepted[index] > than.drain
                || self.is_written(index))
    }

    /// Forgets every write and [`resend`](Self::resend) that no drain has accepted, and makes
    /// every [stamp](Self::stamp) taken before too old. For when the other side is about to have
    /// all its values replaced, as by restoring a preset, which what the app wrote before must
    /// not come over.
    ///
    /// It does not call back what was drained already: let the other side catch up with that
    /// first, or it applies those values over the restored ones.
    ///
    /// Call it before the restore, and keep the reader to yourself until the restore is done: a
    /// write of the app made meanwhile stays written, wins over what you then follow and is sent
    /// by the next drain. (One that is drained before the restore is done is replaced by it, in
    /// the cell too once you follow.)
    ///
    /// ```
    /// use tutti_param::tutti_units::Normalized;
    ///
    /// let (params, mut writes) = tutti_param::bank([0.0, 0.0]);
    /// let [gain, pan] = [0, 1].map(|i| params.param::<Normalized>(i).expect("two"));
    /// gain.store(Normalized::MAX); // not sent yet, and the preset replaces it
    ///
    /// writes.forget_writes();
    /// let mut device = [0.25, 0.5]; // the device restores a preset
    /// pan.store(Normalized::MAX); // the app, meanwhile
    ///
    /// let asked = writes.stamp(); // ask for every value
    /// for (index, value) in device.into_iter().enumerate() {
    ///     writes.follow(index, value, asked);
    /// }
    /// writes.drain(|index, value| {
    ///     device[index] = value;
    ///     true
    /// });
    ///
    /// assert_eq!(device, [0.25, 1.0]);
    /// assert_eq!((gain.load().get(), pan.load().get()), (0.25, 1.0));
    /// ```
    pub fn forget_writes(&mut self) {
        self.drain(|_, _| true);
        self.drains += 1;
        self.forgotten = self.drains;
    }

    /// Has the cell `index` given by a drain again, with the value it has now, as if the app had
    /// written that: for a new device, or where something that took the cell's place, such as a
    /// wire into a node, has gone. Until it is accepted, [`follow`](Self::follow) leaves the
    /// cell. A write of the app that comes meanwhile is given instead.
    ///
    /// Like a refused cell, it is not notified. Returns `false` if there is no such cell.
    ///
    /// Storing a cell's own value back into it is not the same: a write of the app between the
    /// load and the store is lost.
    ///
    /// ```
    /// let (params, mut writes) = tutti_param::bank([0.25]);
    /// assert!(writes.resend(0));
    /// let mut sent = Vec::new();
    /// writes.drain(|index, value| {
    ///     sent.push((index, value));
    ///     true
    /// });
    /// assert_eq!(sent, [(0, 0.25)]);
    /// ```
    pub fn resend(&mut self, index: usize) -> bool {
        if index >= self.bank.len() {
            return false;
        }
        self.again[index / BITS] |= 1 << (index % BITS);
        self.bank.marks.mark_above(index / BITS);
        true
    }

    /// Returns `true` if the cell `index` was written, or is to be [sent again](Self::resend),
    /// and no drain has accepted it since: the other side does not have its value.
    ///
    /// `false` means accepted (or [forgotten](Self::forget_writes)), not that the other side has
    /// applied it: let it catch up before you save its state. For the cells that are written
    /// then, the saved state lacks the app's values: keep them with it. To load both again, call
    /// [`forget_writes`](Self::forget_writes), store the kept values into their cells, and only
    /// then restore the saved state. Stored after the restore, they would replace what the app
    /// wrote during it.
    ///
    /// ```
    /// use tutti_param::tutti_units::Normalized;
    ///
    /// let (params, mut writes) = tutti_param::bank([0.0]);
    /// assert!(!writes.is_written(0));
    /// params.param::<Normalized>(0).expect("one").store(Normalized::MAX);
    /// assert!(writes.is_written(0));
    /// writes.drain(|_, _| true);
    /// assert!(!writes.is_written(0));
    /// ```
    #[must_use]
    pub fn is_written(&self, index: usize) -> bool {
        let bit = 1 << (index % BITS);
        index < self.bank.len()
            && (self.again[index / BITS] & bit != 0
                || self.bank.marks.written[index / BITS].load(Ordering::Acquire) & bit != 0)
    }

    /// Wakes `notifier` on every write from now on, for a reader that may have to be woken, such
    /// as one that serves the bank while no audio runs.
    ///
    /// Look at [`has_writes`](ParamBank::has_writes) after this: a write made before is not
    /// notified, and one made during this call is seen by one of the two. Allocates nothing. Only
    /// writes notify, not a refusal or [`resend`](Self::resend).
    ///
    /// # Errors
    ///
    /// A bank has one reader, so one notifier, set once: a second is given back.
    ///
    /// ```
    /// use std::future::Future;
    /// use std::pin::pin;
    /// use std::task::{Context, Poll, Waker};
    ///
    /// use tutti_rt_notify::Notifiers;
    ///
    /// let (params, writes) = tutti_param::bank([0.0]);
    /// let (notifiers, _tick) = Notifiers::new();
    /// let (notifier, mut listener) = notifiers.notifier();
    /// assert!(writes.set_notifier(notifier).is_ok());
    /// assert!(writes.set_notifier(notifiers.notifier().0).is_err());
    ///
    /// params.cell(0).expect("one").store(1.0, core::sync::atomic::Ordering::Release);
    ///
    /// let mut cx = Context::from_waker(Waker::noop());
    /// assert_eq!(pin!(listener.notified()).poll(&mut cx), Poll::Ready(()));
    /// ```
    #[cfg(feature = "notify")]
    #[cfg_attr(docsrs, doc(cfg(feature = "notify")))]
    pub fn set_notifier(
        &self,
        notifier: tutti_rt_notify::Notifier,
    ) -> Result<(), tutti_rt_notify::Notifier> {
        self.bank.marks.notifier.set(notifier)
    }
}

/// The bits below the bit `count`, of 64 at most.
fn below(count: usize) -> u64 {
    match 1_u64.checked_shl(count as u32) {
        Some(bit) => bit - 1,
        None => u64::MAX,
    }
}

/// Sets a bit again when dropped.
struct SetAgain<'a> {
    word: &'a AtomicU64,
    mask: u64,
}

impl Drop for SetAgain<'_> {
    fn drop(&mut self) {
        self.word.fetch_or(self.mask, Ordering::Release);
    }
}

/// The bits a drain took from one leaf word. Those not accepted go back, also if `accept` panics.
struct Taken<'a> {
    written: &'a AtomicU64,
    keep: &'a mut u64,
    app: u64,
    again: u64,
}

impl Drop for Taken<'_> {
    fn drop(&mut self) {
        *self.keep |= self.again;
        if self.app != 0 {
            self.written.fetch_or(self.app, Ordering::Release);
        }
    }
}

impl fmt::Debug for ParamWrites {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ParamWrites")
            .field("bank", &self.bank)
            .finish_non_exhaustive()
    }
}

/// One cell of a bank.
///
/// The cell's value and the app's are two words, changed one after the other. One word for both
/// would make each change one step, but there is no room: both are `f64`. As two `f32`s, 0.1
/// reads back as 0.10000000149, 20000.1 Hz as 20000.099609 and 3600.000000001 s as 3600.0, and
/// a `load` must return what was stored. Two `f64`s need a 128-bit atomic, which the standard
/// library has not and which is a lock on some processors.
pub(crate) struct Record {
    pub(crate) value: Arc<CellStorage>,
    /// What the app wrote last, which a follow does not change.
    app: AtomicF64,
    marks: Arc<Marks>,
    index: usize,
}

impl Record {
    /// What the app wrote last, put back into the cell if a follow wrote over it.
    fn put_back(&self) -> f64 {
        // In this order, the app's value is never older than what the cell is seen to have: a
        // write stores it first. So a write that comes now is not written over. Where
        // `write_if_unchanged` gives way, its mark brings what was put back to the next drain.
        let cell = self.value.value.load(Ordering::Acquire);
        let app = self.app.load(Ordering::Acquire);
        if cell.to_bits() != app.to_bits() {
            // Lost to a write made now, which its own mark brings to the next drain.
            let _ =
                self.value
                    .value
                    .compare_exchange(cell, app, Ordering::AcqRel, Ordering::Relaxed);
        }
        app
    }

    pub(crate) fn seen(&self) -> SeenValue {
        SeenValue {
            cell_bits: self.value.value.load(Ordering::Acquire).to_bits(),
            app_bits: self.app.load(Ordering::Acquire).to_bits(),
        }
    }

    /// A write of the app that is made only if the cell and the app's value are as `seen`.
    ///
    /// The app's value first, as a `write` stores it, from what was seen: the drain copies that
    /// word to the cell, so a write of another number made since refuses this one. Then the cell,
    /// from what was seen. Where the cell has moved, a follow or a write came in between, and this
    /// gives way: the app's value goes back to what the cell has now, not to what was seen, which
    /// is older. So a write made whole between any two steps stays, also one of the app's old
    /// number, which the first swap cannot tell from no write.
    ///
    /// Nothing is waited for and nothing is tried twice.
    #[inline]
    pub(crate) fn write_if_unchanged(&self, seen: SeenValue, value: f64) -> bool {
        self.write_if_unchanged_in_steps(seen, value, || {})
    }

    /// [`write_if_unchanged`](Self::write_if_unchanged), calling `between` after each step but the
    /// last, so that a test can write there.
    #[inline]
    fn write_if_unchanged_in_steps(
        &self,
        seen: SeenValue,
        value: f64,
        mut between: impl FnMut(),
    ) -> bool {
        // A look, so that a call that finds the cell moved changes nothing.
        if self.value.value.load(Ordering::Acquire).to_bits() != seen.cell_bits {
            return false;
        }
        between();
        let app = f64::from_bits(seen.app_bits);
        if self
            .app
            .compare_exchange(app, value, Ordering::AcqRel, Ordering::Relaxed)
            .is_err()
        {
            return false;
        }
        between();
        let cell = f64::from_bits(seen.cell_bits);
        let has_stored = match self.value.value.compare_exchange(
            cell,
            value,
            Ordering::AcqRel,
            Ordering::Acquire,
        ) {
            Ok(_) => true,
            // A drain has copied the app's value, ours, or somebody stored the same.
            Err(now) if now.to_bits() == value.to_bits() => true,
            Err(now) => {
                // Refused where a write has stored the app's value since: that one stays.
                let _ = self
                    .app
                    .compare_exchange(value, now, Ordering::AcqRel, Ordering::Relaxed);
                false
            }
        };
        between();
        // Also where this gave way: a drain may have taken an earlier mark and given our value.
        self.mark_written();
        has_stored
    }

    /// Tells the reader of a store that has been made.
    #[inline]
    fn mark_written(&self) {
        self.marks.mark(self.index);
        #[cfg(feature = "notify")]
        self.marks.notifier.notify();
    }

    /// A write of the app.
    #[inline]
    pub(crate) fn write(&self, value: f64, order: Ordering) {
        self.app.store(value, Ordering::Release);
        self.value.value.store(value, order);
        self.mark_written();
    }
}

/// Which cells are written.
struct Marks {
    /// A bit a cell that the app wrote; only writes set them.
    written: Box<[AtomicU64]>,
    /// A bit a word of the level below, `written` first; the last level is one word.
    above: Box<[Box<[AtomicU64]>]>,
    #[cfg(feature = "notify")]
    notifier: Listening,
}

impl Marks {
    fn top(&self) -> &AtomicU64 {
        &self.above[self.above.len() - 1][0]
    }

    fn mark(&self, index: usize) {
        self.written[index / BITS].fetch_or(1 << (index % BITS), Ordering::Release);
        self.mark_above(index / BITS);
    }

    /// Sets the bits that lead to the leaf word `at`: from the bottom up, as a drain clears the
    /// one that leads before it reads.
    fn mark_above(&self, mut at: usize) {
        for level in &self.above {
            level[at / BITS].fetch_or(1 << (at % BITS), Ordering::Release);
            at /= BITS;
        }
    }
}

/// The one notifier of a bank.
#[cfg(feature = "notify")]
struct Listening {
    notifier: std::sync::OnceLock<tutti_rt_notify::Notifier>,
    /// 1 once `notifier` is set: what a write looks at.
    is_set: AtomicU64,
}

#[cfg(feature = "notify")]
impl Default for Listening {
    fn default() -> Self {
        Self {
            notifier: std::sync::OnceLock::new(),
            is_set: AtomicU64::new(0),
        }
    }
}

// A write sets its bit, then looks for the notifier; the reader sets the notifier, then looks for
// bits. With a fence between each pair, one of the two sees the other.
#[cfg(feature = "notify")]
impl Listening {
    fn set(&self, notifier: tutti_rt_notify::Notifier) -> Result<(), tutti_rt_notify::Notifier> {
        self.notifier.set(notifier)?;
        self.is_set.store(1, Ordering::Release);
        fence(Ordering::SeqCst);
        Ok(())
    }

    /// After a write has set its bits.
    #[inline]
    fn notify(&self) {
        fence(Ordering::SeqCst);
        if self.is_set.load(Ordering::Acquire) != 0
            && let Some(notifier) = self.notifier.get()
        {
            notifier.notify();
        }
    }
}

#[cfg(all(test, not(tutti_param_loom)))]
mod tests {
    use core::sync::atomic::Ordering;

    use crate::bank;

    /// The app writes, all of it, between two steps of a `write_if_unchanged`, after the reader
    /// followed a value. The write stays, also where it is the number the app's value had
    /// before the follow, which the swap of that value cannot tell from no write. (The number
    /// the cell was seen to have, 3.0 here, is not noticed, as documented.)
    #[test]
    fn a_write_made_between_two_steps_stays() {
        for app in [1.0, 2.0, 4.0] {
            for step in 0..3 {
                let (params, mut writes) = bank([1.0]);
                let cell = params.cell(0).expect("a cell");
                let stamp = writes.stamp();
                assert!(writes.follow(0, 3.0, stamp));
                let seen = cell.seen();
                let record = cell.record.as_deref().expect("of a bank");

                let mut at = 0;
                let has_stored = record.write_if_unchanged_in_steps(seen, 2.0, || {
                    if at == step {
                        cell.store(app, Ordering::Release);
                    }
                    at += 1;
                });

                let case = (app, step, has_stored);
                assert_eq!(cell.load(Ordering::Acquire), app, "{case:?}");
                let mut given = None;
                writes.drain(|_, value| {
                    given = Some(value);
                    true
                });
                assert_eq!(given, Some(app), "{case:?}");
                assert_eq!(cell.load(Ordering::Acquire), app, "{case:?}");
            }
        }
    }
}
