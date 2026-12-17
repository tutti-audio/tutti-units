//! `Semitones`, `Cents`, `CentsSpan` and `FrequencyRatio`.

use crate::{Hz, Unit};

/// An interval between two pitches, in semitones: 12 semitones is one octave. A positive value
/// is higher in pitch.
///
/// # Examples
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
    #[inline]
    #[must_use]
    pub fn to_cents(self) -> Cents {
        Cents(self.0 * 100.0)
    }

    /// Returns the ratio between the frequencies of the two pitches, `2^(semitones / 12)`.
    ///
    /// For example 12 semitones gives 2.0. The result is an `f64` and not a
    /// [`FrequencyRatio`], because a large interval overflows to infinity, which a
    /// `FrequencyRatio` cannot hold.
    #[inline]
    #[must_use]
    pub fn to_pitch_ratio(self) -> f64 {
        libm::exp2(self.0 / 12.0)
    }

    /// Returns the interval in semitones that corresponds to a frequency ratio,
    /// `12 * log2(ratio)`. It is the inverse of [`to_pitch_ratio`](Self::to_pitch_ratio).
    #[inline]
    #[must_use]
    pub fn from_pitch_ratio(ratio: FrequencyRatio) -> Semitones {
        Semitones(12.0 * libm::log2(ratio.get()))
    }
}

/// An interval between two pitches, in cents: 100 cents is one semitone, and 1200 cents one
/// octave.
///
/// # Arithmetic
///
/// `Cents` can be scaled by an `f64`, so `cents / 100.0` is `Cents` and not semitones, which is
/// 100 times too large to be a number of semitones. Use [`to_semitones`](Cents::to_semitones)
/// to convert.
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

    /// Returns the ratio between the frequencies of the two pitches, `2^(cents / 1200)`.
    ///
    /// For example 1200 cents gives 2.0.
    #[inline]
    #[must_use]
    pub fn to_pitch_ratio(self) -> f64 {
        libm::exp2(self.0 / 1200.0)
    }

    /// Returns the interval in cents that corresponds to a frequency ratio,
    /// `1200 * log2(ratio)`. It is the inverse of [`to_pitch_ratio`](Self::to_pitch_ratio).
    ///
    /// This never fails, because a [`FrequencyRatio`] is always greater than zero.
    #[inline]
    #[must_use]
    pub fn from_pitch_ratio(ratio: FrequencyRatio) -> Cents {
        Cents(1200.0 * libm::log2(ratio.get()))
    }
}

/// A distance between two pitches in cents, never negative: for example how far a detune effect
/// spreads its voices from the centre pitch.
///
/// A distance has no direction, so unlike [`Cents`] it cannot be negative.
/// [`new`](CentsSpan::new) returns `None` for NaN, an infinity or a negative value, and so does
/// `TryFrom<f64>`; [`clamped`](CentsSpan::clamped) limits the value instead.
///
/// # Arithmetic
///
/// `CentsSpan` has no `+`, `-`, `*` or negation, because the result could be negative. Convert
/// with [`to_cents`](CentsSpan::to_cents), do the arithmetic on [`Cents`], and call `new` on
/// the result.
///
/// # Examples
///
/// ```
/// use tutti_units::CentsSpan;
///
/// assert_eq!(CentsSpan::new(12.0).map(CentsSpan::get), Some(12.0));
/// assert_eq!(CentsSpan::new(-1.0), None);
/// assert_eq!(CentsSpan::clamped(-1.0), CentsSpan::NEUTRAL);
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(min = 0.0, max = f64::MAX, neutral = 0.0), Atomic)]
pub struct CentsSpan(f64);

impl CentsSpan {
    /// Returns this distance as a [`Cents`] value (an upward interval).
    #[inline]
    #[must_use]
    pub const fn to_cents(self) -> Cents {
        Cents(self.0)
    }

    /// Returns this distance in semitones.
    #[inline]
    #[must_use]
    pub fn to_semitones(self) -> Semitones {
        self.to_cents().to_semitones()
    }
}

/// The ratio between two frequencies, such as the frequency of a harmonic or an FM operator
/// relative to a base frequency: 2.0 is an octave above.
///
/// It is finite and greater than zero; [`new`](FrequencyRatio::new) returns `None` otherwise,
/// and so does `TryFrom<f64>`. A ratio that is not a whole number gives an inharmonic partial.
/// Multiplying an [`Hz`] by a `FrequencyRatio` gives an `Hz`. It is not a
/// [`Unit`].
///
/// # Arithmetic
///
/// `FrequencyRatio` can be compared, but it has no `*` or `+` with another ratio, because the
/// result could overflow or underflow the range: multiply through [`Hz`] instead, `f * a * b`.
///
/// # Examples
///
/// ```
/// use tutti_units::{FrequencyRatio, Hz};
///
/// assert_eq!(Hz::new(440.0) * FrequencyRatio::new(1.5).unwrap(), Hz::new(660.0));
/// assert_eq!(Hz::new(440.0) * FrequencyRatio::OCTAVE, Hz::new(880.0));
/// assert_eq!(FrequencyRatio::new(0.0), None);
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(what = "finite and above zero", valid = |raw| raw > 0.0 && raw <= f64::MAX), Atomic)]
pub struct FrequencyRatio(f64);

// Deliberately absent: `FrequencyRatio * FrequencyRatio` and `+` (see `# Arithmetic` above),
// `Hz / Hz -> FrequencyRatio` (`Hz` already gives `Hz / Hz -> f64`; the checked conversion is
// `FrequencyRatio::new(f / base)`), and `From<f64>`.
impl FrequencyRatio {
    /// The ratio 1.0: the base frequency itself.
    pub const UNISON: Self = Self(1.0);

    /// The ratio 2.0: twice the base frequency, one octave above.
    pub const OCTAVE: Self = Self(2.0);
}

impl PartialOrd for FrequencyRatio {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.0.partial_cmp(&other.0)
    }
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

/// What a domain deliberately lacks is as load-bearing as what it has. Each omitted
/// operator below is a `compile_fail` example, so adding the operator fails a test.
///
/// - `CentsSpan + CentsSpan`, `CentsSpan - CentsSpan`: a difference of two distances can be negative, which is outside the range. Add or subtract as offsets, `to_cents()` and arithmetic on `Cents`, then `CentsSpan::new` the result.
///
/// ```compile_fail,E0369
/// use tutti_units::CentsSpan;
/// let _ = CentsSpan::new(10.0).unwrap() + CentsSpan::new(5.0).unwrap();
/// ```
///
/// ```compile_fail,E0369
/// use tutti_units::CentsSpan;
/// let _ = CentsSpan::new(10.0).unwrap() - CentsSpan::new(5.0).unwrap();
/// ```
///
/// - `CentsSpan * f64`, `-CentsSpan`: a negative factor leaves the range. Scale the raw number and call `new` (or `clamped`, where saturating is meant).
///
/// ```compile_fail,E0369
/// use tutti_units::CentsSpan;
/// let _ = CentsSpan::new(10.0).unwrap() * 2.0;
/// ```
///
/// ```compile_fail,E0600
/// use tutti_units::CentsSpan;
/// let _ = -CentsSpan::new(10.0).unwrap();
/// ```
///
/// - `From<raw> for Unit`: a bare float must not become a unit unnamed at the call site. A range-checked type has `From<CentsSpan> for f64` beside `TryFrom<f64>`.
///
/// ```compile_fail,E0277
/// use tutti_units::CentsSpan;
/// let _: CentsSpan = 1.0_f64.into();
/// ```
#[cfg(doctest)]
struct OmittedPitchOperators;

#[cfg(test)]
mod tests;
