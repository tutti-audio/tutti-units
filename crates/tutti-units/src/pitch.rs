//! Pitch intervals: semitones, cents, a span of cents, and the frequency ratio they are read as.

use crate::{Hz, Unit};

/// Pitch offset in semitones. 12 semitones = 1 octave.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(Default, Ordered, Bounded, Additive, Signed, Scalable, Atomic)]
pub struct Semitones(f64);

impl Semitones {
    /// The unison: no transposition, a pitch ratio of 1.
    pub const UNISON: Semitones = Semitones(0.0);

    /// One octave.
    pub const OCTAVE: Semitones = Semitones(12.0);

    /// This offset in cents. The inverse of [`Cents::to_semitones`], and
    /// likewise a converter rather than a scalar multiply.
    #[inline]
    #[must_use]
    pub fn to_cents(self) -> Cents {
        Cents(self.0 * 100.0)
    }

    /// This offset as a frequency multiplier. 12 semitones doubles the pitch.
    #[inline]
    #[must_use]
    pub fn to_pitch_ratio(self) -> f64 {
        libm::exp2(self.0 / 12.0)
    }

    /// The interval a frequency multiplier spans. Inverse of
    /// [`to_pitch_ratio`](Self::to_pitch_ratio), and the semitone twin of
    /// [`Cents::from_pitch_ratio`].
    #[inline]
    #[must_use]
    pub fn from_pitch_ratio(ratio: FrequencyRatio) -> Semitones {
        Semitones(12.0 * libm::log2(ratio.get()))
    }
}

/// Pitch offset in cents. 100 cents = 1 semitone.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(Default, Ordered, Bounded, Additive, Signed, Scalable, Ratio, Atomic)]
pub struct Cents(f64);

impl Cents {
    /// One semitone.
    pub const SEMITONE: Cents = Cents(100.0);

    /// This offset in semitones.
    ///
    /// A real converter, not `self / 100.0`: `Cents` is `Scalable`, so
    /// `cents / 100.0` compiles and returns **`Cents`** —
    /// a value wrong by 100x whose *type* says it is fine. Sites that divide
    /// the raw `f64` today are correct by luck; this is the form that stays
    /// correct once they hold the typed value.
    #[inline]
    #[must_use]
    pub fn to_semitones(self) -> Semitones {
        Semitones(self.0 / 100.0)
    }

    /// This offset as a frequency multiplier. 1200 cents doubles the pitch.
    #[inline]
    #[must_use]
    pub fn to_pitch_ratio(self) -> f64 {
        libm::exp2(self.0 / 1200.0)
    }

    /// The interval a frequency multiplier spans. Inverse of
    /// [`to_pitch_ratio`](Self::to_pitch_ratio).
    ///
    /// Total: a [`FrequencyRatio`] is finite and above zero, so it has a
    /// logarithm.
    #[inline]
    #[must_use]
    pub fn from_pitch_ratio(ratio: FrequencyRatio) -> Cents {
        Cents(1200.0 * libm::log2(ratio.get()))
    }
}

/// A pitch distance in cents, within `0..=f64::MAX`: how far a unison stack spreads
/// its sub-voices to either side of the written pitch.
///
/// Distinct from [`Cents`], which is a signed offset: a distance has no
/// direction, so a negative one is unwritable rather than clamped at each use.
///
/// **Range-checked**: [`new`](Self::new) refuses NaN, the infinities and
/// anything below zero, and so do `TryFrom<f64>` and serde. [`clamped`](Self::clamped) is the one saturating
/// constructor, for a value that arrives from a lane or a knob;
/// [`Unit::from_raw`] is it too, since a cell holds any float.
///
/// ```
/// use tutti_units::CentsSpan;
///
/// assert_eq!(CentsSpan::new(12.0).map(CentsSpan::get), Some(12.0));
/// assert_eq!(CentsSpan::new(-1.0), None);
/// assert_eq!(CentsSpan::clamped(-1.0), CentsSpan::NEUTRAL);
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(range(error = TryFromCentsSpanError, min = 0.0, max = f64::MAX, neutral = 0.0), Atomic)]
pub struct CentsSpan(f64);

// NOT `Additive` and NOT `Scalable`: a difference or a negative factor leaves
// the range. Do the arithmetic on the raw number and call `new` (or
// `clamped`, where saturating is meant).
impl CentsSpan {
    /// This distance as a signed offset upward.
    #[inline]
    #[must_use]
    pub const fn to_cents(self) -> Cents {
        Cents(self.0)
    }

    /// This distance in semitones.
    #[inline]
    #[must_use]
    pub fn to_semitones(self) -> Semitones {
        self.to_cents().to_semitones()
    }
}

/// An operator's or partial's frequency as a multiple of the base frequency,
/// `fc = ratio * f`: finite and above zero. A ratio that is not a whole number is
/// inharmonic.
///
/// [`new`](Self::new) refuses NaN, the infinities, zero and anything negative, and so
/// do `TryFrom<f64>` and serde. It is a
/// configuration value, not a [`Unit`](crate::Unit).
///
/// ```
/// use tutti_units::{FrequencyRatio, Hz};
///
/// assert_eq!(Hz::new(440.0) * FrequencyRatio::new(1.5).unwrap(), Hz::new(660.0));
/// assert_eq!(Hz::new(440.0) * FrequencyRatio::OCTAVE, Hz::new(880.0));
/// assert_eq!(FrequencyRatio::new(0.0), None);
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(range(error = TryFromFrequencyRatioError, what = "finite and above zero", valid = |raw| raw > 0.0 && raw <= f64::MAX), Atomic)]
pub struct FrequencyRatio(f64);

// Deliberately absent, and the omissions are load-bearing:
//
// - `FrequencyRatio * FrequencyRatio` — two finite positives can overflow to infinity or
//   underflow to zero, so the product is not closed. Multiply through `Hz`: `f * a * b`.
// - `Hz / Hz -> FrequencyRatio` — `Hz`'s `Ratio` already gives `Hz / Hz -> f64`. The
//   checked conversion is `FrequencyRatio::new(f / base)`.
// - `FrequencyRatio + FrequencyRatio`, `From<f64>` — a ratio is not an amount, and a bare
//   number cannot be refused there; `new` is the checked constructor.
// - `FrequencyRatio` as a `Unit` — it is a configuration value, not a parameter cell.
// - `ModulationIndex - ModulationIndex` — the difference can be negative, which no index
//   is.
// - `ModulationIndex + ModulationIndex` — not yet used; the replacement is
//   `ModulationIndex::new(a.get() + b.get())`.
// - `ModulationIndex * f64`, `/ f64` — a negative or NaN factor leaves the range;
//   `scaled` is the replacement and refuses it.
// - `ModulationIndex::from(f64)` — a bare number cannot be refused there; `new` is the
//   checked constructor. `Unit::from_raw` is `clamped`, the one saturating constructor,
//   since a parameter cell holds any float.
impl FrequencyRatio {
    /// The base frequency itself, `1`.
    pub const UNISON: Self = Self(1.0);

    /// Twice the base frequency, `2`.
    pub const OCTAVE: Self = Self(2.0);
}

impl PartialOrd for FrequencyRatio {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.0.partial_cmp(&other.0)
    }
}

/// The frequency of a partial at the ratio times `rhs`, `fc = ratio * f`.
impl core::ops::Mul<Hz> for FrequencyRatio {
    type Output = Hz;
    #[inline]
    fn mul(self, rhs: Hz) -> Hz {
        rhs * self
    }
}

/// The frequency of a partial at `rhs` times the base, `fc = ratio * f`.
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
