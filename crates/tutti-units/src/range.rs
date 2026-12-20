//! `RangeChecked` and `OutOfRange`.

use core::fmt;

/// A type that holds only the values in some range, such as [`SampleRate`](crate::SampleRate)
/// (greater than zero) or [`Pan`](crate::Pan) (-1 to 1).
///
/// Types written with `#[derive(Unit)]` and `range(..)` implement it. Their `new` returns
/// `None` for a value outside the range, and `TryFrom` returns an [`OutOfRange`]. The trait
/// gives the name of the type and a description of its range, which [`OutOfRange`] uses in its
/// message.
///
/// # Examples
///
/// ```
/// use tutti_units::{Pan, RangeChecked};
///
/// assert_eq!(<Pan as RangeChecked>::NAME, "Pan");
/// assert_eq!(<Pan as RangeChecked>::RANGE, "within -1..=1");
/// ```
pub trait RangeChecked: Copy {
    /// The type that the value wraps, such as `f64` for [`Pan`](crate::Pan).
    ///
    /// It is the argument of `new` and the result of `get`.
    type Raw: Copy + fmt::Debug;

    /// The name of the type, used in the message of [`OutOfRange`].
    const NAME: &'static str;

    /// A description of the allowed values, such as `within 1..=8` or `finite and above zero`,
    /// used in the message of [`OutOfRange`] after the words "is not".
    const RANGE: &'static str;
}

/// A range-checked `f64` type whose range is an interval: [`START`](Self::START) to
/// [`END`](Self::END), both included.
///
/// `#[derive(Unit)]` with `range(min = .., max = ..)` or `range(min = .., max_exclusive = ..)`
/// implements it; for an exclusive end `END` is the largest `f64` below it. A type whose range
/// is a test (`what = .., valid = ..`) has no such ends and does not implement it.
///
/// ```
/// use tutti_units::{Interval, Pan};
///
/// assert_eq!((Pan::START, Pan::END), (-1.0, 1.0));
/// ```
pub trait Interval: RangeChecked<Raw = f64> {
    /// The smallest value.
    const START: f64;
    /// The largest value.
    const END: f64;
}

/// The error returned when a value is outside the range of the [`RangeChecked`] type `T`, for
/// example by `Pan::try_from(2.0)`. It holds the rejected value.
///
/// Its message names the type and the range (`Voices: 9 is not within 1..=8`), and its `Debug`
/// output names the type and the value (`OutOfRange<Voices>(9)`). It is `Copy`, `PartialEq`, `Eq`
/// and `Hash` exactly when `T::Raw` is, so an integer gives an `Eq` error and an `f64` does not.
///
/// ```
/// use tutti_units::{OutOfRange, Pan};
///
/// let refused = Pan::try_from(2.0).unwrap_err();
/// assert_eq!(refused, OutOfRange::<Pan>(2.0));
/// assert_eq!(refused.0, 2.0);
/// assert_eq!(refused.to_string(), "Pan: 2.0 is not within -1..=1");
/// ```
#[derive(thiserror::Error)]
#[error("{}: {:?} is not {}", T::NAME, .0, T::RANGE)]
pub struct OutOfRange<T: RangeChecked>(
    /// The value that was rejected.
    pub T::Raw,
);

impl<T: RangeChecked> Clone for OutOfRange<T> {
    #[inline]
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: RangeChecked> Copy for OutOfRange<T> {}

impl<T: RangeChecked> fmt::Debug for OutOfRange<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "OutOfRange<{}>({:?})", T::NAME, self.0)
    }
}

impl<T: RangeChecked> PartialEq for OutOfRange<T>
where
    T::Raw: PartialEq,
{
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl<T: RangeChecked> Eq for OutOfRange<T> where T::Raw: Eq {}

impl<T: RangeChecked> core::hash::Hash for OutOfRange<T>
where
    T::Raw: core::hash::Hash,
{
    #[inline]
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}
