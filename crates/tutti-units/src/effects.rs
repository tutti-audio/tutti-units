//! `Q`, `Resonance`, `Drive`, `Feedback`, `AllPassCoefficient`, `PerTripDecay`, `CompressionRatio`,
//! `HoldFactor`, `ModulationIndex` and `BitDepth`.

#[cfg(doc)]
use crate::Amplitude;
use crate::{Radians, Unit};

/// How sharply a filter resonates at its cutoff, known as its *quality factor*.
///
/// A larger `Q` gives a narrower, taller peak. [`Q::BUTTERWORTH`] (about 0.707) gives the flattest
/// response for an ordinary (second-order) filter. Create one with [`Q::new`], which returns
/// `None` unless the value is finite and above zero.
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
///
/// # Other ways to create one
///
/// [`clamped`](Q::clamped) moves a value into the range, NaN becoming the smallest `Q`
/// (`Q::MIN`), and so does [`Unit::from_raw`]. `TryFrom<f64>` refuses what `new` refuses.
///
/// # Arithmetic
///
/// `Q` can be compared. It has no `+` or `*`, because a result such as a negative product would
/// leave the range: build the new value with `Q::new` or `Q::clamped`.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(min = f64::MIN_POSITIVE, max = f64::MAX), Atomic)]
pub struct Q(f64);
// NOT `Additive`: two Q values do not sum into a third.
// NOT `Scalable`: a negative factor makes a wrong `Q`.

impl Q {
    /// The quality factor `1/sqrt(2)`, which gives a Butterworth response (the flattest passband).
    pub const BUTTERWORTH: Q = Q(core::f64::consts::FRAC_1_SQRT_2);
}

/// The resonance of a ladder filter, from 0.0 to 1.0.
///
/// A *ladder filter* is the low-pass circuit of classic synthesizers. At 1.0 it oscillates by
/// itself ([`SELF_OSCILLATION`](Resonance::SELF_OSCILLATION)). This is not the scale of [`Q`],
/// where 1.0 is a mild peak.
///
/// Create one with [`Resonance::new`], which returns `None` outside the range and for NaN.
/// [`clamped`](Resonance::clamped) gives the nearest value in the range, and 0.0 for NaN.
///
/// # Examples
///
/// ```
/// use tutti_units::Resonance;
///
/// assert_eq!(Resonance::new(1.0), Some(Resonance::SELF_OSCILLATION));
/// assert_eq!(Resonance::new(1.5), None);
/// ```
///
/// # Arithmetic
///
/// `Resonance` has no `+` or `*`, because the result could not be checked against the range.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(min = 0.0, max = 1.0, neutral = 0.0), Atomic)]
pub struct Resonance(f64);

impl Resonance {
    /// The resonance at which the filter oscillates by itself, 1.0.
    pub const SELF_OSCILLATION: Resonance = Resonance::MAX;
}

/// How hard a signal is pushed into a distortion curve, where 1.0 adds no overdrive.
///
/// A *waveshaper* bends a signal through a curve to distort it. Create one with [`Drive::new`],
/// which keeps any number, or use [`Drive::UNITY`].
///
/// `Drive` is not an [`Amplitude`]: it is not a volume, but sets how the curve shapes the signal.
///
/// # Examples
///
/// ```
/// use tutti_units::Drive;
///
/// assert!(Drive::new(4.0) > Drive::UNITY);
/// ```
///
/// # Arithmetic
///
/// `Drive` can be compared. It has no `+` or `*`: twice the drive is not twice anything, because
/// the curve is not a straight line.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(Ordered, Bounded, Atomic)]
pub struct Drive(f64);
// NOT `Scalable`: "twice the drive" is not twice anything — the curve's
// response is nonlinear by construction.
// NOT `Additive`: two drives do not sum.

impl Drive {
    /// The drive 1.0, the drive at which the waveshaper adds no overdrive.
    pub const UNITY: Drive = Drive(1.0);
}

/// How much of its output a delay or reverb sends back into its input, from 0.0 to 0.99.
///
/// More feedback means more echoes. At 1.0 they would never fade, so the range stops at
/// [`MAX_STABLE`](Feedback::MAX_STABLE), which is 0.99.
///
/// Create one with [`Feedback::new`], which returns `None` outside the range and for NaN.
/// [`clamped`](Feedback::clamped) gives the nearest value in the range, and 0.0 for NaN.
///
/// # Examples
///
/// ```
/// use tutti_units::Feedback;
///
/// assert_eq!(Feedback::new(1.0), None);
/// assert_eq!(Feedback::clamped(1.0), Feedback::MAX_STABLE);
/// ```
///
/// # Arithmetic
///
/// `Feedback` has no `+` or `*`, because the result could leave the range.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(min = 0.0, max = 0.99, neutral = 0.0), Atomic)]
pub struct Feedback(f64);

impl Feedback {
    /// The largest feedback, 0.99.
    pub const MAX_STABLE: Feedback = Feedback::MAX;
}

/// The setting `g` of an all-pass filter, between -1.0 and 1.0, ends excluded.
///
/// An *all-pass filter* changes the timing of frequencies but not their level. Create one with
/// [`AllPassCoefficient::new`], which returns `None` outside the range and for NaN.
/// [`clamped`](AllPassCoefficient::clamped) gives the nearest value in the range, and 0.0 for NaN.
///
/// # Examples
///
/// ```
/// use tutti_units::AllPassCoefficient;
///
/// assert!(AllPassCoefficient::new(-0.7).is_some());
/// assert_eq!(AllPassCoefficient::new(1.0), None);
/// ```
///
/// # Range
///
/// The filter is `(z^-D - g) / (1 - g z^-D)`, stable when `|g|` is below 1. The range is
/// `-(1 - 2^-53)` to `1 - 2^-53`, the `f64` values closest to the ends.
///
/// Unlike [`Bipolar`](crate::Bipolar) it excludes -1.0 and 1.0, and unlike [`Feedback`] it can be
/// negative.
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
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(
    range(
        min = -0.999_999_999_999_999_9,
        max = 0.999_999_999_999_999_9,
        neutral = 0.0
    ),
    Atomic
)]
pub struct AllPassCoefficient(f64);

/// How much of its level a signal keeps each time around a feedback loop, from 0.0 to below 1.0.
///
/// A loop that kept all of it would never fade, so the range stops at the largest `f64` below one.
/// Create one with [`PerTripDecay::new`], which returns `None` outside the range and for NaN.
/// [`clamped`](PerTripDecay::clamped) gives the nearest value in the range, and 0.0 for NaN.
///
/// It is not a [`Feedback`], whose ceiling of 0.99 is a safety margin for a delay line.
///
/// # Examples
///
/// ```
/// use tutti_units::PerTripDecay;
///
/// assert!(PerTripDecay::new(0.999).is_some());
/// assert_eq!(PerTripDecay::new(1.0), None);
/// ```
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
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(min = 0.0, max = 0.999_999_999_999_999_9, neutral = 0.0), Atomic)]
pub struct PerTripDecay(f64);

impl PerTripDecay {
    /// A loop that keeps none of its amplitude: 0.0.
    pub const SILENT: PerTripDecay = PerTripDecay::MIN;

    /// The slowest decay: the largest fraction below one.
    pub const LONGEST: PerTripDecay = PerTripDecay::MAX;
}

/// How strongly a compressor turns loud sound down: 4.0 means a ratio of 4 to 1.
///
/// A *compressor* reduces what rises above a threshold. At a ratio of `r`, every `r` dB of input
/// above it gives 1 dB of output. 1.0 means no compression.
///
/// Create one with [`CompressionRatio::new`], which returns `None` below 1.0 (that would be an
/// expander), for NaN and for infinity. [`clamped`](CompressionRatio::clamped) gives the nearest
/// finite value in the range, and 1.0 for NaN.
///
/// # Examples
///
/// ```
/// use tutti_units::CompressionRatio;
///
/// assert!(CompressionRatio::new(4.0).unwrap() > CompressionRatio::UNITY);
/// assert_eq!(CompressionRatio::new(0.5), None);
/// ```
///
/// # Limiters
///
/// A limiter has no upper ratio. Represent it as an `Option<CompressionRatio>`, with `None` for
/// no limit on the ratio.
///
/// # Arithmetic
///
/// `CompressionRatio` can be compared. It has no `+` or `*`: 4:1 plus 4:1 is not 8:1.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(min = 1.0, max = f64::MAX, neutral = 1.0), Atomic)]
pub struct CompressionRatio(f64);
// NOT `Additive`: 4:1 plus 4:1 is not 8:1.
// NOT `Scalable`: doubling a ratio is not doubling anything audible —
// the mapping from ratio to gain reduction is logarithmic.

impl CompressionRatio {
    /// The ratio 1.0, which is no compression.
    pub const UNITY: CompressionRatio = CompressionRatio::MIN;
}

/// For how many frames a *sample-and-hold* effect repeats each sample, from 1.0 to `u32::MAX`.
///
/// 1.0 changes nothing and 4.0 repeats each sample for four frames, which sounds crushed. Create
/// one with [`HoldFactor::new`], which returns `None` outside the range and for NaN.
/// [`clamped`](HoldFactor::clamped) gives the nearest value in the range, and 1.0 for NaN.
///
/// It is a real number so that it can change smoothly. The effect rounds it to the nearest whole
/// number (ties to even), so 2.4 repeats for 2 frames and 2.6 for 3.
///
/// It is not a [`CompressionRatio`], and not a [`Samples`](crate::Samples), which is a whole
/// number.
///
/// # Examples
///
/// ```
/// use tutti_units::HoldFactor;
///
/// assert_eq!(HoldFactor::new(4.0).map(HoldFactor::get), Some(4.0));
/// assert_eq!(HoldFactor::new(0.5), None);
/// ```
///
/// # Arithmetic
///
/// `HoldFactor` has no `+` or `*`: a scaled factor could fall below 1 or between whole frames.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(min = 1.0, max = 4294967295.0, neutral = 1.0), Atomic)]
pub struct HoldFactor(f64);
// NOT `Additive`: two holds do not sum into a third.
// NOT `Scalable`: a scaled factor falls below 1 or between whole frames, and
// "twice the hold" is a statement about frames, made on the rounded count.

/// How deeply one oscillator bends the phase of another in frequency modulation (FM).
///
/// It is the largest shift, in radians, that the *modulator* adds to the *carrier*. A larger index
/// gives a brighter sound. It cannot be negative, which would only flip the phase.
///
/// Create one with [`ModulationIndex::new`], which returns `None` for a negative value, NaN and
/// infinity. [`clamped`](ModulationIndex::clamped) gives the nearest value in the range, and
/// `TryFrom<f64>` refuses what `new` refuses.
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
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(min = 0.0, max = f64::MAX, neutral = 0.0), Atomic)]
pub struct ModulationIndex(f64);

impl ModulationIndex {
    /// Returns the index multiplied by `factor`.
    ///
    /// Returns `None` if the result is not a valid index: `factor` is negative or NaN, or the
    /// product overflows.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_units::ModulationIndex;
    ///
    /// let index = ModulationIndex::new(2.0).unwrap();
    /// assert_eq!(index.scaled(1.5), ModulationIndex::new(3.0));
    /// assert_eq!(index.scaled(-1.0), None);
    /// ```
    #[inline]
    #[must_use]
    pub const fn scaled(self, factor: f64) -> Option<Self> {
        Self::new(self.0 * factor)
    }

    /// Returns the index as an angle in radians.
    ///
    /// See the [type's example](ModulationIndex#examples).
    #[inline]
    #[must_use]
    pub fn to_radians(self) -> Radians {
        Radians::new(self.0)
    }
}

/// The number of bits a signal is reduced to, from 1.0 to 32.0, as in a "bit crusher" effect.
///
/// A depth of `b` bits has steps of `1 / 2^(b-1)` for a signal that peaks at 1.0. It need not be a
/// whole number: 3.5 bits gives steps between those of 3 and 4.
///
/// Create one with [`BitDepth::new`], which returns `None` outside the range and for NaN.
/// [`clamped`](BitDepth::clamped) gives the nearest value in the range, and 8.0 (the default) for
/// NaN. It is not an [`Amplitude`] or a [`Drive`], which are factors on a signal.
///
/// # Examples
///
/// ```
/// use tutti_units::BitDepth;
///
/// assert_eq!(BitDepth::default().get(), 8.0);
/// assert_eq!(BitDepth::new(64.0), None);
/// ```
///
/// # Arithmetic
///
/// `BitDepth` has no `+` or `*`: the bits are chosen, not added up, and twice the bits is not twice
/// anything audible.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(min = 1.0, max = 32.0, neutral = 8.0), Atomic)]
pub struct BitDepth(f64);
// NOT `Additive`: two word lengths do not sum into a third; the bits a quantizer
// keeps are chosen, not accumulated.
// NOT `Scalable`: twice the bits is not twice anything audible (each bit is
// about 6 dB of signal-to-noise ratio, so the scale is logarithmic).

/// What a domain deliberately lacks is as load-bearing as what it has. Each omitted
/// operator below is a `compile_fail` example, so adding the operator fails a test.
///
/// - `Feedback * f64`: scaling walks a coefficient across the stability bound unchecked.
///   `Feedback::new` / `from_raw` are the ways in.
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
/// - `BitDepth + BitDepth`, `BitDepth * f64`: a word length is chosen, not accumulated, and twice
///   the bits is not twice anything audible (about 6 dB of signal-to-noise ratio per bit). A depth
///   from a number is `BitDepth::new` (refusing) or `BitDepth::clamped` (saturating).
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
/// - `From<raw> for Unit`, `From<Unit> for raw`, so `.into()` between a unit and its bare number: a
///   bare float must not become a unit unnamed at the call site, and a unit must not leave as a
///   float by an `.into()` that hides which quantity it was. Build with `new`, read with `get`
///   (generic code: the `Unit` trait's `from_raw` / `Quantity::get`).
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
/// - `HoldFactor + HoldFactor`, `HoldFactor * f64`: a hold is a count of frames read after
///   rounding; a sum or a scaled factor can fall below 1. Build the new factor from the raw number
///   with `HoldFactor::new` (refusing) or `HoldFactor::clamped`.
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
/// - `Q`: zero is outside the documented range.
///
/// ```compile_fail,E0277
/// use tutti_units::Q;
/// let _ = Q::default();
/// ```
#[cfg(doctest)]
struct OmittedEffectsDefaults;

#[cfg(test)]
mod tests;
