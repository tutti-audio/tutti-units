//! `RoundFrom`, `RoundInto`, `TryRoundFrom` and `TryRoundInto`: conversions that may round.

use core::convert::Infallible;

/// A conversion that never fails but may round, between two forms of one quantity.
///
/// Use it where std's [`From`] does not fit, because `From` is for exact conversions. One case
/// is moving a pan from -1..=1 to the 0..=1 scale of a plugin format, which can round in the
/// last bit.
///
/// # Rules for implementing it
///
/// - The result is the same quantity as the input, written in the target's representation.
/// - It may differ from the exact conversion only by rounding to the target's precision. The
///   implementation's documentation says how it rounds and how far the result can be from the
///   exact value.
/// - It never fails and never clamps. A conversion that can meet a value outside the target's
///   range is [`TryRoundFrom`] (or [`TryFrom`], if it is exact).
///
/// Every exact conversion is also a rounding one: `U: RoundFrom<T>` holds whenever
/// `U: From<T>`, and every type converts to itself. So a function that takes
/// `impl RoundInto<U>` accepts more than one that takes `impl Into<U>`.
///
/// Implement `RoundFrom` and use [`RoundInto`] in bounds, as with `From` and `Into`.
///
/// # Examples
///
/// A crate with its own representation of a pan implements the conversions both ways; the
/// orphan rule allows both in the crate that owns the type.
///
/// ```
/// use tutti_units::{Pan, RoundFrom, RoundInto};
///
/// /// A pan on 0..=1, centre 0.5.
/// #[derive(Clone, Copy, Debug, PartialEq)]
/// struct UnitPan(f64);
///
/// /// `(x + 1) / 2`: the sum rounds once, to the nearest `f64`; halving is exact.
/// impl RoundFrom<Pan> for UnitPan {
///     fn round_from(pan: Pan) -> UnitPan {
///         UnitPan((pan.get() + 1.0) / 2.0)
///     }
/// }
///
/// fn send(pan: impl RoundInto<UnitPan>) -> UnitPan {
///     pan.round_into()
/// }
///
/// assert_eq!(send(Pan::LEFT), UnitPan(0.0));
/// assert_eq!(send(UnitPan(0.25)), UnitPan(0.25)); // its own type passes as it is
/// ```
pub trait RoundFrom<T>: Sized {
    /// Converts `value`, rounding to the precision of `Self`.
    ///
    /// See the [example of `RoundFrom`](RoundFrom#examples).
    fn round_from(value: T) -> Self;
}

/// Converts into another type, rounding: `value.round_into()` is `U::round_from(value)`.
///
/// Implement [`RoundFrom`]; this trait is implemented for every pair that implements it. Use it
/// as the bound of a parameter that accepts a value to convert with rounding.
pub trait RoundInto<U>: Sized {
    /// Converts `self`, rounding to the precision of `U`.
    ///
    /// See the [example of `RoundFrom`](RoundFrom#examples).
    fn round_into(self) -> U;
}

/// A conversion that may round and may fail, because the target has a narrower range.
///
/// An example is a beat position written as a fixed-point integer. The rules are those of
/// [`RoundFrom`], except that a value outside the target's range is an error and is never
/// clamped.
///
/// Every [`RoundFrom`] conversion is also a `TryRoundFrom` that cannot fail, with [`Infallible`]
/// as its error.
///
/// # Examples
///
/// ```
/// use tutti_units::{Beat, TryRoundFrom, TryRoundInto};
///
/// /// A beat position in units of 2^-31 beat.
/// #[derive(Clone, Copy, Debug, PartialEq)]
/// struct FixedBeat(i64);
///
/// #[derive(Debug, PartialEq)]
/// struct OutOfRange;
///
/// /// Rounds to the nearest 2^-31 beat, half away from zero.
/// impl TryRoundFrom<Beat> for FixedBeat {
///     type Error = OutOfRange;
///     fn try_round_from(beat: Beat) -> Result<FixedBeat, OutOfRange> {
///         let scaled = (beat.get() * 2f64.powi(31)).round();
///         // i64::MAX as f64 is 2^63, one past the largest i64.
///         if scaled >= -(2f64.powi(63)) && scaled < 2f64.powi(63) {
///             Ok(FixedBeat(scaled as i64))
///         } else {
///             Err(OutOfRange)
///         }
///     }
/// }
///
/// assert_eq!(Beat::new(1.5).try_round_into(), Ok(FixedBeat(3 << 30)));
/// assert_eq!(FixedBeat::try_round_from(Beat::new(1e10)), Err(OutOfRange));
/// ```
pub trait TryRoundFrom<T>: Sized {
    /// The error for a value outside the range of `Self`.
    type Error;

    /// Converts `value`, rounding to the precision of `Self`.
    ///
    /// # Errors
    ///
    /// Returns [`Self::Error`] if `value` is outside the range of `Self`.
    ///
    /// See the [example of `TryRoundFrom`](TryRoundFrom#examples), which shows both results.
    fn try_round_from(value: T) -> Result<Self, Self::Error>;
}

/// Converts into a narrower type: `value.try_round_into()` is `U::try_round_from(value)`.
///
/// Implement [`TryRoundFrom`]; this trait is implemented for every pair that implements it.
pub trait TryRoundInto<U>: Sized {
    /// The error for a value outside the range of `U`.
    type Error;

    /// Converts `self`, rounding to the precision of `U`.
    ///
    /// # Errors
    ///
    /// Returns [`Self::Error`] if `self` is outside the range of `U`.
    ///
    /// See the [example of `TryRoundFrom`](TryRoundFrom#examples).
    fn try_round_into(self) -> Result<U, Self::Error>;
}

impl<T, U: From<T>> RoundFrom<T> for U {
    #[inline]
    fn round_from(value: T) -> U {
        U::from(value)
    }
}

impl<T, U: RoundFrom<T>> RoundInto<U> for T {
    #[inline]
    fn round_into(self) -> U {
        U::round_from(self)
    }
}

impl<T, U: RoundFrom<T>> TryRoundFrom<T> for U {
    type Error = Infallible;

    #[inline]
    fn try_round_from(value: T) -> Result<U, Infallible> {
        Ok(U::round_from(value))
    }
}

impl<T, U: TryRoundFrom<T>> TryRoundInto<U> for T {
    type Error = U::Error;

    #[inline]
    fn try_round_into(self) -> Result<U, U::Error> {
        U::try_round_from(self)
    }
}
