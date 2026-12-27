use core::marker::PhantomData;
use core::sync::atomic::Ordering;

use alloc::sync::Arc;

use crate::ParamValue;
use crate::bank::Record;
use crate::sync::AtomicF64;

/// A parameter's value as a bare number, without its unit.
///
/// Use it to keep parameters of different units in one list. The number is a unit's value, or a
/// [`Stepped`](crate::Stepped) value's step. Cloning a `ParamCell` shares the number. It converts
/// to and from an `Arc<AtomicF64>`
/// ([`AtomicF64`], from the `atomic_float` crate, which this crate
/// re-exports as [`atomic_float`]).
///
/// # Examples
///
/// Writing the number changes the [`Param`] it came from:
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
#[derive(Clone)]
pub struct ParamCell {
    value: Arc<AtomicF64>,
    /// Set for a cell of a [`bank`](crate::bank()).
    record: Option<Arc<Record>>,
}

impl core::fmt::Debug for ParamCell {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("ParamCell").field(&self.value).finish()
    }
}

impl ParamCell {
    /// Returns the number, loaded with the given memory ordering.
    ///
    /// [`ParamCell`](Self#examples) shows writing and reading a cell.
    #[inline]
    pub fn load(&self, order: Ordering) -> f64 {
        self.value.load(order)
    }

    /// Stores `value` with the given memory ordering.
    ///
    /// See [`ParamCell`](Self#examples) for an example.
    #[inline]
    pub fn store(&self, value: f64, order: Ordering) {
        match &self.record {
            None => self.value.store(value, order),
            Some(record) => record.write(value, order),
        }
    }

    /// Returns a new cell with the current value, shared with nobody.
    ///
    /// [`Param::make_unique`] does the same for a `Param`. Allocates.
    ///
    /// # Examples
    ///
    /// ```
    /// use core::sync::atomic::Ordering;
    /// use tutti_param::Param;
    /// use tutti_units::Hz;
    ///
    /// let live = Param::new(Hz::new(440.0)).to_cell();
    /// let copy = live.to_unshared();
    /// live.store(880.0, Ordering::Release);
    /// assert_eq!(copy.load(Ordering::Acquire), 440.0);
    /// assert!(!copy.ptr_eq(&live));
    /// ```
    #[must_use]
    pub fn to_unshared(&self) -> Self {
        Self {
            value: Arc::new(AtomicF64::new(self.value.load(Ordering::Acquire))),
            record: None,
        }
    }

    /// Returns `true` if both are the same cell.
    ///
    /// See [`to_unshared`](Self::to_unshared) for an example.
    #[must_use]
    pub fn ptr_eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.value, &other.value)
    }

    pub(crate) fn recorded(record: Arc<Record>) -> Self {
        Self {
            value: Arc::clone(&record.value),
            record: Some(record),
        }
    }
}

// Loom's cell is another type, which the API does not name.
#[cfg(not(tutti_param_loom))]
impl From<Arc<AtomicF64>> for ParamCell {
    fn from(value: Arc<AtomicF64>) -> Self {
        Self {
            value,
            record: None,
        }
    }
}

/// The bare number. A store to it is not reported by the [`bank`](crate::bank()) the cell is of.
#[cfg(not(tutti_param_loom))]
impl From<ParamCell> for Arc<AtomicF64> {
    fn from(cell: ParamCell) -> Self {
        cell.value
    }
}

/// A value that one thread can change while another reads it, without locks.
///
/// The unit is part of the type: `Param<Hz>` is a different type from `Param<Db>`. Clones share
/// one value, so give one to the user interface and one to the audio callback. To stop sharing,
/// call [`make_unique`](Self::make_unique).
///
/// # Examples
///
/// One side writes and the other reads:
///
/// ```
/// use tutti_units::Hz;
/// use tutti_param::Param;
///
/// let cutoff = Param::new(Hz::new(1_000.0));
/// let on_audio_thread = cutoff.clone();
///
/// cutoff.store(Hz::new(2_000.0));
/// assert_eq!(on_audio_thread.load(), Hz::new(2_000.0));
/// ```
///
/// A mode is stored as the number of its step:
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
/// assert_eq!(on_audio_thread.load_raw(), 1.0);
/// ```
///
/// # Real-time use
///
/// [`load`](Self::load) and [`store`](Self::store) never lock, wait or allocate, so both are safe
/// in the audio callback.
///
/// [`new`](Self::new) and [`make_unique`](Self::make_unique) allocate. `clone` does not, but it
/// changes a reference count, so keep it out of the callback.
///
/// # How the value is stored
///
/// The value is one shared atomic `f64`. [`load`](Self::load) reads it back with
/// [`ParamValue::from_cell`], so reading cannot fail.
///
/// A [`SampleRate`](tutti_units::SampleRate) does not change while audio plays, so pass it as it
/// is rather than in a `Param`.
pub struct Param<V: ParamValue> {
    inner: Arc<AtomicF64>,
    /// Set for a cell of a [`bank`](crate::bank()).
    record: Option<Arc<Record>>,
    _value: PhantomData<fn() -> V>,
}

impl<V: ParamValue> Param<V> {
    /// Creates a parameter with the value `v`, as on [`Param`](Self#examples). Allocates.
    #[inline]
    pub fn new(v: V) -> Self {
        Self {
            inner: Arc::new(AtomicF64::new(v.to_cell())),
            record: None,
            _value: PhantomData,
        }
    }

    /// Returns the current value.
    ///
    /// It loads with `Acquire` ordering, which pairs with the `Release` of
    /// [`store`](Self::store). It never clones or allocates. [`Param`](Self#examples) shows both.
    #[inline]
    pub fn load(&self) -> V {
        V::from_cell(self.inner.load(Ordering::Acquire))
    }

    /// Returns the stored number exactly as it was written.
    ///
    /// [`load`](Self::load) turns the number into a `V`, which limits it for a unit with a range.
    /// It loads with `Acquire` ordering and never allocates.
    ///
    /// # Examples
    ///
    /// A pan runs from -1 (left) to 1 (right). A number written from outside may not:
    ///
    /// ```
    /// use core::sync::atomic::Ordering;
    /// use tutti_param::Param;
    /// use tutti_units::Pan;
    ///
    /// let pan = Param::new(Pan::MAX);
    /// pan.to_cell().store(9.0, Ordering::Release);
    /// assert_eq!(pan.load(), Pan::MAX); // limited to the range
    /// assert_eq!(pan.load_raw(), 9.0); // as written
    /// ```
    #[inline]
    #[must_use]
    pub fn load_raw(&self) -> f64 {
        self.inner.load(Ordering::Acquire)
    }

    /// Sets the value, for this `Param` and every clone of it.
    ///
    /// It stores with `Release` ordering and never clones or allocates.
    ///
    /// See [`Param`](Self#examples) for an example.
    #[inline]
    pub fn store(&self, v: V) {
        match &self.record {
            None => self.inner.store(v.to_cell(), Ordering::Release),
            Some(record) => record.write(v.to_cell(), Ordering::Release),
        }
    }

    /// Returns `true` if both share one value.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_param::Param;
    /// use tutti_units::Hz;
    ///
    /// let a = Param::new(Hz::new(440.0));
    /// assert!(a.ptr_eq(&a.clone()));
    /// // Equal values, but two of them.
    /// assert!(!a.ptr_eq(&Param::new(Hz::new(440.0))));
    /// ```
    #[inline]
    #[must_use]
    pub fn ptr_eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.inner, &other.inner)
    }

    /// Stops sharing: this `Param` gets its own copy of the current value.
    ///
    /// Afterwards it does not see changes made through the other clones, and they do not see its
    /// changes. Allocates.
    ///
    /// # Examples
    ///
    /// Taking a snapshot of the settings, to render a file while the knobs keep moving:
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

    /// Returns the shared value as a [`ParamCell`], which has no unit type.
    ///
    /// This changes a reference count, so do not call it in the audio callback.
    /// [`ParamCell`](ParamCell#examples) shows it.
    #[inline]
    #[must_use]
    pub fn to_cell(&self) -> ParamCell {
        ParamCell {
            value: Arc::clone(&self.inner),
            record: self.record.clone(),
        }
    }

    pub(crate) fn recorded(record: Arc<Record>) -> Self {
        Self {
            inner: Arc::clone(&record.value),
            record: Some(record),
            _value: PhantomData,
        }
    }
}

impl<V: ParamValue> Clone for Param<V> {
    #[inline]
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
            record: self.record.clone(),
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
