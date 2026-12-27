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

use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::fmt;
use core::sync::atomic::Ordering;

#[cfg(feature = "notify")]
use crate::sync::fence;
use crate::sync::{AtomicF64, AtomicU64};
use crate::{Param, ParamCell, ParamValue};

const BITS: usize = u64::BITS as usize;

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
                value: Arc::new(AtomicF64::new(value)),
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
    };
    (params, writes)
}

/// The cells of a [`bank`]: it hands them out as [`Param`]s or [`ParamCell`]s.
///
/// A store to one of them, or to a clone of it, is a *write*, which the bank's [`ParamWrites`]
/// reports. A clone of the bank is the same bank.
///
/// Two ways lead out of a bank, and writes through them are not reported:
/// [`Param::make_unique`] and [`ParamCell::to_unshared`] make a new cell that is in no bank, and
/// the `Arc<AtomicF64>` that a [`ParamCell`] converts into is the bare number.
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
/// [`stamp`](Self::stamp) and [`is_written`](Self::is_written) never lock, wait or allocate.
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
/// let stamp = writes.stamp(); // before reading what the device says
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
    /// Where the next drain begins: where the last one ran out of room.
    start: usize,
}

/// A moment of a [`ParamWrites`], which [`follow`](ParamWrites::follow) is given: see
/// [`stamp`](ParamWrites::stamp). It means something only to the reader it came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Stamp(u64);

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
    /// has to drain again of its own accord. Cells are given in ascending order, beginning where
    /// the last drain ran out of room and going round from there, so that cells written again and
    /// again cannot keep others out.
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
        // The first cell refused after the last one accepted.
        let mut stopped = None;
        for cells in [start..len, 0..start] {
            if !cells.is_empty() {
                let top = self.bank.marks.above.len() - 1;
                self.walk(top, 0, &cells, &mut |index, value, is_accepted| {
                    *is_accepted = accept(index, value);
                    match is_accepted {
                        true => stopped = None,
                        false => stopped = stopped.or(Some(index)),
                    }
                });
            }
        }
        self.start = stopped.unwrap_or(0);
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
                record.value.load(Ordering::Acquire)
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

    /// Returns the present moment, to give to [`follow`](Self::follow) with an answer.
    ///
    /// Take it when you ask for a value, or before you read what has arrived unasked. A value of a
    /// cell that is accepted after the stamp makes an answer for that cell too old.
    ///
    /// ```
    /// use tutti_param::tutti_units::Normalized;
    ///
    /// let (params, mut writes) = tutti_param::bank([0.0]);
    /// let asked = writes.stamp(); // the device is asked, and will say 0.2
    ///
    /// params.param::<Normalized>(0).expect("one").store(Normalized::MAX);
    /// writes.drain(|_, _| true); // sent to the device
    ///
    /// assert!(!writes.follow(0, 0.2, asked)); // the answer is too old
    /// assert_eq!(params.param::<Normalized>(0).expect("one").load(), Normalized::MAX);
    /// ```
    #[must_use]
    pub fn stamp(&self) -> Stamp {
        Stamp(self.drains)
    }

    /// Writes into the cell `index` a value that comes from elsewhere than the app, such as from
    /// the device that the drained values go to. It is not a write: no drain reports it and no
    /// notifier hears of it.
    ///
    /// `since` is the [stamp](Self::stamp) of when the value was asked for. Returns `false`, and
    /// leaves the cell, if the cell [is written](Self::is_written) and not yet accepted, if a
    /// value of it was accepted after `since`, or if there is no such cell. A write made at the
    /// same moment as this call wins: this call returns `true` or `false`, and the next drain
    /// gives the app's value and puts it in the cell.
    ///
    /// A stamp cannot tell whether the other side had an accepted value before it spoke: a value
    /// that it reports unasked may have crossed one on its way to it. Where that matters, ask it
    /// again.
    ///
    /// See [`ParamWrites`](Self#examples) for an example.
    pub fn follow(&mut self, index: usize, value: f64, since: Stamp) -> bool {
        let Some(record) = self.bank.records.get(index) else {
            return false;
        };
        if self.is_written(index) || self.accepted[index] > since.0 {
            return false;
        }
        record.value.store(value, Ordering::Release);
        true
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
    /// and no drain has accepted it since: the other side may not have its value.
    ///
    /// Ask it before you save the other side's own state, and send such cells over it.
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
pub(crate) struct Record {
    pub(crate) value: Arc<AtomicF64>,
    /// What the app wrote last, which a follow does not change.
    app: AtomicF64,
    marks: Arc<Marks>,
    index: usize,
}

impl Record {
    /// What the app wrote last, put back into the cell if a follow wrote over it.
    fn put_back(&self) -> f64 {
        // In this order, the app's value is never older than what the cell is seen to hold: a
        // write stores it first. So a write that comes now is not written over.
        let cell = self.value.load(Ordering::Acquire);
        let app = self.app.load(Ordering::Acquire);
        if cell.to_bits() != app.to_bits() {
            // Lost to a write made now, which its own mark brings to the next drain.
            let _ = self
                .value
                .compare_exchange(cell, app, Ordering::AcqRel, Ordering::Relaxed);
        }
        app
    }

    /// A write of the app.
    #[inline]
    pub(crate) fn write(&self, value: f64, order: Ordering) {
        self.app.store(value, Ordering::Release);
        self.value.store(value, order);
        self.marks.mark(self.index);
        #[cfg(feature = "notify")]
        self.marks.notifier.notify();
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
