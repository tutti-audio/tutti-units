//! `Q`, `Resonance`, `Drive`, `Feedback`, `AllPassCoefficient`, `PerTripDecay`, `CompressionRatio`,
//! `HoldFactor`, `ModulationIndex` and `BitDepth`.

#[cfg(doc)]
use crate::Amplitude;
use crate::{Radians, Unit};

/// The quality factor of a filter: how sharply it resonates at its cutoff.
///
/// [`Q::BUTTERWORTH`] (1/sqrt(2), about 0.707) gives the flattest passband for a second-order
/// filter. Larger values give a narrower, more pronounced peak. A `Q` is always finite and
/// above zero: [`new`](Q::new) returns `None` for zero, a negative value, NaN and the
/// infinities, and so does `TryFrom<f64>`. [`clamped`](Q::clamped) limits a value to the range
/// instead, and so does [`Unit::from_raw`].
///
/// # Arithmetic
///
/// `Q` can be compared. It has no `+` or `*`, because the result could leave the range (a
/// negative factor would make a negative `Q`): build the new value with [`Q::new`] or
/// [`Q::clamped`].
///
/// # Examples
///
/// ```
/// use tutti_units::Q;
///
/// assert!(Q::new(4.0).unwrap() > Q::BUTTERWORTH);
/// assert_eq!(Q::new(-1.0), None);
/// assert_eq!(Q::clamped(-1.0).get(), f64::MIN_POSITIVE);
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(range(what = "finite and above zero", valid = |raw| raw > 0.0 && raw <= f64::MAX), Atomic)]
pub struct Q(f64);
// NOT `Additive`: two Q values do not sum into a third.
// NOT `Scalable`: a negative factor makes a wrong `Q`.

impl PartialOrd for Q {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.0.partial_cmp(&other.0)
    }
}

impl core::fmt::Display for Q {
    #[inline]
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Display::fmt(&self.0, f)
    }
}

impl Unit for Q {
    /// Returns [`Q::clamped`] of `v`.
    #[inline]
    fn from_raw(v: f64) -> Self {
        Q::clamped(v)
    }

    #[inline]
    fn from_raw_checked(v: f64) -> Option<Self> {
        Q::new(v)
    }
}

impl Q {
    /// The quality factor `1/sqrt(2)`, which gives a Butterworth response (the flattest passband).
    pub const BUTTERWORTH: Q = Q(core::f64::consts::FRAC_1_SQRT_2);

    /// Returns `v` limited to the range: at least `f64::MIN_POSITIVE` and at most `f64::MAX`,
    /// with NaN giving [`BUTTERWORTH`](Self::BUTTERWORTH).
    #[inline]
    #[must_use]
    pub fn clamped(v: f64) -> Q {
        if v.is_nan() {
            Q::BUTTERWORTH
        } else {
            Q(v.clamp(f64::MIN_POSITIVE, f64::MAX))
        }
    }

    /// Returns the smaller of `self` and `other`.
    #[inline]
    #[must_use]
    pub fn min(self, other: Self) -> Self {
        Self(f64::min(self.0, other.0))
    }

    /// Returns the larger of `self` and `other`.
    #[inline]
    #[must_use]
    pub fn max(self, other: Self) -> Self {
        Self(f64::max(self.0, other.0))
    }

    /// Returns `self` limited to `min..=max`.
    ///
    /// # Panics
    ///
    /// Panics if `min > max`, like `f64::clamp`.
    #[inline]
    #[must_use]
    pub fn clamp(self, min: Self, max: Self) -> Self {
        Self(f64::clamp(self.0, min.0, max.0))
    }
}

/// The resonance of a ladder filter, from 0.0 to 1.0.
///
/// At 1.0 the filter oscillates by itself ([`SELF_OSCILLATION`](Resonance::SELF_OSCILLATION)).
/// This is not the same scale as [`Q`]: `Q::new(1.0)` is a mild peak.
/// [`new`](Resonance::new) returns `None` outside the range and for NaN;
/// [`clamped`](Resonance::clamped) returns the nearest value in the range instead, and 0.0 for
/// NaN.
///
/// # Arithmetic
///
/// `Resonance` has no `+` or `*`, because the result could not be checked against the range.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(range(min = 0.0, max = 1.0, neutral = 0.0), Atomic)]
pub struct Resonance(f64);

impl Resonance {
    /// The resonance at which the filter oscillates by itself, 1.0.
    pub const SELF_OSCILLATION: Resonance = Resonance::MAX;
}

/// How hard a waveshaper pushes a signal, where 1.0 is [`UNITY`](Drive::UNITY).
///
/// `Drive` is not an [`Amplitude`], although both are never negative: it is not a gain, but sets
/// the shape of the curve that the signal is passed through.
///
/// # Arithmetic
///
/// `Drive` can be compared. It has no `+` or `*`: twice the drive is not twice anything, because
/// the response of the curve is not linear.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(Ordered, Bounded, Atomic)]
pub struct Drive(f64);
// NOT `Scalable`: "twice the drive" is not twice anything — the curve's
// response is nonlinear by construction.
// NOT `Additive`: two drives do not sum.

impl Drive {
    /// The drive 1.0, the drive at which the waveshaper adds no overdrive.
    pub const UNITY: Drive = Drive(1.0);
}

/// The fraction of its output that a delay or reverb feeds back into its input, from 0.0 to
/// [`MAX_STABLE`](Feedback::MAX_STABLE) (0.99).
///
/// A loop at 1.0 would never fade away, so the range stops below it.
/// [`new`](Feedback::new) returns `None` outside the range and for NaN;
/// [`clamped`](Feedback::clamped) returns the nearest value in the range instead, and 0.0 for
/// NaN.
///
/// # Arithmetic
///
/// `Feedback` has no `+` or `*`, because the result could leave the range. Use
/// [`stable_pair`](Feedback::stable_pair) to scale two feedback paths that feed the same loop.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(range(min = 0.0, max = 0.99, neutral = 0.0), Atomic)]
pub struct Feedback(f64);

impl Feedback {
    /// The largest feedback, 0.99.
    pub const MAX_STABLE: Feedback = Feedback::MAX;

    /// Returns the pair `(direct, cross)`, scaled down together if needed, keeping their
    /// ratio, so that their sum is at most [`MAX_STABLE`](Self::MAX_STABLE) (to within `f64`
    /// rounding).
    ///
    /// Use it when two feedback paths feed the same loop, as in a stereo delay with
    /// cross-feedback: each at the maximum would give a combined 1.98, and the loop would
    /// grow without end. A pair already within the limit is returned unchanged.
    ///
    /// ```
    /// use tutti_units::Feedback;
    ///
    /// let (direct, cross) = Feedback::stable_pair(Feedback::MAX_STABLE, Feedback::MAX_STABLE);
    /// assert!((direct.get() + cross.get() - 0.99).abs() < 1e-12);
    /// assert_eq!(direct, cross);
    /// ```
    #[inline]
    #[must_use]
    pub fn stable_pair(direct: Feedback, cross: Feedback) -> (Feedback, Feedback) {
        let total = direct.0 + cross.0;
        if total <= Self::MAX_STABLE.0 {
            return (direct, cross);
        }
        let scale = Self::MAX_STABLE.0 / total;
        (Feedback(direct.0 * scale), Feedback(cross.0 * scale))
    }
}

/// The coefficient `g` of an all-pass filter `(z^-D - g) / (1 - g z^-D)`.
///
/// The filter is stable when `|g|` is less than 1, so the range is `-(1 - 2^-53)` to
/// `1 - 2^-53`, the `f64` values closest to the open interval `-1..1`. Unlike
/// [`Bipolar`](crate::Bipolar), it excludes -1.0 and 1.0, and unlike [`Feedback`] it can be
/// negative. [`new`](AllPassCoefficient::new) returns `None` outside the range and for NaN;
/// [`clamped`](AllPassCoefficient::clamped) returns the nearest value in the range instead, and
/// 0.0 for NaN.
///
/// # Arithmetic
///
/// `AllPassCoefficient` has no `+` or `*`, because the result could leave the range:
///
/// ```compile_fail,E0369
/// use tutti_units::AllPassCoefficient;
/// let _ = AllPassCoefficient::NEUTRAL + AllPassCoefficient::NEUTRAL;
/// ```
///
/// ```compile_fail,E0369
/// use tutti_units::AllPassCoefficient;
/// let _ = AllPassCoefficient::NEUTRAL * 2.0;
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(
    range(
        min = -0.999_999_999_999_999_9,
        max = 0.999_999_999_999_999_9,
        neutral = 0.0
    ),
    Atomic
)]
pub struct AllPassCoefficient(f64);

/// The fraction of its amplitude that a signal keeps each time it goes around a feedback loop,
/// from 0.0 to just below 1.0 (`1 - 2^-53`).
///
/// A loop that keeps all of its amplitude never fades, so the range stops at the largest `f64`
/// below one. [`new`](PerTripDecay::new) returns `None` outside the range and for NaN;
/// [`clamped`](PerTripDecay::clamped) returns the nearest value in the range instead, and 0.0
/// for NaN. `PerTripDecay` is not a [`Feedback`], whose ceiling of 0.99 is a margin for a delay
/// line.
///
/// # Arithmetic
///
/// `PerTripDecay` has no `+` or `*`, because the result could leave the range:
///
/// ```compile_fail,E0369
/// use tutti_units::PerTripDecay;
/// let _ = PerTripDecay::NEUTRAL + PerTripDecay::NEUTRAL;
/// ```
///
/// ```compile_fail,E0369
/// use tutti_units::PerTripDecay;
/// let _ = PerTripDecay::NEUTRAL * 2.0;
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(range(min = 0.0, max = 0.999_999_999_999_999_9, neutral = 0.0), Atomic)]
pub struct PerTripDecay(f64);

impl PerTripDecay {
    /// A loop that keeps none of its amplitude: 0.0.
    pub const SILENT: PerTripDecay = PerTripDecay::MIN;

    /// The slowest decay: the largest fraction below one.
    pub const LONGEST: PerTripDecay = PerTripDecay::MAX;
}

/// The ratio of a compressor: for every `ratio` dB the input is above the threshold, the output
/// rises by 1 dB.
///
/// 1.0 means no compression, and an infinite ratio is a limiter. A ratio below 1.0 would be an
/// expander, so it is not allowed: [`clamped`](CompressionRatio::clamped) raises it to 1.0.
///
/// # Arithmetic
///
/// `CompressionRatio` can be compared. It has no `+` or `*`: 4:1 plus 4:1 is not 8:1, and
/// doubling a ratio does not double the gain reduction.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(Ordered, Bounded, Atomic)]
pub struct CompressionRatio(f64);
// NOT `Additive`: 4:1 plus 4:1 is not 8:1.
// NOT `Scalable`: doubling a ratio is not doubling anything audible —
// the mapping from ratio to gain reduction is logarithmic.

impl CompressionRatio {
    /// The ratio 1.0, which is no compression.
    pub const UNITY: CompressionRatio = CompressionRatio(1.0);

    /// Returns `v`, raised to 1.0 if it is below. A NaN is returned unchanged.
    #[inline]
    #[must_use]
    pub fn clamped(v: f64) -> CompressionRatio {
        CompressionRatio(if v < 1.0 { 1.0 } else { v })
    }
}

/// The number of frames a sample-and-hold effect keeps each sample, from 1.0 to `u32::MAX`.
///
/// 1.0 holds nothing, and 4.0 repeats each sample for four frames. It is a real number so that it
/// can be automated smoothly; the effect rounds it to the nearest whole number (ties to even), so
/// 2.4 holds for 2 frames and 2.6 for 3. [`new`](HoldFactor::new) returns `None` outside the
/// range and for NaN; [`clamped`](HoldFactor::clamped) returns the nearest value in the range
/// instead, and 1.0 for NaN. It is not a [`CompressionRatio`], and not a
/// [`Samples`](crate::Samples), which is a whole number.
///
/// # Arithmetic
///
/// `HoldFactor` has no `+` or `*`: a scaled factor could fall below 1 or between whole frames.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(range(min = 1.0, max = 4294967295.0, neutral = 1.0), Atomic)]
pub struct HoldFactor(f64);
// NOT `Additive`: two holds do not sum into a third.
// NOT `Scalable`: a scaled factor falls below 1 or between whole frames, and
// "twice the hold" is a statement about frames, made on the rounded count.

/// The modulation index of frequency modulation: the largest phase deviation, in radians, that a
/// modulator adds to its carrier.
///
/// It cannot be negative, because a negative index only inverts the phase.
/// [`new`](ModulationIndex::new) returns `None` for NaN, an infinity and a negative value, and so
/// does `TryFrom<f64>`; [`clamped`](ModulationIndex::clamped) returns the nearest value in the
/// range instead.
///
/// # Examples
///
/// ```
/// use tutti_units::{ModulationIndex, Radians};
///
/// assert_eq!(ModulationIndex::new(2.5).unwrap().to_radians(), Radians::new(2.5));
/// assert_eq!(ModulationIndex::new(-1.0), None);
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(range(min = 0.0, max = f64::MAX, neutral = 0.0), Atomic)]
pub struct ModulationIndex(f64);

impl ModulationIndex {
    /// Returns the index multiplied by `factor`, or `None` if the result is not a valid index
    /// (`factor` is negative or NaN, or the product overflows).
    #[inline]
    #[must_use]
    pub const fn scaled(self, factor: f64) -> Option<Self> {
        Self::new(self.0 * factor)
    }

    /// Returns the index as an angle in radians.
    #[inline]
    #[must_use]
    pub fn to_radians(self) -> Radians {
        Radians::new(self.0)
    }
}

/// The resolution of a quantizer in bits, from 1.0 to 32.0.
///
/// A depth of `b` bits has steps of `1 / 2^(b-1)` for a signal that peaks at 1.0. A depth need
/// not be a whole number: 3.5 bits gives steps between those of 3 and 4 bits.
/// [`new`](BitDepth::new) returns `None` outside the range and for NaN;
/// [`clamped`](BitDepth::clamped) returns the nearest value in the range instead, and 8.0 for
/// NaN. It is not an [`Amplitude`] or a [`Drive`]: it is a resolution, not a factor on a signal.
///
/// # Arithmetic
///
/// `BitDepth` has no `+` or `*`: the bits of a quantizer are chosen, not accumulated, and twice
/// the bits is not twice anything audible.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(range(min = 1.0, max = 32.0, neutral = 8.0), Atomic)]
pub struct BitDepth(f64);
// NOT `Additive`: two word lengths do not sum into a third; the bits a quantizer
// keeps are chosen, not accumulated.
// NOT `Scalable`: twice the bits is not twice anything audible (each bit is
// about 6 dB of signal-to-noise ratio, so the scale is logarithmic).

/// What a domain deliberately lacks is as load-bearing as what it has. Each omitted
/// operator below is a `compile_fail` example, so adding the operator fails a test.
///
/// - `Feedback * f64`: scaling walks a coefficient across the stability bound unchecked. `Feedback::new` / `from_raw` / `stable_pair` are the ways in.
///
/// ```compile_fail,E0369
/// use tutti_units::Feedback;
/// let _ = Feedback::new(0.5).unwrap() * 1.5;
/// ```
///
/// - `Drive * f64`: a shaper's response is nonlinear, so twice the drive is not twice anything.
///
/// ```compile_fail,E0369
/// use tutti_units::Drive;
/// let _ = Drive::new(1.0) * 2.0;
/// ```
///
/// - `BitDepth + BitDepth`, `BitDepth * f64`: a word length is chosen, not accumulated, and twice the bits is not twice anything audible (about 6 dB of signal-to-noise ratio per bit). A depth from a number is `BitDepth::new` (refusing) or `BitDepth::clamped` (saturating).
///
/// ```compile_fail,E0369
/// use tutti_units::BitDepth;
/// let _ = BitDepth::new(8.0).unwrap() + BitDepth::new(8.0).unwrap();
/// ```
///
/// ```compile_fail,E0369
/// use tutti_units::BitDepth;
/// let _ = BitDepth::new(8.0).unwrap() * 2.0;
/// ```
///
/// - `From<raw> for Unit`, `From<Unit> for raw`, so `.into()` between a unit and its bare number: a bare float must not become a unit unnamed at the call site, and a unit must not leave as a float by an `.into()` that hides which quantity it was. Build with `new`, read with `get` (generic code: the `Unit` trait's `from_raw` / `Quantity::get`).
///
/// ```compile_fail,E0277
/// use tutti_units::Drive;
/// let _: Drive = 1.0_f64.into();
/// ```
///
/// ```compile_fail,E0277
/// use tutti_units::Drive;
/// let _: f64 = Drive::new(1.0).into();
/// ```
/// - `HoldFactor + HoldFactor`, `HoldFactor * f64`: a hold is a count of frames read after rounding; a sum or a scaled factor can fall below 1. Build the new factor from the raw number with `HoldFactor::new` (refusing) or `HoldFactor::clamped`.
///
/// ```compile_fail,E0369
/// use tutti_units::HoldFactor;
/// let _ = HoldFactor::new(2.0).unwrap() + HoldFactor::new(2.0).unwrap();
/// ```
///
/// ```compile_fail,E0369
/// use tutti_units::HoldFactor;
/// let _ = HoldFactor::new(2.0).unwrap() * 0.25;
/// ```
#[cfg(doctest)]
struct OmittedEffectsOperators;

/// `Default` is listed only where zero is the type's obvious resting value (`Db` 0 dB,
/// `Seconds::ZERO`, the angles' and offsets' 0). A unit whose zero is outside its range or a
/// trap has none, and each omission is a `compile_fail` example.
///
/// - `Q`, `CompressionRatio`: zero is outside the documented range.
///
/// ```compile_fail,E0277
/// use tutti_units::Q;
/// let _ = Q::default();
/// ```
///
/// ```compile_fail,E0277
/// use tutti_units::CompressionRatio;
/// let _ = CompressionRatio::default();
/// ```
#[cfg(doctest)]
struct OmittedEffectsDefaults;

#[cfg(test)]
mod tests;
