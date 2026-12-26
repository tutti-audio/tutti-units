//! The traits `Unit` and `Quantity`.

/// A type that wraps one `f64` and can be made from one, such as [`Hz`](crate::Hz).
///
/// Use it as a bound to write code for any such type, for example a store of parameters. Implement
/// it with `#[derive(Unit)]`. Integer types such as [`Samples`](crate::Samples) do not implement
/// it.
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
    /// A plain type such as [`Db`](crate::Db) keeps the number as it is, even NaN. A type with a
    /// range moves a value outside it to the nearest end. NaN becomes the type's neutral value, or
    /// its smallest value if it has none.
    ///
    /// Use `new` on such a type to get `None` instead. To convert between units, use a named method
    /// such as [`Db::from_amplitude`](crate::Db::from_amplitude).
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_units::{Pan, PerTripDecay, SampleRate, Unit};
    ///
    /// assert_eq!(Pan::from_raw(f64::NAN), Pan::default());
    /// assert_eq!(Pan::from_raw(9.0), Pan::RIGHT);
    /// assert_eq!(<SampleRate as Unit>::from_raw(f64::NAN), SampleRate::MIN);
    /// assert_eq!(<PerTripDecay as Unit>::from_raw(-1.0), PerTripDecay::SILENT);
    /// ```
    fn from_raw(v: f64) -> Self;

    /// Whether values of this type are angles on a circle, where 359 degrees is next to 0.
    ///
    /// A move between two such values takes the shorter way round. It is `false` unless the type
    /// lists the `Circular` ability, as [`Azimuth`](crate::Azimuth) does.
    const CIRCULAR: bool = false;

    /// Creates a value from `v`, or returns `None` if the type does not accept it.
    ///
    /// A type with a range refuses a value outside it, and every other type refuses NaN and
    /// infinity. Use this for a number from a user, and [`from_raw`](Self::from_raw) for one you
    /// trust.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_units::{Hz, Pan, Unit};
    ///
    /// assert_eq!(Hz::from_raw_checked(f64::NAN), None);
    /// assert_eq!(<Pan as Unit>::from_raw_checked(2.0), None);
    /// ```
    #[must_use]
    fn from_raw_checked(v: f64) -> Option<Self> {
        v.is_finite().then(|| Self::from_raw(v))
    }
}

/// A type that can give its value as an `f64`, such as [`Hz`](crate::Hz) or [`Pan`](crate::Pan).
///
/// Use it as a bound in generic code that only reads values. Every [`Unit`] is one, and so is every
/// type with a range of `f64`s. Integer types such as [`Samples`](crate::Samples) are not.
///
/// Each type also has its own `get` with the same result.
/// [`Real::from_unit`](crate::Real::from_unit) turns a `Quantity` into `f32` or `f64`.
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
    ///
    /// See the [trait's example](Quantity#examples).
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
