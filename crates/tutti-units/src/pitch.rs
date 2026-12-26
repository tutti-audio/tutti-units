//! `Semitones`, `Cents`, `Octaves` and `FrequencyRatio`.

use crate::{Hz, Unit};

/// A distance between two pitches in semitones, the steps of a piano keyboard: 12 make an octave.
///
/// A positive interval is higher. Create one with [`Semitones::new`], which may hold a fraction,
/// or with `Semitones::finite` for a number from a user.
///
/// # Examples
///
/// An octave up doubles the frequency:
///
/// ```
/// use tutti_units::{Cents, Semitones};
///
/// assert_eq!(Semitones::OCTAVE.to_cents(), Cents::new(1200.0));
/// assert_eq!(Semitones::OCTAVE.to_pitch_ratio(), 2.0);
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(Default, Ordered, Bounded, Additive, Signed, Scalable, Atomic)]
pub struct Semitones(f64);

impl Semitones {
    /// An interval of zero semitones: the same pitch.
    pub const UNISON: Semitones = Semitones(0.0);

    /// An interval of one octave, 12 semitones.
    pub const OCTAVE: Semitones = Semitones(12.0);

    /// Returns this interval in cents (100 cents per semitone).
    ///
    /// # Examples
    ///
    /// A semitone is 100 cents:
    ///
    /// ```
    /// use tutti_units::{Cents, Semitones};
    ///
    /// assert_eq!(Semitones::new(1.0).to_cents(), Cents::new(100.0));
    /// ```
    #[inline]
    #[must_use]
    pub fn to_cents(self) -> Cents {
        Cents(self.0 * 100.0)
    }

    /// Returns this interval in octaves (12 semitones per octave).
    ///
    /// ```
    /// use tutti_units::{Octaves, Semitones};
    /// assert_eq!(Semitones::new(18.0).to_octaves(), Octaves::new(1.5));
    /// ```
    #[inline]
    #[must_use]
    pub fn to_octaves(self) -> Octaves {
        Octaves(self.0 / 12.0)
    }

    /// Returns the ratio between the frequencies of the two pitches, `2^(semitones / 12)`.
    ///
    /// For example 12 semitones gives 2.0. The result is an `f64` and not a
    /// [`FrequencyRatio`], because a large interval overflows to infinity, which a
    /// `FrequencyRatio` cannot hold.
    ///
    /// # Examples
    ///
    /// An octave up doubles the frequency, and an octave down halves it:
    ///
    /// ```
    /// use tutti_units::Semitones;
    ///
    /// assert_eq!(Semitones::new(12.0).to_pitch_ratio(), 2.0);
    /// assert_eq!(Semitones::new(-12.0).to_pitch_ratio(), 0.5);
    /// ```
    #[inline]
    #[must_use]
    pub fn to_pitch_ratio(self) -> f64 {
        libm::exp2(self.0 / 12.0)
    }

    /// Returns the interval in semitones between two frequencies of this ratio, `12 * log2(ratio)`.
    ///
    /// It is the inverse of [`to_pitch_ratio`](Self::to_pitch_ratio).
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_units::{FrequencyRatio, Semitones};
    ///
    /// assert_eq!(Semitones::from_pitch_ratio(FrequencyRatio::OCTAVE), Semitones::OCTAVE);
    /// ```
    #[inline]
    #[must_use]
    pub fn from_pitch_ratio(ratio: FrequencyRatio) -> Semitones {
        Semitones(12.0 * libm::log2(ratio.get()))
    }
}

/// A distance between two pitches in cents, hundredths of a semitone: 1200 make an octave.
///
/// Cents are the usual unit for fine tuning. Create one with [`Cents::new`], or with
/// `Cents::finite` for a number from a user.
///
/// # Examples
///
/// ```
/// use tutti_units::{Cents, Semitones};
///
/// assert_eq!(Cents::new(100.0), Cents::SEMITONE);
/// assert_eq!(Cents::new(1200.0).to_semitones(), Semitones::new(12.0));
/// assert_eq!(Cents::new(1200.0).to_pitch_ratio(), 2.0);
/// ```
///
/// # Arithmetic
///
/// `Cents` can be scaled by an `f64`, so `cents / 100.0` is still `Cents`, not a number of
/// semitones. Use [`to_semitones`](Cents::to_semitones) to convert.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(Default, Ordered, Bounded, Additive, Signed, Scalable, Ratio, Atomic)]
pub struct Cents(f64);

impl Cents {
    /// An interval of one semitone, 100 cents.
    pub const SEMITONE: Cents = Cents(100.0);

    /// Returns this interval in semitones (100 cents per semitone).
    ///
    /// ```
    /// use tutti_units::{Cents, Semitones};
    /// assert_eq!(Cents::new(1200.0).to_semitones(), Semitones::new(12.0));
    /// ```
    #[inline]
    #[must_use]
    pub fn to_semitones(self) -> Semitones {
        Semitones(self.0 / 100.0)
    }

    /// Returns this interval in octaves (1200 cents per octave).
    ///
    /// ```
    /// use tutti_units::{Cents, Octaves};
    /// assert_eq!(Cents::new(600.0).to_octaves(), Octaves::new(0.5));
    /// ```
    #[inline]
    #[must_use]
    pub fn to_octaves(self) -> Octaves {
        Octaves(self.0 / 1200.0)
    }

    /// Returns the ratio between the frequencies of the two pitches, `2^(cents / 1200)`.
    ///
    /// For example 1200 cents gives 2.0.
    ///
    /// # Examples
    ///
    /// 1200 cents is one octave:
    ///
    /// ```
    /// use tutti_units::Cents;
    ///
    /// assert_eq!(Cents::new(1200.0).to_pitch_ratio(), 2.0);
    /// ```
    #[inline]
    #[must_use]
    pub fn to_pitch_ratio(self) -> f64 {
        libm::exp2(self.0 / 1200.0)
    }

    /// Returns the interval in cents that corresponds to a frequency ratio,
    /// `1200 * log2(ratio)`. It is the inverse of [`to_pitch_ratio`](Self::to_pitch_ratio).
    ///
    /// This never fails, because a [`FrequencyRatio`] is always greater than zero.
    ///
    /// # Examples
    ///
    /// From two frequencies to the cents between them:
    ///
    /// ```
    /// use tutti_units::{Cents, Hz};
    ///
    /// let ratio = Hz::new(880.0).ratio_to(Hz::new(440.0)).unwrap();
    /// assert_eq!(Cents::from_pitch_ratio(ratio), Cents::new(1200.0));
    /// ```
    #[inline]
    #[must_use]
    pub fn from_pitch_ratio(ratio: FrequencyRatio) -> Cents {
        Cents(1200.0 * libm::log2(ratio.get()))
    }
}

/// A distance between two pitches in octaves: each octave up doubles the frequency.
///
/// It also measures the width of a frequency band. A positive interval is higher. Create one with
/// [`Octaves::new`], or with `Octaves::finite` for a number from a user.
///
/// # Examples
///
/// ```
/// use tutti_units::{Cents, Octaves, Semitones};
///
/// assert_eq!(Octaves::new(2.0).to_semitones(), Semitones::new(24.0));
/// assert_eq!(Octaves::new(0.5).to_cents(), Cents::new(600.0));
/// assert_eq!(Octaves::new(2.0).to_pitch_ratio(), 4.0);
/// assert_eq!(Octaves::finite(f64::NAN), None);
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(Default, Ordered, Bounded, Additive, Signed, Scalable, Ratio, Atomic)]
pub struct Octaves(f64);

impl Octaves {
    /// Returns this interval in semitones (12 per octave).
    ///
    /// See the [type's example](Octaves#examples).
    #[inline]
    #[must_use]
    pub fn to_semitones(self) -> Semitones {
        Semitones(self.0 * 12.0)
    }

    /// Returns this interval in cents (1200 per octave).
    ///
    /// See the [type's example](Octaves#examples).
    #[inline]
    #[must_use]
    pub fn to_cents(self) -> Cents {
        Cents(self.0 * 1200.0)
    }

    /// Returns the ratio between the frequencies an interval apart, `2^octaves`.
    ///
    /// The result is an `f64` and not a [`FrequencyRatio`], because a large interval overflows
    /// to infinity, which a `FrequencyRatio` cannot hold.
    ///
    /// See the [type's example](Octaves#examples).
    #[inline]
    #[must_use]
    pub fn to_pitch_ratio(self) -> f64 {
        libm::exp2(self.0)
    }

    /// Returns the interval in octaves that corresponds to a frequency ratio, `log2(ratio)`. It
    /// is the inverse of [`to_pitch_ratio`](Self::to_pitch_ratio).
    ///
    /// # Examples
    ///
    /// Twice the frequency is one octave:
    ///
    /// ```
    /// use tutti_units::{FrequencyRatio, Octaves};
    ///
    /// assert_eq!(Octaves::from_pitch_ratio(FrequencyRatio::OCTAVE), Octaves::new(1.0));
    /// ```
    #[inline]
    #[must_use]
    pub fn from_pitch_ratio(ratio: FrequencyRatio) -> Octaves {
        Octaves(libm::log2(ratio.get()))
    }
}

/// How many times one frequency goes into another: 2.0 is an octave above.
///
/// It places a harmonic or an FM operator relative to a base frequency. A ratio that is not a
/// whole number gives a partial that is out of tune with the base (*inharmonic*).
///
/// Create one with [`FrequencyRatio::new`], which returns `None` unless the value is finite and
/// above zero, or take it from [`Hz::ratio_to`].
///
/// # Examples
///
/// Multiplying a frequency by a ratio gives a frequency:
///
/// ```
/// use tutti_units::{FrequencyRatio, Hz};
///
/// assert_eq!(Hz::new(440.0) * FrequencyRatio::new(1.5).unwrap(), Hz::new(660.0));
/// assert_eq!(Hz::new(440.0) * FrequencyRatio::OCTAVE, Hz::new(880.0));
/// assert_eq!(FrequencyRatio::new(0.0), None);
/// ```
///
/// # Arithmetic
///
/// `FrequencyRatio` can be compared. It has no `*` or `+` with another ratio, because the result
/// could leave the range: multiply through [`Hz`] instead, `f * a * b`.
///
/// `TryFrom<f64>` refuses what `new` refuses, and [`Unit::from_raw`] moves a number into the range
/// instead.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(min = f64::MIN_POSITIVE, max = f64::MAX), Atomic)]
pub struct FrequencyRatio(f64);

// Deliberately absent: `FrequencyRatio * FrequencyRatio` and `+` (see `# Arithmetic` above),
// `Hz / Hz -> FrequencyRatio` (`Hz` already gives `Hz / Hz -> f64`; the checked conversion is
// `Hz::ratio_to`), and `From<f64>`.
impl FrequencyRatio {
    /// The ratio 1.0: the base frequency itself.
    pub const UNISON: Self = Self(1.0);

    /// The ratio 2.0: twice the base frequency, one octave above.
    pub const OCTAVE: Self = Self(2.0);
}

/// Returns `rhs` multiplied by the ratio.
impl core::ops::Mul<Hz> for FrequencyRatio {
    type Output = Hz;
    #[inline]
    fn mul(self, rhs: Hz) -> Hz {
        rhs * self
    }
}

/// Returns the frequency multiplied by `rhs`.
impl core::ops::Mul<FrequencyRatio> for Hz {
    type Output = Hz;
    #[inline]
    fn mul(self, rhs: FrequencyRatio) -> Hz {
        Hz::new(self.get() * rhs.0)
    }
}

#[cfg(test)]
mod tests;
