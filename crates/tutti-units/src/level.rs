//! Level: decibels, the linear amplitude, the signed linear gain, and the attack and release of a follower.

#[cfg(doc)]
use crate::Feedback;
use crate::{SampleRate, Seconds, Unit};

/// Amplitude in decibels. Used for thresholds, gains, makeup, ceilings.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(Ordered, Bounded, Additive, Signed, Atomic)]
pub struct Db(f64);
// dB is logarithmic, so cascaded gain stages ADD — unlike `Beat + Beat`, this
// is meaningful. `Neg` inverts a gain (cut <-> boost).
// NOT `Scalable`: `Db(-6.0) * 2.0 == Db(-12.0)` squares the *amplitude*,
// it does not double the gain. Convert through `Amplitude` for amplitude scaling.
// NOT `Ratio`: a quotient of logarithms is not a quantity.

impl Default for Db {
    /// [`UNITY`](Db::UNITY), 0 dB.
    #[inline]
    fn default() -> Self {
        Db::UNITY
    }
}

impl Db {
    /// The metering floor. Silence has no logarithm, so a display needs a
    /// finite stand-in for it; `-inf` cannot be drawn on a fader.
    ///
    /// −144 dB is roughly the noise floor of 24-bit audio, so it is below
    /// anything real while staying finite.
    pub const FLOOR: Db = Db(-144.0);

    /// Unity gain: 0 dB, the one name of this value (a `Default` derive would add `ZERO`).
    pub const UNITY: Db = Db(0.0);

    /// This gain as a linear amplitude multiplier.
    #[inline]
    #[must_use]
    pub fn to_amplitude(self) -> Amplitude {
        Amplitude(libm::pow(10.0, self.0 / 20.0))
    }

    /// Amplitude as decibels (`20·log10`). **Silence is `-inf`, not
    /// [`FLOOR`](Self::FLOOR)**, the constant a consumer clamps to at its own
    /// boundary. A negative amplitude is NaN.
    ///
    /// No floor is applied. Silence has no logarithm, and what to substitute
    /// for it belongs to the consumer, not to the conversion: a meter wants one
    /// floor to bottom out at, a ratio on a ±60 dB scale wants its
    /// own bound, and arithmetic that must round-trip wants no floor at all
    /// (`to_amplitude` of `-inf` is exactly `0.0`, which a pinned floor loses).
    /// A caller that needs a floor pins it at its own boundary, where the
    /// choice is visible.
    ///
    /// `From<Amplitude> for Db` is this method, so `.into()` also yields `-inf`
    /// for silence — reach for it only where that is correct.
    #[inline]
    #[must_use]
    pub fn from_amplitude(amp: Amplitude) -> Db {
        Db(20.0 * libm::log10(amp.0))
    }

    /// A power ratio as decibels (`10·log10`). `power` is a dimensionless
    /// ratio of powers, the square of an amplitude ratio, so `0.5` is
    /// about -3.01 dB.
    ///
    /// Follows the rule of [`from_amplitude`](Self::from_amplitude): zero power
    /// is `-inf`, not [`FLOOR`](Self::FLOOR), the constant a consumer clamps to
    /// at its own boundary, and a negative power is NaN.
    #[inline]
    #[must_use]
    pub fn from_power(power: f64) -> Db {
        Db(10.0 * libm::log10(power))
    }
}

/// A linear gain multiplier.
///
/// **Not** a 0..1 quantity: a +6 dB peak is `Amplitude::new(2.0)`, and the
/// dynamics detectors routinely see values above unity. The only floor is
/// zero — [`SILENT`](Self::SILENT).
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(Ordered, Bounded, Scalable, Atomic)]
pub struct Amplitude(f64);
// NOT `Additive`: cascading two gain stages MULTIPLIES them. Summing
// amplitudes is what mixing two signals does, and that is the signals' job,
// not the gains'.

/// Amplitudes in series multiply: cascading two gain stages.
impl core::ops::Mul for Amplitude {
    type Output = Amplitude;
    #[inline]
    fn mul(self, rhs: Amplitude) -> Amplitude {
        Amplitude(self.0 * rhs.0)
    }
}

impl core::ops::MulAssign for Amplitude {
    #[inline]
    fn mul_assign(&mut self, rhs: Amplitude) {
        self.0 *= rhs.0;
    }
}

/// The amplitude of a cascade, from unity.
impl core::iter::Product for Amplitude {
    fn product<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Amplitude::UNITY, |a, b| a * b)
    }
}

impl Amplitude {
    /// Silence.
    pub const SILENT: Amplitude = Amplitude(0.0);
    /// Unity gain — the signal passes unchanged.
    pub const UNITY: Amplitude = Amplitude(1.0);

    /// The straight line from `self` to `to` at `t`: `self` at 0, `to` at 1.
    /// A gain ramp is linear in amplitude.
    #[inline]
    #[must_use]
    pub fn lerp(self, to: Amplitude, t: crate::Normalized) -> Amplitude {
        Amplitude(self.0 + (to.0 - self.0) * t.get())
    }
}

/// A signed linear gain: the multiplier on a signal, which may invert it.
///
/// Distinct from [`Amplitude`], which floors at zero and has a decibel
/// view: a feedback tap, an all-pass coefficient, a routing weight or a
/// mixing-matrix entry is negative as often as positive, and a negative gain
/// has no logarithm. A `Gain` is a label on a float, as [`Amplitude`] is:
/// any float is a gain, and the value a cell holds is what it reads back.
///
/// It composes by multiplication (`Gain * Gain`, signs multiply), sums
/// (`Gain + Gain`, the gain of two parallel paths) and scales a sample
/// ([`apply`](Self::apply)).
///
/// The signed multiplier: an all-pass coefficient, a polarity, a routing
/// weight. A delay's bounded feedback amount is [`Feedback`](crate::Feedback), not a `Gain`.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(Ordered, Bounded, Additive, Signed, Atomic)]
pub struct Gain(f64);
// NOT `Scalable`: `Amplitude * f64` scales the amplitude, so a `Gain * f64`
// that applied it to a sample would read differently for the same `x * 0.5`.
// Apply with `apply`; compose gains with `Gain * Gain`.
// NOT `Div` / `Ratio`: a quotient of gains divides by a zero gain. `recip` is
// the one reciprocal, and refuses zero.
// NOT a dB view: a negative gain has no logarithm. Take `to_amplitude` and its
// `Db::from_amplitude` where a level is meant.

impl Gain {
    /// No signal passes.
    pub const SILENT: Gain = Gain(0.0);
    /// The signal passes unchanged.
    pub const UNITY: Gain = Gain(1.0);
    /// The signal passes with its polarity inverted.
    pub const INVERTING: Gain = Gain(-1.0);

    /// This gain as an [`Amplitude`], or `None` when it is negative or NaN.
    #[inline]
    #[must_use]
    pub fn to_amplitude(self) -> Option<Amplitude> {
        if self.0 >= 0.0 {
            Some(Amplitude(self.0.abs()))
        } else {
            None
        }
    }

    /// How loud this gain is, without its sign: `|g|` as an [`Amplitude`].
    /// Total, unlike [`to_amplitude`](Self::to_amplitude), which refuses a
    /// negative gain; a NaN gain has a NaN magnitude.
    #[inline]
    #[must_use]
    pub fn magnitude(self) -> Amplitude {
        Amplitude(self.0.abs())
    }

    /// This gain applied to a sample.
    #[inline]
    #[must_use]
    pub fn apply(self, sample: f64) -> f64 {
        self.0 * sample
    }

    /// The gain that undoes this one (`1 / g`), or `None` when that is not
    /// finite: a zero, a gain so small its reciprocal overflows, or NaN.
    #[inline]
    #[must_use]
    pub fn recip(self) -> Option<Gain> {
        let r = 1.0 / self.0;
        if r.is_finite() { Some(Gain(r)) } else { None }
    }
}

/// Gains in series: signs multiply, magnitudes multiply.
impl core::ops::Mul for Gain {
    type Output = Gain;
    #[inline]
    fn mul(self, rhs: Gain) -> Gain {
        Gain(self.0 * rhs.0)
    }
}

impl core::ops::MulAssign for Gain {
    #[inline]
    fn mul_assign(&mut self, rhs: Gain) {
        self.0 *= rhs.0;
    }
}

/// The gain of a cascade, from unity.
impl core::iter::Product for Gain {
    fn product<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Gain(1.0), |a, b| a * b)
    }
}

// An amplitude is a gain that never inverts: total, lossless, one answer.
impl From<Amplitude> for Gain {
    #[inline]
    fn from(amp: Amplitude) -> Gain {
        Gain(amp.0)
    }
}

/// The attack and release times of a follower on a quantity that rises toward a target and
/// falls back: a meter's face, a spectrum's averaging, a compressor's gain.
///
/// Both times are finite and not negative; [`new`](Self::new) refuses anything else. A time of 0
/// is instant. The pair is the times only: the one-pole step each follower runs is its own,
/// and [`to_coefficients`](Self::to_coefficients) and [`to_coefficient_over`](Self::to_coefficient_over) are the coefficients it
/// steps with, as `current + c * (target - current)`.
///
/// ```
/// use tutti_units::{Ballistics, SampleRate, Seconds};
///
/// let meter = Ballistics::new(Seconds::new(0.01), Seconds::new(0.1)).unwrap();
/// let (attack, release) = meter.to_coefficients(SampleRate::new(48_000.0).unwrap());
/// assert!(attack > release, "the shorter time closes more of the gap per sample");
/// assert!(Ballistics::new(Seconds::new(-1.0), Seconds::new(0.1)).is_none());
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(try_from = "(f64, f64)", into = "(f64, f64)")
)]
pub struct Ballistics {
    attack: Seconds,
    release: Seconds,
}

/// A pair of times [`Ballistics`] refuses: the attack or the release is negative, NaN or
/// infinite. Carries the refused times.
#[derive(Clone, Copy, Debug, PartialEq, thiserror::Error)]
#[error(
    "({:?}, {:?}) is not an attack and release that are finite and not negative",
    .attack.get(),
    .release.get()
)]
pub struct TryFromBallisticsError {
    /// The attack given.
    pub attack: Seconds,
    /// The release given.
    pub release: Seconds,
}

/// A time that is finite and not negative.
fn valid(t: Seconds) -> bool {
    t.get().is_finite() && t.get() >= 0.0
}

impl Ballistics {
    /// The pair of `attack` and `release`, or `None` when either is negative, NaN or infinite.
    /// Never clamps.
    #[inline]
    #[must_use]
    pub fn new(attack: Seconds, release: Seconds) -> Option<Self> {
        if valid(attack) && valid(release) {
            Some(Self { attack, release })
        } else {
            None
        }
    }

    /// The time a rising quantity takes to close `1 - 1/e` of the gap.
    #[inline]
    #[must_use]
    pub fn attack(self) -> Seconds {
        self.attack
    }

    /// The time a falling quantity takes to close `1 - 1/e` of the gap.
    #[inline]
    #[must_use]
    pub fn release(self) -> Seconds {
        self.release
    }

    /// The one-pole coefficients `(attack, release)` of a smoother stepped once per sample at
    /// `rate`: [`Seconds::to_one_pole_coefficient`] of each time, `1 - exp(-1 / (t * rate))`, 1 for a
    /// time of 0.
    ///
    /// The coefficients are bare `f64`, which no unit covers (a fraction of the gap closed
    /// per step). Design coefficients, in `f64`; a bank narrows them once.
    #[inline]
    #[must_use]
    pub fn to_coefficients(self, rate: SampleRate) -> (f64, f64) {
        (
            self.attack.to_one_pole_coefficient(rate),
            self.release.to_one_pole_coefficient(rate),
        )
    }

    /// The coefficient of the attack (`rising`) or the release, for a smoother stepped once
    /// per `dt` of audio time: [`Seconds::to_one_pole_coefficient_over`]. For a smoother stepped once
    /// per block or per display frame. A time of 0 is 1, and a `dt` that is not above zero
    /// with a positive time moves nothing: 0. A design coefficient, in `f64`; a bank narrows it
    /// once.
    #[inline]
    #[must_use]
    pub fn to_coefficient_over(self, rising: bool, dt: Seconds) -> f64 {
        let time = if rising { self.attack } else { self.release };
        time.to_one_pole_coefficient_over(dt)
    }
}

/// The `(attack, release)` pair in seconds: the wire form under serde, read back through
/// [`Ballistics::new`], so a document cannot hold a refused time.
impl From<Ballistics> for (f64, f64) {
    fn from(b: Ballistics) -> Self {
        (b.attack.get(), b.release.get())
    }
}

/// Reads an `(attack, release)` pair in seconds, as serde does.
///
/// # Errors
///
/// [`TryFromBallisticsError`] when either time is negative, NaN or infinite.
impl TryFrom<(f64, f64)> for Ballistics {
    type Error = TryFromBallisticsError;

    fn try_from(pair: (f64, f64)) -> Result<Self, Self::Error> {
        let (attack, release) = (Seconds::new(pair.0), Seconds::new(pair.1));
        Self::new(attack, release).ok_or(TryFromBallisticsError { attack, release })
    }
}

/// What a domain deliberately lacks is as load-bearing as what it has. Each omitted
/// operator below is a `compile_fail` example, so adding the operator fails a test.
///
/// - `Db * f64`: squares the amplitude rather than doubling the gain.
///
/// ```compile_fail,E0369
/// use tutti_units::Db;
/// let _ = Db::new(-6.0) * 2.0;
/// ```
///
/// - `Db / Db`: a quotient of logarithms is not a quantity.
///
/// ```compile_fail,E0369
/// use tutti_units::Db;
/// let _ = Db::new(-6.0) / Db::new(-3.0);
/// ```
///
/// - `Amplitude + Amplitude`: cascading gains multiply; summing is what the signals do, not their gains. A ramp between two amplitudes is `Amplitude::lerp`.
///
/// ```compile_fail,E0369
/// use tutti_units::Amplitude;
/// let _ = Amplitude::new(0.5) + Amplitude::new(0.25);
/// ```
///
/// - `Gain * f64`, `f64 * Gain`, `Gain / f64`: `Amplitude` is scalable, so the same `x * 0.5` would read as scaling the gain there and as applying it here. `Gain::apply` applies a gain to a sample; compose with `Gain * Gain`.
///
/// ```compile_fail,E0308
/// use tutti_units::Gain;
/// let _ = Gain::new(0.5) * 2.0;
/// ```
///
/// ```compile_fail,E0277
/// use tutti_units::Gain;
/// let _ = 2.0 * Gain::new(0.5);
/// ```
///
/// ```compile_fail,E0369
/// use tutti_units::Gain;
/// let _ = Gain::new(0.5) / 2.0;
/// ```
///
/// - `Gain / Gain`, `Gain::to_db`: a quotient divides by a zero gain, and a negative gain has no logarithm. `Gain::recip` refuses a non-finite reciprocal; `to_amplitude` gives the `Amplitude` that `Db::from_amplitude` turns into the level.
///
/// ```compile_fail,E0369
/// use tutti_units::Gain;
/// let _ = Gain::new(0.5) / Gain::new(0.25);
/// ```
///
/// ```compile_fail,E0599
/// use tutti_units::Gain;
/// let _ = Db::from_amplitude(Gain::new(0.5));
/// ```
///
/// - `From<Gain> for Amplitude`: a negative gain has no amplitude. `to_amplitude` refuses it; `magnitude` names dropping the sign. (`From<Amplitude> for Gain` is present: total and lossless.)
///
/// ```compile_fail,E0277
/// use tutti_units::{Amplitude, Gain};
/// let _: Amplitude = Gain::new(0.5).into();
/// ```
///
/// - An `f32` twin of a unit or of a converter (`Db::to_amplitude_f32`): the level units are `f64`, and a routine that runs in `f32` narrows the value once per block, not per call.
///
/// ```compile_fail,E0599
/// use tutti_units::Db;
/// let _ = Db::new(-6.0).to_amplitude_f32();
/// ```
///
/// - `From<raw> for Unit`, `From<Unit> for raw`, so `.into()` between a unit and its bare number: a bare float must not become a unit unnamed at the call site, and a unit must not leave as a float by an `.into()` that hides which quantity it was. Build with `new`, read with `get` (generic code: the `Unit` trait's `from_raw` / `Quantity::get`).
///
/// ```compile_fail,E0277
/// use tutti_units::Db;
/// let _: Db = 1.0_f64.into();
/// ```
///
/// ```compile_fail,E0277
/// use tutti_units::Db;
/// let _: f64 = Db::new(-6.0).into();
/// ```
#[cfg(doctest)]
struct OmittedLevelOperators;

/// `Default` is listed only where zero is the type's obvious resting value (`Db` 0 dB,
/// `Seconds::ZERO`, the angles' and offsets' 0). A unit whose zero is outside its range or a
/// trap has none, and each omission is a `compile_fail` example.
///
/// - `Amplitude`, `Gain`: zero is silence, where the identity is `UNITY`.
///
/// ```compile_fail,E0277
/// use tutti_units::Amplitude;
/// let _ = Amplitude::default();
/// ```
///
/// ```compile_fail,E0277
/// use tutti_units::Gain;
/// let _ = Gain::default();
/// ```
#[cfg(doctest)]
struct OmittedLevelDefaults;

#[cfg(test)]
mod tests;
