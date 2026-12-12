//! [`LineRange`], the range a value is held to.

use crate::Quantity;

/// The range a line value is held to: `lo..=hi` in the unit `U`, either end
/// possibly infinite.
///
/// Neither end is NaN and `lo <= hi` ([`new`](Self::new) refuses what is
/// not), so a clamp by it cannot panic or yield NaN, and an infinite end is no
/// clamp on that side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineRange<U> {
    lo: U,
    hi: U,
}

/// Reads `(lo, hi)` through [`LineRange::new`], so a document cannot hold a range it refuses.
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl<'de, U: Quantity + serde::Deserialize<'de>> serde::Deserialize<'de> for LineRange<U> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (lo, hi) = <(U, U) as serde::Deserialize>::deserialize(deserializer)?;
        Self::new(lo, hi).ok_or_else(|| {
            serde::de::Error::custom("a line range has neither end NaN and its lo at most its hi")
        })
    }
}

/// Writes the pair `(lo, hi)`.
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl<U: serde::Serialize> serde::Serialize for LineRange<U> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        (&self.lo, &self.hi).serialize(serializer)
    }
}

impl<U: Quantity> LineRange<U> {
    /// `lo..=hi`, or `None` when either end is NaN or `lo` exceeds `hi`.
    ///
    /// ```
    /// use tutti_units::{Hz, LineRange};
    ///
    /// assert!(LineRange::new(Hz::new(20.0), Hz::new(20_000.0)).is_some());
    /// assert!(LineRange::new(Hz::new(f64::NEG_INFINITY), Hz::new(1.0)).is_some());
    /// assert!(LineRange::new(Hz::new(f64::NAN), Hz::new(1.0)).is_none());
    /// assert!(LineRange::new(Hz::new(2.0), Hz::new(1.0)).is_none());
    /// ```
    #[must_use]
    pub fn new(lo: U, hi: U) -> Option<Self> {
        // `lo <= hi` is false when either end is NaN.
        (lo.get() <= hi.get()).then_some(Self { lo, hi })
    }

    /// The lowest value.
    #[inline]
    #[must_use]
    pub fn lo(self) -> U {
        self.lo
    }

    /// The highest value.
    #[inline]
    #[must_use]
    pub fn hi(self) -> U {
        self.hi
    }
}
