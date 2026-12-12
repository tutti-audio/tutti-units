//! [`LineRange`], the range a value is held to.

use crate::Quantity;

/// The range a line value is held to: `start..=end` in the unit `U`, either end
/// possibly infinite.
///
/// Neither end is NaN and `start <= end` ([`new`](Self::new) refuses what is
/// not), so a clamp by it cannot panic or yield NaN, and an infinite end is no
/// clamp on that side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineRange<U> {
    start: U,
    end: U,
}

/// Reads `(start, end)` through [`LineRange::new`], so a document cannot hold a range it refuses.
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl<'de, U: Quantity + serde::Deserialize<'de>> serde::Deserialize<'de> for LineRange<U> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (start, end) = <(U, U) as serde::Deserialize>::deserialize(deserializer)?;
        Self::new(start, end).ok_or_else(|| {
            serde::de::Error::custom(
                "a line range has neither end NaN and its start at most its end",
            )
        })
    }
}

/// Writes the pair `(start, end)`.
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl<U: serde::Serialize> serde::Serialize for LineRange<U> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        (&self.start, &self.end).serialize(serializer)
    }
}

impl<U: Quantity> LineRange<U> {
    /// `start..=end`, or `None` when either end is NaN or `start` exceeds `end`.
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
    pub fn new(start: U, end: U) -> Option<Self> {
        // `start <= end` is false when either end is NaN.
        (start.get() <= end.get()).then_some(Self { start, end })
    }

    /// The lowest value.
    #[inline]
    #[must_use]
    pub fn start(self) -> U {
        self.start
    }

    /// The highest value.
    #[inline]
    #[must_use]
    pub fn end(self) -> U {
        self.end
    }
}
