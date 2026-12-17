use core::marker::PhantomData;
use core::sync::atomic::Ordering;

use alloc::sync::Arc;
use atomic_float::AtomicF64;

use crate::ParamValue;

/// The shared value of a [`Param`] as a plain `f64`, with no unit type.
///
/// Use it where you hold parameters of different units in one list. It holds what
/// [`ParamValue::to_cell`] makes of a value: a unit's number, or a stepped value's step index.
/// Cloning a `ParamCell` shares the same value. It converts to and from an `Arc<AtomicF64>`.
///
/// # Examples
///
/// ```
/// use core::sync::atomic::Ordering;
/// use tutti_param::Param;
/// use tutti_units::Hz;
///
/// let param = Param::new(Hz::new(440.0));
/// let cell = param.to_cell();
/// cell.store(880.0, Ordering::Release);
/// assert_eq!(param.load(), Hz::new(880.0));
/// ```
#[derive(Clone, Debug)]
pub struct ParamCell(Arc<AtomicF64>);

impl ParamCell {
    /// Loads the value with the given memory ordering.
    #[inline]
    pub fn load(&self, order: Ordering) -> f64 {
        self.0.load(order)
    }

    /// Stores `value` with the given memory ordering.
    #[inline]
    pub fn store(&self, value: f64, order: Ordering) {
        self.0.store(value, order);
    }

    /// Returns a new cell holding the current value, which no other holder shares: the
    /// counterpart of [`Param::make_unique`]. Allocates.
    #[must_use]
    pub fn to_unshared(&self) -> Self {
        Self(Arc::new(AtomicF64::new(self.0.load(Ordering::Acquire))))
    }

    /// Returns whether both are the same cell.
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

/// A value that can be changed from one thread and read from another without locking. Clones
/// share the same value.
///
/// The value's type is part of the `Param`'s type: a unit or a [`Stepped`](crate::Stepped)
/// value. A control thread and the audio thread hold clones of the same `Param`, and neither
/// allocates to read or write it. [`load`](Self::load) and [`store`](Self::store) never lock,
/// allocate or clone the shared cell, so they are safe in the audio callback.
/// [`new`](Self::new) and [`make_unique`](Self::make_unique) allocate. `clone` does not
/// allocate but changes a reference count, so keep it off the audio path.
///
/// The cell holds the value as an `f64`: a unit's number, or a stepped value's step index.
/// [`load`](Self::load) reads it back through [`ParamValue::from_cell`], which gives a value for
/// every `f64`, so a read cannot fail. [`SampleRate`](tutti_units::SampleRate) is not changed at
/// audio rate, so use it directly rather than through a `Param`.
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
/// A switch or a mode is a param too, stored as its step index:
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
    /// Creates a parameter holding `v`. Allocates the shared cell.
    #[inline]
    pub fn new(v: V) -> Self {
        Self {
            inner: Arc::new(AtomicF64::new(v.to_cell())),
            _value: PhantomData,
        }
    }

    /// Returns the current value, loaded with `Acquire` ordering to pair with
    /// [`store`](Self::store)'s `Release`.
    ///
    /// Safe in the audio callback: it does not clone or allocate.
    #[inline]
    pub fn load(&self) -> V {
        V::from_cell(self.inner.load(Ordering::Acquire))
    }

    /// Returns the cell's `f64` as it was written, loaded with `Acquire` ordering. Code that
    /// holds its last finite value reads it here, because [`load`](Self::load) has already
    /// turned a value that is not valid into a valid one.
    ///
    /// Safe in the audio callback: it does not clone or allocate.
    #[inline]
    #[must_use]
    pub fn load_raw(&self) -> f64 {
        self.inner.load(Ordering::Acquire)
    }

    /// Stores `v` with `Release` ordering; every clone of this `Param` sees it.
    ///
    /// Safe in the audio callback: it does not clone or allocate.
    #[inline]
    pub fn store(&self, v: V) {
        self.inner.store(v.to_cell(), Ordering::Release);
    }

    /// Returns whether both are clones that share the same cell.
    #[inline]
    #[must_use]
    pub fn ptr_eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.inner, &other.inner)
    }

    /// Gives this `Param` its own copy of the value; afterwards other clones do not see its
    /// changes and it does not see theirs. Use it to take a snapshot of the current settings,
    /// for example before rendering audio to a file while the controls keep moving. Allocates.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_param::Param;
    /// use tutti_units::Hz;
    ///
    /// let live = Param::new(Hz::new(440.0));
    /// let mut snapshot = live.clone();
    /// snapshot.make_unique();
    /// live.store(Hz::new(880.0));
    /// assert_eq!(snapshot.load(), Hz::new(440.0));
    /// ```
    #[inline]
    pub fn make_unique(&mut self) {
        *self = Self::new(self.load());
    }

    /// Returns the shared cell as a [`ParamCell`], for code that holds parameters without their
    /// value types.
    ///
    /// This changes a reference count, so do not call it in the audio callback.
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
        let a = Param::new(Seconds::ZERO);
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
