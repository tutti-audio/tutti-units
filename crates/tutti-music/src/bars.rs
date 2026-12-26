use core::fmt;
use core::ops::{Add, AddAssign, Mul, Neg, Sub, SubAssign};

/// The number of a bar in a piece, counted from 1.
///
/// A *bar* is a group of beats, and bar 1 is the first. Bar 0 and below come before the piece
/// starts, as in a count-in. Two bar numbers cannot be added, but subtracting them gives a
/// [`BarCount`].
///
/// Arithmetic stops at the ends of an `i64` instead of overflowing. The default is
/// [`FIRST`](Self::FIRST).
///
/// # Examples
///
/// ```
/// use tutti_music::{BarCount, BarNumber};
///
/// assert_eq!(BarNumber::new(7) - BarNumber::new(2), BarCount::new(5));
/// // Some plugin formats, such as CLAP, count bars from 0.
/// assert_eq!(BarNumber::FIRST.index(), 0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct BarNumber(i64);

impl Default for BarNumber {
    /// Returns [`FIRST`](Self::FIRST).
    #[inline]
    fn default() -> Self {
        Self::FIRST
    }
}

/// A number of bars: the distance between two [`BarNumber`]s.
///
/// Arithmetic stops at the ends of an `i64` instead of overflowing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct BarCount(i64);

impl BarNumber {
    /// The first bar of the piece.
    pub const FIRST: Self = Self(1);

    /// Creates a bar number, counted from 1.
    ///
    /// For a number counted from 0, use [`from_index`](Self::from_index).
    ///
    /// See [`index`](Self::index#examples) for an example.
    #[inline]
    #[must_use]
    pub const fn new(n: i64) -> Self {
        Self(n)
    }

    /// Returns the bar number as a musician reads it, counted from 1.
    ///
    /// See [`index`](Self::index#examples) for an example.
    #[inline]
    #[must_use]
    pub const fn get(self) -> i64 {
        self.0
    }

    /// Returns the bar number counted from 0: bar 1 gives 0.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::BarNumber;
    ///
    /// assert_eq!(BarNumber::new(1).index(), 0);
    /// assert_eq!(BarNumber::from_index(0), BarNumber::FIRST);
    /// assert_eq!(BarNumber::FIRST.get(), 1); // as a musician reads it
    /// ```
    #[inline]
    #[must_use]
    pub const fn index(self) -> i64 {
        self.0.saturating_sub(1)
    }

    /// Creates a bar number from one counted from 0.
    ///
    /// It is the inverse of [`index`](Self::index).
    ///
    /// See [`index`](Self::index#examples) for an example.
    #[inline]
    #[must_use]
    pub const fn from_index(index: i64) -> Self {
        Self(index.saturating_add(1))
    }
}

impl BarCount {
    /// Creates a count of bars. A negative count goes backwards.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::{BarCount, BarNumber};
    ///
    /// assert_eq!(BarNumber::new(5) + BarCount::new(-2), BarNumber::new(3));
    /// assert_eq!(BarCount::new(-2).get(), -2);
    /// ```
    #[inline]
    #[must_use]
    pub const fn new(n: i64) -> Self {
        Self(n)
    }

    /// Returns the number of bars, negative for backwards.
    ///
    /// See [`new`](Self::new#examples) for an example.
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
        BarCount(self.0.saturating_sub(rhs.0))
    }
}

impl Add<BarCount> for BarNumber {
    type Output = Self;
    #[inline]
    fn add(self, rhs: BarCount) -> Self {
        Self(self.0.saturating_add(rhs.0))
    }
}

impl Sub<BarCount> for BarNumber {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: BarCount) -> Self {
        Self(self.0.saturating_sub(rhs.0))
    }
}

impl AddAssign<BarCount> for BarNumber {
    #[inline]
    fn add_assign(&mut self, rhs: BarCount) {
        self.0 = self.0.saturating_add(rhs.0);
    }
}

impl SubAssign<BarCount> for BarNumber {
    #[inline]
    fn sub_assign(&mut self, rhs: BarCount) {
        self.0 = self.0.saturating_sub(rhs.0);
    }
}

impl Add for BarCount {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self(self.0.saturating_add(rhs.0))
    }
}

impl Sub for BarCount {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Self(self.0.saturating_sub(rhs.0))
    }
}

impl AddAssign for BarCount {
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        self.0 = self.0.saturating_add(rhs.0);
    }
}

impl SubAssign for BarCount {
    #[inline]
    fn sub_assign(&mut self, rhs: Self) {
        self.0 = self.0.saturating_sub(rhs.0);
    }
}

impl Neg for BarCount {
    type Output = Self;
    #[inline]
    fn neg(self) -> Self {
        Self(self.0.saturating_neg())
    }
}

impl Mul<i64> for BarCount {
    type Output = Self;
    #[inline]
    fn mul(self, k: i64) -> Self {
        Self(self.0.saturating_mul(k))
    }
}

impl Mul<BarCount> for i64 {
    type Output = BarCount;
    #[inline]
    fn mul(self, count: BarCount) -> BarCount {
        BarCount(self.saturating_mul(count.0))
    }
}

// Plugin APIs that carry bar numbers as `i32` convert with the impls below: widening always
// works, and narrowing back refuses a bar outside `i32`.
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
