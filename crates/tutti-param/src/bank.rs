//! A bank of params: many cells of which a reader learns which were written.
//!
//! A write stores the value twice, as the cell's and as the app's, then sets the cell's bit in a
//! tree of words: one bit a cell at the bottom, above it one bit a word of the level below, up to
//! one word. A drain walks down the set bits only, so its cost follows the number of written cells
//! and the depth of the tree (two levels to 4096 cells, three to 262 144), not the number of cells.
//!
//! The reader's [`follow`](ParamWrites::follow) writes the cell and nothing else. A write of the
//! app at the same moment may be under it, so [`drain`](ParamWrites::drain) puts the app's value
//! back in the cell of everything it gives out. Every write of the app is marked after it is
//! stored, and only the reader drains, so a drain that comes after a follow sees the mark of any
//! write the follow covered.

use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::fmt;
use core::sync::atomic::Ordering;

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
    let mut levels = Vec::new();
    let mut words = len.div_ceil(BITS).max(1);
    loop {
        levels.push((0..words).map(|_| AtomicU64::new(0)).collect::<Box<[_]>>());
        if words == 1 {
            break;
        }
        words = words.div_ceil(BITS);
    }
    let marks = Arc::new(Marks {
        levels: levels.into(),
        #[cfg(feature = "notify")]
        notifiers: Default::default(),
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
    #[must_use]
    pub fn len(&self) -> usize {
        self.records.len()
    }

    /// Returns `true` if the bank has no cell.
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
    #[must_use]
    pub fn cell(&self, index: usize) -> Option<ParamCell> {
        self.records
            .get(index)
            .map(|record| ParamCell::recorded(Arc::clone(record)))
    }

    /// Returns `true` if a write may be waiting for the reader. It costs one load.
    ///
    /// It can say `false` for a write that is still being made; that write's notification comes
    /// after.
    #[must_use]
    pub fn has_writes(&self) -> bool {
        self.marks.top().load(Ordering::Acquire) != 0
    }

    /// Notifies `notifier` of every write from now on, for a reader that may have to be woken,
    /// such as one that serves the bank while no audio runs.
    ///
    /// Look at [`has_writes`](Self::has_writes) after adding it: a write made before is not
    /// notified. Several may be added. Each is kept as long as the bank, so add one for each
    /// reader's task and not one for each wait. Allocates.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::future::Future;
    /// use std::pin::pin;
    /// use std::task::{Context, Poll, Waker};
    ///
    /// use tutti_param::bank;
    /// use tutti_rt_notify::Notifiers;
    ///
    /// let (params, _writes) = bank([0.0]);
    /// let (notifiers, _tick) = Notifiers::new();
    /// let (notifier, mut listener) = notifiers.notifier();
    /// params.add_notifier(notifier);
    ///
    /// params.cell(0).expect("one").store(1.0, core::sync::atomic::Ordering::Release);
    ///
    /// let mut cx = Context::from_waker(Waker::noop());
    /// assert_eq!(pin!(listener.notified()).poll(&mut cx), Poll::Ready(()));
    /// ```
    #[cfg(feature = "notify")]
    #[cfg_attr(docsrs, doc(cfg(feature = "notify")))]
    pub fn add_notifier(&self, notifier: tutti_rt_notify::Notifier) {
        self.marks.notifiers.add(notifier);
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
/// There is one, and its methods take `&mut self`: that is what keeps a write of the app from
/// being lost to a [`follow`](Self::follow). To use it from two threads, such as the audio thread
/// and a thread that serves while no audio runs, put it behind a lock that the audio thread only
/// tries.
///
/// # Real-time use
///
/// [`drain`](Self::drain) and [`follow`](Self::follow) never lock, wait or allocate.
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
/// second.store(Hz::new(100.0)); // the app
/// assert!(writes.follow(0, 880.0)); // the device
/// assert!(!writes.follow(1, 880.0)); // the app wins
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
}

impl ParamWrites {
    /// Returns the bank whose writes these are.
    #[must_use]
    pub fn bank(&self) -> &ParamBank {
        &self.bank
    }

    /// Calls `accept` with the index and the app's value of each cell written since it was last
    /// accepted, in ascending order.
    ///
    /// A cell written twice is given once, with the later value. Where `accept` returns `false`,
    /// as when there is no room to send the value, the cell stays written and is given again by a
    /// later drain. The cell holds the value given, also where a [`follow`](Self::follow) had
    /// written over it at the same moment as the app.
    ///
    /// The cost follows the number of written cells, not the number of cells; with none written it
    /// is one load. A write made while it runs is given by this drain or a later one.
    ///
    /// See [`bank`] for an example.
    pub fn drain(&mut self, mut accept: impl FnMut(usize, f64) -> bool) {
        let marks = &*self.bank.marks;
        if marks.top().load(Ordering::Acquire) == 0 {
            return;
        }
        marks.drain(marks.levels.len() - 1, 0, &mut |index| {
            let Some(record) = self.bank.records.get(index) else {
                return;
            };
            let value = record.put_back();
            if !accept(index, value) {
                marks.mark(index);
            }
        });
    }

    /// Writes into the cell `index` a value that comes from elsewhere than the app, such as from
    /// the device that the drained values go to. It is not a write: no drain reports it and no
    /// notifier hears of it.
    ///
    /// Returns `false`, and leaves the cell, if the app has written it and the value is not yet
    /// accepted, or if there is no such cell. A write made at the same moment as this call wins:
    /// this call returns `true` or `false`, and the next drain gives the app's value and puts it
    /// in the cell.
    ///
    /// A value the app wrote and a drain already accepted is replaced. If `value` can be older
    /// than that write, as an answer that was on its way can, the caller has to know.
    ///
    /// See [`ParamWrites`](Self#examples) for an example.
    pub fn follow(&mut self, index: usize, value: f64) -> bool {
        let Some(record) = self.bank.records.get(index) else {
            return false;
        };
        if self.bank.marks.is_marked(index) {
            return false;
        }
        record.value.store(value, Ordering::Release);
        true
    }
}

impl fmt::Debug for ParamWrites {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ParamWrites")
            .field("bank", &self.bank)
            .finish()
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
        self.marks.notifiers.notify();
    }
}

/// Which cells are written.
struct Marks {
    /// The bits of the cells first, then of the words of the level before; the last is one word.
    levels: Box<[Box<[AtomicU64]>]>,
    #[cfg(feature = "notify")]
    notifiers: Notifiers,
}

impl Marks {
    fn top(&self) -> &AtomicU64 {
        &self.levels[self.levels.len() - 1][0]
    }

    fn mark(&self, index: usize) {
        let mut at = index;
        // From the bottom up: a bit is set before the one that leads to it, as a drain clears the
        // one that leads before it reads.
        for level in &self.levels {
            level[at / BITS].fetch_or(1 << (at % BITS), Ordering::Release);
            at /= BITS;
        }
    }

    fn is_marked(&self, index: usize) -> bool {
        self.levels[0]
            .get(index / BITS)
            .is_some_and(|word| word.load(Ordering::Acquire) & (1 << (index % BITS)) != 0)
    }

    /// Takes the bits of the word `at` of `level`, and calls `take` for each cell under them.
    fn drain(&self, level: usize, at: usize, take: &mut impl FnMut(usize)) {
        let word = &self.levels[level][at];
        let mut rest = Rest {
            word,
            bits: word.swap(0, Ordering::AcqRel),
        };
        while rest.bits != 0 {
            let child = at * BITS + rest.bits.trailing_zeros() as usize;
            match level.checked_sub(1) {
                Some(below) => self.drain(below, child, take),
                None => take(child),
            }
            rest.bits &= rest.bits - 1;
        }
    }
}

/// The bits a drain took and has not been through: they go back if `accept` panics.
struct Rest<'a> {
    word: &'a AtomicU64,
    bits: u64,
}

impl Drop for Rest<'_> {
    fn drop(&mut self) {
        if self.bits != 0 {
            self.word.fetch_or(self.bits, Ordering::Release);
        }
    }
}

/// The notifiers of a bank, a list that only grows, so that a write reads it without a lock.
#[cfg(feature = "notify")]
#[derive(Default)]
struct Notifiers {
    first: std::sync::OnceLock<Box<Listening>>,
}

#[cfg(feature = "notify")]
struct Listening {
    notifier: tutti_rt_notify::Notifier,
    next: Notifiers,
}

#[cfg(feature = "notify")]
impl Notifiers {
    fn add(&self, notifier: tutti_rt_notify::Notifier) {
        let mut at = self;
        let mut new = Box::new(Listening {
            notifier,
            next: Notifiers::default(),
        });
        loop {
            match at.first.set(new) {
                Ok(()) => return,
                Err(back) => new = back,
            }
            if let Some(taken) = at.first.get() {
                at = &taken.next;
            }
        }
    }

    fn notify(&self) {
        let mut at = self;
        while let Some(listening) = at.first.get() {
            listening.notifier.notify();
            at = &listening.next;
        }
    }
}
