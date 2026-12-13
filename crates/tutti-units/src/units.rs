//! The traits `Unit` and `Quantity`.

/// A type that wraps one `f64` and can be created from an `f64`, such as [`Hz`](crate::Hz) or
/// [`Db`](crate::Db).
///
/// Implement it with `#[derive(Unit)]`. `Unit` lets generic code, for example a parameter store,
/// hold any such type. Integer types such as [`Samples`](crate::Samples) do not implement it.
///
/// # Examples
///
/// ```
/// use tutti_units::{Hz, Unit};
///
/// fn double<U: Unit>(u: U) -> U {
///     U::from_raw(u.get() * 2.0)
/// }
///
/// assert_eq!(double(Hz::new(220.0)), Hz::new(440.0));
/// ```
pub trait Unit: Quantity + Clone + core::fmt::Debug + PartialEq {
    /// Creates a value from an `f64` that is already in this unit.
    ///
    /// For most types the number is kept as it is, even NaN. A type that holds a range limits
    /// it instead: a value outside the range becomes the nearest end, and NaN becomes the
    /// type's neutral value (`Pan::from_raw(f64::NAN)` is 0.0, centre, and `Pan::from_raw(9.0)`
    /// is 1.0, hard right). Use `new` on such a type to get `None` for an out-of-range value,
    /// and a conversion method such as [`Db::from_amplitude`](crate::Db::from_amplitude) to
    /// convert between units.
    fn from_raw(v: f64) -> Self;

    /// `true` if values of this type are angles on a circle, so that a value past one end of the
    /// range is the same as one near the other end (359 degrees is next to 0 degrees) and a
    /// move between two of them takes the shorter way round.
    ///
    /// It is `false` unless the type lists the `Circular` ability, as
    /// [`Azimuth`](crate::Azimuth) does.
    const CIRCULAR: bool = false;

    /// Creates a value from `v`, or returns `None` if the type does not accept `v`.
    ///
    /// A type that holds a range refuses a value outside it, and every other type refuses NaN
    /// and infinity. Use it for a number that comes from a user; use
    /// [`from_raw`](Self::from_raw) for one you trust.
    #[must_use]
    fn from_raw_checked(v: f64) -> Option<Self> {
        v.is_finite().then(|| Self::from_raw(v))
    }
}

/// A type that can give its value as an `f64`: every [`Unit`], and every type that holds a range
/// of `f64`s, such as [`SampleRate`](crate::SampleRate).
///
/// Integer types such as [`Samples`](crate::Samples) do not implement it. Each type also has an
/// inherent `get` with the same result; use `Quantity::get` in generic code. A `Quantity` can be
/// converted to `f32` or `f64` data with [`Real::from_unit`](crate::Real::from_unit).
///
/// # Examples
///
/// ```
/// use tutti_units::{Quantity, Seconds};
///
/// fn as_f64(q: impl Quantity) -> f64 {
///     q.get()
/// }
///
/// assert_eq!(as_f64(Seconds::new(0.5)), 0.5);
/// ```
pub trait Quantity: Copy {
    /// Returns the value as an `f64`.
    fn get(self) -> f64;
}

// One way per conversion. Between a unit and its own bare number there is no `From`: a bare
// float becomes a unit with `new` and leaves with `get` (`Unit::from_raw` and `Quantity::get`
// in generic code), so the quantity is named where the number is written. Between two units
// there is one named method, on the unit the value comes from (`Cents::to_semitones`,
// `Phase::to_radians`) or the one it lands on (`Db::from_amplitude`), and no `From` beside it.
// A conversion that needs a second input (`Seconds::to_samples` takes a `SampleRate`) or lands on
// a bare scalar (`to_pitch_ratio`) is a named method too. The omission ledgers in the domain
// tests record each omitted conversion.

#[cfg(test)]
mod tests;
