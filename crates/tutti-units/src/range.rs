//! The refused-raw error of every range-checked type, and the trait that names its raw.

use core::fmt;

/// A value type that holds only the raws of one range: a [`SampleRate`](crate::SampleRate), a
/// [`Pan`](crate::Pan), or any type written with `#[derive(Unit)]` and `range(..)`, which
/// implements it.
///
/// The type's `new` refuses a raw outside the range and `TryFrom<Raw>` refuses it as an
/// [`OutOfRange`] of the type. This trait is the one place that names the raw and the words of
/// the range; a caller reads them off the type, never off a per-type error.
pub trait RangeChecked: Copy {
    /// The primitive or unit the type wraps, and the type of `new`'s argument and `get`'s result.
    type Raw: Copy + fmt::Debug;

    /// The type's name, as its error shows it.
    const NAME: &'static str;

    /// The range in words, as the error shows it after "is not": `within 1..=8`,
    /// `finite and above zero`.
    const RANGE: &'static str;
}

/// A raw value that the range-checked type `T` refuses, and the value refused.
///
/// `TryFrom<T::Raw> for T` returns it. Its text names the type and the range
/// (`Voices: 9 is not within 1..=8`), and its `Debug` the type and the raw
/// (`OutOfRange<Voices>(9)`). It is `Copy`, `PartialEq`, `Eq` and `Hash` exactly when the raw is,
/// so an integer raw gives an `Eq` error and an `f64` raw does not.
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
    /// The refused raw.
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
