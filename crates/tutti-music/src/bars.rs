//! [`BarNumber`] and [`BarCount`]: a bar's position on the timeline and a number of bars, an
//! affine pair of integer quantities like `Beat` and `BeatDuration`.

use core::fmt;
use core::ops::{Add, AddAssign, Mul, Neg, Sub, SubAssign};

/// A bar's position on the timeline.
///
/// **1-based**: bar 1 is the first bar, which is what every display and every musician means.
/// Bar 0 and below are legal and describe pre-roll: a count-in sits at negative beats.
///
/// CLAP's `bar_number` is **0-based** ("bar at song pos 0 has the number 0", `events.h`), so a
/// caller converts at that edge with [`index`](Self::index).
///
/// A position, not a count: `BarNumber + BarNumber` has no meaning without an origin, exactly as
/// `Beat + Beat` does not. Subtracting two gives a [`BarCount`].
///
/// ```
/// use tutti_music::{BarCount, BarNumber};
///
/// assert_eq!(BarNumber::new(7) - BarNumber::new(2), BarCount::new(5));
/// // Bar 1 is the first bar; its 0-based index, which CLAP's `bar_number` wants, is 0.
/// assert_eq!(BarNumber::FIRST.index(), 0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct BarNumber(i64);

/// A number of bars: the displacement between two [`BarNumber`]s.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct BarCount(i64);

impl BarNumber {
    /// The first bar of the timeline.
    pub const FIRST: Self = Self(1);

    /// Wraps a **1-based** bar number. For a 0-based index use
    /// [`from_index`](Self::from_index).
    #[inline]
    #[must_use]
    pub const fn new(n: i64) -> Self {
        Self(n)
    }

    /// Returns the 1-based bar number as displayed. Signed, so a pickup bar before bar 1 is
    /// representable.
    #[inline]
    #[must_use]
    pub const fn get(self) -> i64 {
        self.0
    }

    /// Returns how many whole bars precede this one: `BarNumber::new(1)` yields `0`.
    ///
    /// The 1-based/0-based conversion, in one place, so callers indexing from a bar number do
    /// not each re-derive the off-by-one.
    #[inline]
    #[must_use]
    pub const fn index(self) -> i64 {
        self.0 - 1
    }

    /// Creates a bar number from a 0-based index, the inverse of [`index`](Self::index).
    #[inline]
    #[must_use]
    pub const fn from_index(index: i64) -> Self {
        Self(index + 1)
    }
}

impl BarCount {
    /// Wraps a signed displacement in bars. Negative counts run backwards.
    #[inline]
    #[must_use]
    pub const fn new(n: i64) -> Self {
        Self(n)
    }

    /// Returns the raw displacement in bars.
    #[inline]
    #[must_use]
    pub const fn get(self) -> i64 {
        self.0
    }
}

impl fmt::Display for BarNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

impl fmt::Display for BarCount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

// `BarNumber` and `BarCount` are an affine pair. Deliberately absent: `BarNumber + BarNumber`,
// which needs an origin. `BarCount` adds, subtracts and negates, and scales by an integer;
// a fraction of a bar is a `BeatDuration`, not a `BarCount`, so there is no `Div`.

impl Sub for BarNumber {
    type Output = BarCount;
    #[inline]
    fn sub(self, rhs: Self) -> BarCount {
        BarCount(self.0 - rhs.0)
    }
}

impl Add<BarCount> for BarNumber {
    type Output = Self;
    #[inline]
    fn add(self, rhs: BarCount) -> Self {
        Self(self.0 + rhs.0)
    }
}

impl Sub<BarCount> for BarNumber {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: BarCount) -> Self {
        Self(self.0 - rhs.0)
    }
}

impl AddAssign<BarCount> for BarNumber {
    #[inline]
    fn add_assign(&mut self, rhs: BarCount) {
        self.0 += rhs.0;
    }
}

impl SubAssign<BarCount> for BarNumber {
    #[inline]
    fn sub_assign(&mut self, rhs: BarCount) {
        self.0 -= rhs.0;
    }
}

impl Add for BarCount {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self(self.0 + rhs.0)
    }
}

impl Sub for BarCount {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Self(self.0 - rhs.0)
    }
}

impl AddAssign for BarCount {
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        self.0 += rhs.0;
    }
}

impl SubAssign for BarCount {
    #[inline]
    fn sub_assign(&mut self, rhs: Self) {
        self.0 -= rhs.0;
    }
}

impl Neg for BarCount {
    type Output = Self;
    #[inline]
    fn neg(self) -> Self {
        Self(-self.0)
    }
}

impl Mul<i64> for BarCount {
    type Output = Self;
    #[inline]
    fn mul(self, k: i64) -> Self {
        Self(self.0 * k)
    }
}

impl Mul<BarCount> for i64 {
    type Output = BarCount;
    #[inline]
    fn mul(self, count: BarCount) -> BarCount {
        BarCount(self * count.0)
    }
}

// A bar number is built from an `i64` with `new` and read with `get`. The plugin ABIs that
// carry bar numbers as `i32` get the impls below: a widening the ABI hands over by
// construction, and its narrowing back, which refuses a bar outside `i32`.
impl From<i32> for BarNumber {
    #[inline]
    fn from(n: i32) -> Self {
        Self(i64::from(n))
    }
}

impl TryFrom<BarNumber> for i32 {
    type Error = core::num::TryFromIntError;

    #[inline]
    fn try_from(b: BarNumber) -> Result<Self, Self::Error> {
        i32::try_from(b.0)
    }
}

#[cfg(test)]
mod tests;
