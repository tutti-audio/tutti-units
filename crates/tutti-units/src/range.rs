//! `RangeChecked` and `OutOfRange`.

use core::fmt;

/// A type that only holds values in a range, such as [`Pan`](crate::Pan) (-1 to 1).
///
/// The `new` of such a type returns `None` for a value outside the range, and its `TryFrom` returns
/// an [`OutOfRange`]. Types written with `#[derive(Unit)]` and `range(..)` implement this trait. It
/// gives the name and the range that the error message prints.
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

/// The error for a value outside the range of the type `T`. It holds the rejected value.
///
/// `T` is a [`RangeChecked`] type, and `Pan::try_from(2.0)` is one way to get this error. The
/// message names the type and the range, such as `Voices: 9 is not within 1..=8`.
///
/// `Debug` prints the type and the value, `OutOfRange<Voices>(9)`. The error is `Copy`,
/// `PartialEq`, `Eq` and `Hash` exactly when the value is, so an integer gives an `Eq` error and an
/// `f64` does not.
///
/// # Examples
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
