//! [`Param<V>`](Param) and [`ParamCell`].
//!
//! `Param<V>` wraps an `Arc` of an atomic float with a `PhantomData<fn() -> V>` marker, so
//! different values are distinct types at compile time, at zero runtime cost over a bare
//! `Arc<AtomicF64>`: the cell holds what [`ParamValue::to_cell`] makes of the value, a unit's
//! raw or a stepped value's step index. `SampleRate` is not modulated at audio rate:
//! construct it directly, don't wrap it in `Param`.
//!
//! `load`/`store` never clone the `Arc`. `clone`, [`Param::to_cell`] and `ParamCell::clone` do,
//! so they belong on a setup thread, not the audio path.
//!
//! [`ParamCell`] is a cell addressed without its unit type: the value code that addresses
//! parameters by kind reads and writes as `f64`.

use core::marker::PhantomData;
use core::sync::atomic::Ordering;

use alloc::sync::Arc;
use atomic_float::AtomicF64;

use crate::ParamValue;

/// A [`Param`]'s cell without its unit, read and written as `f64`.
///
/// What code that addresses parameters by kind rather than by unit holds: a
/// table of cells of mixed units, or a modulation source, works in `f64` values,
/// the raw of every unit.
#[derive(Clone, Debug)]
pub struct ParamCell(Arc<AtomicF64>);

impl ParamCell {
    /// Loads the value.
    #[inline]
    pub fn load(&self, order: Ordering) -> f64 {
        self.0.load(order)
    }

    /// Stores a value.
    #[inline]
    pub fn store(&self, value: f64, order: Ordering) {
        self.0.store(value, order);
    }

    /// A fresh private cell holding the current value, which no other holder shares:
    /// the cell-level counterpart of [`Param::make_unique`]. Control thread only: it allocates.
    #[must_use]
    pub fn to_unshared(&self) -> Self {
        Self(Arc::new(AtomicF64::new(self.0.load(Ordering::Acquire))))
    }

    /// Whether both are the same cell.
    #[must_use]
    pub fn ptr_eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl From<Arc<AtomicF64>> for ParamCell {
    fn from(c: Arc<AtomicF64>) -> Self {
        Self(c)
    }
}

impl From<ParamCell> for Arc<AtomicF64> {
    fn from(c: ParamCell) -> Self {
        c.0
    }
}

/// A shared, lock-free parameter carrying its value's type: a unit or a [`Stepped`](crate::Stepped) value.
///
/// Cloning shares the cell rather than copying the value, so a control thread
/// and the audio thread hold the same `Param` and neither allocates to read or
/// write it. [`load`](Self::load) and [`store`](Self::store) are safe on the
/// audio thread; [`new`](Self::new), `clone` and [`make_unique`](Self::make_unique) are for the
/// control thread: `clone` bumps the reference count, so keep it off the audio path.
///
/// The cell holds the value as [`ParamValue::to_cell`] writes it, an `f64`: a unit's raw or a
/// stepped value's step index. [`load`](Self::load) reads it back through [`ParamValue::from_cell`],
/// which is total, so a read cannot fail. [`SampleRate`](tutti_units::SampleRate) is not
/// modulated at audio rate, so it is used directly rather than through a `Param`.
///
/// # Examples
///
/// ```
/// use tutti_units::Hz;
/// use tutti_param::Param;
///
/// let cutoff = Param::new(Hz::new(1_000.0)); // control thread: allocates
/// let on_audio_thread = cutoff.clone(); // shares the cell
///
/// cutoff.store(Hz::new(2_000.0));
/// assert_eq!(on_audio_thread.load(), Hz::new(2_000.0));
/// ```
///
/// A switch or a mode is a param too, held as its step index:
///
/// ```
/// use tutti_param::{Param, Stepped};
///
/// #[derive(Clone, Copy, Debug, PartialEq, Stepped)]
/// enum Wave {
///     Sine,
///     Saw,
/// }
///
/// let wave = Param::new(Wave::Sine);
/// let on_audio_thread = wave.clone();
/// wave.store(Wave::Saw);
/// assert_eq!(on_audio_thread.load(), Wave::Saw);
/// assert_eq!(on_audio_thread.load_raw(), 1.0); // the cell holds the step index
/// ```
pub struct Param<V: ParamValue> {
    inner: Arc<AtomicF64>,
    _value: PhantomData<fn() -> V>,
}

impl<V: ParamValue> Param<V> {
    /// Allocates a new cell holding `v`.
    ///
    /// Control-thread only: this is the one constructor that allocates.
    #[inline]
    pub fn new(v: V) -> Self {
        Self {
            inner: Arc::new(AtomicF64::new(v.to_cell())),
            _value: PhantomData,
        }
    }

    /// Loads the current value with `Acquire` ordering, pairing with `store`'s
    /// `Release`.
    ///
    /// Audio-thread safe: no clone, no allocation.
    #[inline]
    pub fn load(&self) -> V {
        V::from_cell(self.inner.load(Ordering::Acquire))
    }

    /// Loads the cell's raw `f64` with `Acquire` ordering, whatever was written: a processor that
    /// holds its last finite value reads it here, where [`load`](Self::load) has already
    /// mapped a non-finite raw into the value.
    ///
    /// Audio-thread safe: no clone, no allocation.
    #[inline]
    #[must_use]
    pub fn load_raw(&self) -> f64 {
        self.inner.load(Ordering::Acquire)
    }

    /// Stores a new value with `Release` ordering.
    ///
    /// Audio-thread safe; every holder of the cell sees it.
    #[inline]
    pub fn store(&self, v: V) {
        self.inner.store(v.to_cell(), Ordering::Release);
    }

    /// Whether both are handles on the same cell.
    #[inline]
    #[must_use]
    pub fn ptr_eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.inner, &other.inner)
    }

    /// Stops sharing the cell, replacing it with a fresh one that holds the
    /// *current* value.
    ///
    /// Every other holder of the old cell (the live processor, a UI handle, an
    /// automation source) keeps it; this copy no longer sees their writes, and they no
    /// longer see this copy's.
    ///
    /// A renderer copied for an offline bounce calls this on each parameter it
    /// reads, so the copy renders a snapshot of the parameters taken at copy time
    /// rather than following live knob moves while it runs. Keeping the value is the
    /// point: a copy that snapped to a default would render something nobody
    /// heard. Control-thread only: it allocates, like [`Param::new`].
    #[inline]
    pub fn make_unique(&mut self) {
        *self = Self::new(self.load());
    }

    /// The shared cell as a [`ParamCell`], for APIs that address parameters without their
    /// value types.
    ///
    /// Clones the `Arc`; do not call on the audio thread.
    #[inline]
    #[must_use]
    pub fn to_cell(&self) -> ParamCell {
        ParamCell(Arc::clone(&self.inner))
    }
}

impl<V: ParamValue> Clone for Param<V> {
    #[inline]
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
            _value: PhantomData,
        }
    }
}

impl<V: ParamValue + Default> Default for Param<V> {
    #[inline]
    fn default() -> Self {
        Self::new(V::default())
    }
}

impl<V: ParamValue + core::fmt::Debug> core::fmt::Debug for Param<V> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Param")
            .field("value", &self.load())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::Param;
    use core::sync::atomic::Ordering;
    use tutti_units::{Gain, Hz, SampleSpan};

    /// An `f64` unit's `Param` holds the full width, shares one cell across
    /// handles, and a `ParamCell` reads and writes it at full width.
    #[test]
    fn an_f64_param_keeps_its_width_and_its_cell_is_shared() {
        use tutti_units::Seconds;
        let long = Seconds::new(3600.0 + 1.0e-9); // not an f32
        let a = Param::new(Seconds::new(0.0));
        let b = a.clone();
        a.store(long);
        assert_eq!(b.load().get().to_bits(), long.get().to_bits());

        let cell = a.to_cell();
        assert_eq!(cell.load(Ordering::Acquire).to_bits(), long.get().to_bits());
        cell.store(0.25, Ordering::Release);
        assert_eq!(b.load(), Seconds::new(0.25));
        assert!(cell.ptr_eq(&b.to_cell()));
    }

    /// `make_unique` keeps the value and cuts the cell both ways.
    #[test]
    fn detach_keeps_the_value_and_severs_the_cell() {
        let live = Param::new(Hz::new(440.0));
        let mut copy = live.clone();
        copy.make_unique();
        assert_eq!(
            copy.load(),
            Hz::new(440.0),
            "make_unique keeps the current value"
        );

        live.store(Hz::new(880.0));
        assert_eq!(
            copy.load(),
            Hz::new(440.0),
            "a live write must not reach it"
        );
        copy.store(Hz::new(110.0));
        assert_eq!(
            live.load(),
            Hz::new(880.0),
            "its write must not reach the live cell"
        );
    }

    /// A tap, a routing weight: a driven, signed cell that reads back as written.
    #[test]
    fn a_gain_is_a_param() {
        let tap = Param::new(Gain::new(-0.5));
        let on_audio_thread = tap.clone();
        assert_eq!(on_audio_thread.load(), Gain::new(-0.5));
        tap.store(Gain::INVERTING);
        assert_eq!(on_audio_thread.load(), Gain::INVERTING);

        // A cell written by `f64` keeps the sign.
        tap.to_cell()
            .store(0.75, core::sync::atomic::Ordering::Relaxed);
        assert_eq!(tap.load(), Gain::new(0.75));
    }

    /// A driven delay time: the cell holds a span at full `f64` width, a write
    /// reads back exact, and a cell written out of range reads back saturated.
    #[test]
    fn a_span_is_a_param() {
        let time = Param::new(SampleSpan::new(504.25).unwrap());
        let on_audio_thread = time.clone();
        assert_eq!(on_audio_thread.load(), SampleSpan::new(504.25).unwrap());
        time.store(SampleSpan::new(48_000.5).unwrap());
        assert_eq!(on_audio_thread.load().get(), 48_000.5);

        // A cell written by `f64`.
        let cell = time.to_cell();
        cell.store(-3.0, core::sync::atomic::Ordering::Relaxed);
        assert_eq!(time.load(), SampleSpan::NEUTRAL);
        cell.store(100.0, core::sync::atomic::Ordering::Relaxed);
        assert_eq!(time.load(), SampleSpan::new(100.0).unwrap());
    }
}
