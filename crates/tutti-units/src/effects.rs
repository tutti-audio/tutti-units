//! Effect parameters: filter quality and resonance, drive, feedback, compression ratio, hold, modulation index and bit depth.

#[cfg(doc)]
use crate::Amplitude;
use crate::{Radians, Unit};

/// Filter quality factor — how sharply a filter resonates at its cutoff.
///
/// `0.707` (1/sqrt2) is the maximally-flat Butterworth response; higher is
/// a narrower, more peaked resonance. Must stay above zero: `Q` divides
/// into the filter's damping term.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(Ordered, Bounded, Scalable, Atomic)]
pub struct Q(f64);
// NOT `Additive`: two Q values do not sum into a third.

impl Q {
    /// Butterworth — the maximally flat response, `1/sqrt(2)`.
    pub const BUTTERWORTH: Q = Q(core::f64::consts::FRAC_1_SQRT_2);

    /// Constrain above zero, since `Q` divides into the damping term. A NaN stays NaN, where
    /// a range-checked type's `clamped` maps it to the neutral.
    #[inline]
    #[must_use]
    pub fn clamped(v: f64) -> Q {
        Q(if v < f64::MIN_POSITIVE {
            f64::MIN_POSITIVE
        } else {
            v
        })
    }
}

/// Ladder-filter resonance, `0..=1`: the normalized feedback around the filter's four poles.
///
/// Distinct from [`Q`] even though both mean "how resonant": at `1.0` a ladder
/// self-oscillates, whereas `Q::new(1.0)` is a mild bell. They are different
/// parameterizations of different topologies, and swapping them is silent.
///
/// [`new`](Self::new) refuses a value outside `0..=1` and a non-finite one;
/// [`clamped`](Self::clamped) (`Unit::from_raw`) saturates, a NaN reading `0`. The
/// self-oscillation threshold `1.0` is a valid value.
///
/// Not `Scalable` or `Additive`, as with [`Feedback`]: scaling walks the value toward
/// self-oscillation with no check.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(range(error = TryFromResonanceError, min = 0.0, max = 1.0, neutral = 0.0), Atomic)]
pub struct Resonance(f64);

impl Resonance {
    /// The self-oscillation threshold.
    pub const SELF_OSCILLATION: Resonance = Resonance::MAX;
}

/// Waveshaper drive — how hard a signal is pushed into a nonlinearity.
///
/// Distinct from [`Amplitude`] despite sharing its `[0, inf)` range,
/// because it is **not a multiplier on the signal**: it selects or
/// parameterizes a shaping curve. Typing it as a gain would license
/// `sample * drive`, which is meaningless for a curve selector.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(Ordered, Bounded, Atomic)]
pub struct Drive(f64);
// NOT `Scalable`: "twice the drive" is not twice anything — the curve's
// response is nonlinear by construction.
// NOT `Additive`: two drives do not sum.

impl Drive {
    /// No overdrive — the shaper passes the signal through.
    pub const UNITY: Drive = Drive(1.0);
}

/// A feedback (recirculation) coefficient, `0..=`[`MAX_STABLE`](Self::MAX_STABLE).
///
/// A loop at unity feedback never decays, so the range stops short of `1.0`: an unstable
/// coefficient is unwritable. [`new`](Self::new) refuses a value outside the range and a
/// non-finite one; [`clamped`](Self::clamped) (`Unit::from_raw`) saturates, a NaN reading `0`.
///
/// Not `Scalable` or `Additive`: scaling a coefficient walks it across the stability bound,
/// and two feedback paths that sum past `1.0` are the runaway this type prevents (see
/// [`stable_pair`](Self::stable_pair)).
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(range(error = TryFromFeedbackError, min = 0.0, max = 0.99, neutral = 0.0), Atomic)]
pub struct Feedback(f64);

impl Feedback {
    /// The largest coefficient that still decays.
    pub const MAX_STABLE: Feedback = Feedback::MAX;

    /// Scale a *pair* of coefficients that feed the same loop.
    ///
    /// Cross-coupled delays add their direct and cross terms into one
    /// recirculation (`in_l + fb_l·fb + fb_r·cross`), so each at
    /// [`MAX_STABLE`](Self::MAX_STABLE) still permits a combined 1.98 and a
    /// runaway. This scales the pair down together when their sum would
    /// exceed the bound, preserving their ratio, so the pair sums to
    /// [`MAX_STABLE`](Self::MAX_STABLE) at most, to within `f64` rounding.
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

/// A recirculating all-pass coefficient `g`, open at both ends: `|g| <= 1 - 2^-53`.
///
/// The all-pass `(z^-D - g) / (1 - g z^-D)` has unit magnitude response and is stable exactly
/// when `|g| < 1`; at `|g| = 1` its pole sits on the unit circle. The range stops at the
/// largest `f64` below one, so an unstable coefficient is unwritable. It is signed: a negative
/// `g` is as stable as a positive one. Distinct from [`Bipolar`](crate::Bipolar), which admits
/// `+-1`, and from [`Feedback`], which is unsigned and stops at `0.99`.
///
/// [`new`](Self::new) refuses a value outside the range and a non-finite one;
/// [`clamped`](Self::clamped) (`Unit::from_raw`) saturates, a NaN reading `0`.
///
/// Not `Additive` or `Scalable`: a sum or a scale of two coefficients leaves the open range.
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
        error = TryFromAllPassCoefficientError,
        min = -0.999_999_999_999_999_9,
        max = 0.999_999_999_999_999_9,
        neutral = 0.0
    ),
    Atomic
)]
pub struct AllPassCoefficient(f64);

/// The fraction of amplitude a recirculating path keeps per trip around its loop,
/// `0..=1 - 2^-53`.
///
/// A loop that keeps all of its amplitude never decays, so the range stops at the largest
/// `f64` below one while still reaching it: an infinite decay time reads the top, a
/// non-positive one the bottom. Distinct from [`Feedback`], whose `0.99` ceiling is a design
/// margin for a delay line, not the bound of a decay.
///
/// [`new`](Self::new) refuses a value outside the range and a non-finite one;
/// [`clamped`](Self::clamped) (`Unit::from_raw`) saturates, a NaN reading `0`.
///
/// Not `Additive` or `Scalable`: a sum or a scale leaves the range.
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
#[unit(
    range(
        error = TryFromPerTripDecayError,
        min = 0.0,
        max = 0.999_999_999_999_999_9,
        neutral = 0.0
    ),
    Atomic
)]
pub struct PerTripDecay(f64);

impl PerTripDecay {
    /// The whole amplitude is gone after one trip.
    pub const SILENT: PerTripDecay = PerTripDecay::MIN;

    /// The slowest decay: the largest amplitude fraction below one.
    pub const LONGEST: PerTripDecay = PerTripDecay::MAX;
}

/// Compressor ratio: input dB over threshold per 1 dB of output.
///
/// `1.0` is no compression. Below 1.0 would be an *expander*, which this
/// type deliberately does not represent — a compressor clamps
/// up to 1.0 rather than silently inverting its own behaviour. The ratio reaches
/// `+inf` (a limiter over the threshold; a gate under it, as a downward expander's
/// ratio: dB of output per dB of input past the threshold, on either side of it).
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(Ordered, Bounded, Atomic)]
pub struct CompressionRatio(f64);
// NOT `Additive`: 4:1 plus 4:1 is not 8:1.
// NOT `Scalable`: doubling a ratio is not doubling anything audible —
// the mapping from ratio to gain reduction is logarithmic.

impl CompressionRatio {
    /// No compression.
    pub const UNITY: CompressionRatio = CompressionRatio(1.0);

    /// Constrain to a real compression ratio, at least 1. A NaN stays NaN, where a range-checked
    /// type's `clamped` maps it to the neutral.
    #[inline]
    #[must_use]
    pub fn clamped(v: f64) -> CompressionRatio {
        CompressionRatio(if v < 1.0 { 1.0 } else { v })
    }
}

/// A sample-and-hold factor: the frames each held sample lasts, `1..=`[`MAX`](Self::MAX).
///
/// A `1` holds nothing (every frame is its own sample) and `4` holds each
/// sample for four frames. It is a real number so that it can be automated
/// like any control; where it counts frames it is read **rounded to the
/// nearest whole number, ties to even** by the hold stage, so `2.4`
/// holds for 2 frames and `2.6` for 3. The ceiling is `u32::MAX` (the
/// `max` literal below), the longest count of frames the hold stage converts
/// without loss on every target: `new` refuses `+inf` and a larger factor, and
/// `Unit::from_raw` saturates them at it. A NaN is the neutral `1`, no hold.
///
/// Not a [`CompressionRatio`] despite the matching range (a unitless
/// input:output ratio of level changes), and not a `Samples` count: a count
/// is whole and this moves continuously.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(range(error = TryFromHoldFactorError, min = 1.0, max = 4294967295.0, neutral = 1.0), Atomic)]
pub struct HoldFactor(f64);
// NOT `Additive`: two holds do not sum into a third.
// NOT `Scalable`: a scaled factor falls below 1 or between whole frames, and
// "twice the hold" is a statement about frames, made on the rounded count.

/// The modulation index `beta` of frequency modulation: the peak phase deviation in
/// radians, within `0..=f64::MAX`. It scales a carrier's modulator and an
/// operator's self-feedback.
///
/// [`new`](Self::new) refuses NaN, the infinities and anything negative, and so do
/// `TryFrom<f64>` and serde;
/// [`clamped`](Self::clamped) saturates. A negative index is only a phase flip, so it is
/// unwritable.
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
#[unit(range(error = TryFromModulationIndexError, min = 0.0, max = f64::MAX, neutral = 0.0), Atomic)]
pub struct ModulationIndex(f64);

impl ModulationIndex {
    /// The index scaled by `factor`, or `None` when the product is not an index: a
    /// negative or NaN factor, or an overflow.
    #[inline]
    #[must_use]
    pub const fn scaled(self, factor: f64) -> Option<Self> {
        Self::new(self.0 * factor)
    }

    /// The peak phase deviation as an angle, for the phase sum `sin(wt + beta * m)`.
    #[inline]
    #[must_use]
    pub fn to_radians(self) -> Radians {
        Radians::new(self.0)
    }
}

/// A word length in bits, `1..=32`: the resolution a quantizer keeps. A depth of
/// `b` bits has the step `1 / 2^(b-1)` over a signal of peak 1 (`2^b + 1` levels
/// across `-1..=1`).
///
/// Fractional depths are values: the step is `2^-(b-1)` for any real `b`, so
/// `3.5` bits is a step between those of 3 and 4 bits, and a depth moves
/// smoothly. A value outside the range, or not finite, is not a depth: [`new`](Self::new)
/// refuses it, and [`clamped`](Self::clamped) (`Unit::from_raw`) saturates it, a NaN reading
/// the neutral 8 bits.
///
/// Not an [`Amplitude`] or a [`Drive`]: it is a resolution, a count of bits and
/// not a factor on a signal.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(range(error = TryFromBitDepthError, min = 1.0, max = 32.0, neutral = 8.0), Atomic)]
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
