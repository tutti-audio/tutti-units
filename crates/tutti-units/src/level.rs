//! `Db`, `Amplitude`, `Gain` and `Ballistics`.

#[cfg(doc)]
use crate::Feedback;
use crate::{SampleRate, Seconds, Unit};

/// A level or a gain in decibels, a logarithmic scale where every 6.02 dB doubles the amplitude.
///
/// Convert with [`to_amplitude`](Db::to_amplitude) and [`from_amplitude`](Db::from_amplitude).
///
/// # Arithmetic
///
/// `Db` can be compared, added, subtracted and negated, so gain stages in series add. It has no
/// `*` or `/`: multiplying decibels by a number would square the amplitude, and a quotient of
/// logarithms is not a level. To scale an amplitude, convert to [`Amplitude`] and multiply.
///
/// # Examples
///
/// ```
/// use tutti_units::Db;
///
/// assert_eq!(Db::new(-6.0) + Db::new(-6.0), Db::new(-12.0));
/// assert_eq!(Db::default(), Db::UNITY);
/// ```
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
    /// Returns 0 dB.
    #[inline]
    fn default() -> Self {
        Db::UNITY
    }
}

impl Db {
    /// -144 dB, about the noise floor of 24-bit audio.
    ///
    /// Use it as a finite value to display for silence, whose true level is `-inf`.
    pub const FLOOR: Db = Db(-144.0);

    /// 0 dB: a gain that leaves a signal unchanged.
    pub const UNITY: Db = Db(0.0);

    /// Returns the linear amplitude that this level corresponds to, `10^(db / 20)`.
    ///
    /// A level whose amplitude is past `f64::MAX` (about 6165.1 dB) gives `Amplitude::MAX`, and a
    /// NaN level gives [`Amplitude::SILENT`]: the result is always within the range of an
    /// `Amplitude`.
    ///
    /// ```
    /// use tutti_units::{Amplitude, Db};
    /// assert_eq!(Db::new(0.0).to_amplitude().get(), 1.0);
    /// assert!((Db::new(-6.02).to_amplitude().get() - 0.5).abs() < 1e-3);
    /// assert_eq!(Db::new(7000.0).to_amplitude(), Amplitude::MAX);
    /// assert_eq!(Db::new(f64::NAN).to_amplitude(), Amplitude::SILENT);
    /// ```
    #[inline]
    #[must_use]
    pub fn to_amplitude(self) -> Amplitude {
        Amplitude::clamped(libm::pow(10.0, self.0 / 20.0))
    }

    /// Returns the level of a linear amplitude in decibels, `20 * log10(amp)`.
    ///
    /// An amplitude of zero (silence) gives `-inf`, not [`FLOOR`](Self::FLOOR). Use
    /// [`max`](Db::max) with [`FLOOR`](Self::FLOOR) if you need a finite value.
    ///
    /// ```
    /// use tutti_units::{Amplitude, Db};
    /// assert_eq!(Db::from_amplitude(Amplitude::UNITY), Db::new(0.0));
    /// assert_eq!(Db::from_amplitude(Amplitude::SILENT).get(), f64::NEG_INFINITY);
    /// ```
    #[inline]
    #[must_use]
    pub fn from_amplitude(amp: Amplitude) -> Db {
        Db(20.0 * libm::log10(amp.0))
    }

    /// Returns the level of a power ratio in decibels, `10 * log10(power)`.
    ///
    /// For example 0.5 gives about -3.01 dB. Zero gives `-inf` and a negative value gives NaN.
    #[inline]
    #[must_use]
    pub fn from_power(power: f64) -> Db {
        Db(10.0 * libm::log10(power))
    }
}

/// A linear amplitude factor: 1.0 leaves a signal unchanged, 0.0 silences it and 2.0 is about
/// +6 dB.
///
/// An `Amplitude` is always within `0.0..=f64::MAX`: it is not limited to 1.0, because a level
/// can exceed it, but it is never negative, NaN or infinite. [`new`](Amplitude::new) returns
/// `None` for a value outside the range, and so does `TryFrom<f64>`;
/// [`clamped`](Amplitude::clamped) limits the value instead (NaN gives 0.0), and so does
/// [`Unit::from_raw`]. Use [`Gain`] for a factor that can be negative. Convert to decibels with
/// [`Db::from_amplitude`].
///
/// # Arithmetic
///
/// `Amplitude` can be compared and multiplied by another `Amplitude` (stages in series). The
/// product of two values in the range is never negative or NaN, and one that overflows stops at
/// `Amplitude::MAX`. There is no `*` or `/` by an `f64`, because a negative factor would make a
/// wrong amplitude: a scale factor is itself an `Amplitude`. It has no `+`: adding amplitudes is
/// what mixing two signals does, not what cascading two gains does.
///
/// # Examples
///
/// ```
/// use tutti_units::Amplitude;
///
/// let half = Amplitude::new(0.5).unwrap();
/// assert_eq!(half * half, Amplitude::new(0.25).unwrap());
/// assert_eq!(Amplitude::MAX * Amplitude::MAX, Amplitude::MAX);
/// assert_eq!(Amplitude::new(-1.0), None);
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(range(what = "not negative and finite", valid = |raw| raw >= 0.0 && raw <= f64::MAX), Atomic)]
pub struct Amplitude(f64);
// NOT `Additive`: cascading two gain stages MULTIPLIES them. Summing
// amplitudes is what mixing two signals does, and that is the signals' job,
// not the gains'.
// NOT `Scalable`: a negative factor makes a wrong amplitude.

impl PartialOrd for Amplitude {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.0.partial_cmp(&other.0)
    }
}

impl core::fmt::Display for Amplitude {
    #[inline]
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Display::fmt(&self.0, f)
    }
}

impl Unit for Amplitude {
    /// Returns [`Amplitude::clamped`] of `v`.
    #[inline]
    fn from_raw(v: f64) -> Self {
        Amplitude::clamped(v)
    }

    #[inline]
    fn from_raw_checked(v: f64) -> Option<Self> {
        Amplitude::new(v)
    }
}

/// Returns the amplitude of two gain stages in series, at most `Amplitude::MAX`.
impl core::ops::Mul for Amplitude {
    type Output = Amplitude;
    #[inline]
    fn mul(self, rhs: Amplitude) -> Amplitude {
        // Both factors are in `0..=f64::MAX`, so the product is not NaN or negative; one that
        // overflowed is infinite and `min` holds it at the largest amplitude.
        Amplitude((self.0 * rhs.0).min(f64::MAX))
    }
}

/// Multiplies by the amplitude of another gain stage in series, stopping at `Amplitude::MAX`.
impl core::ops::MulAssign for Amplitude {
    #[inline]
    fn mul_assign(&mut self, rhs: Amplitude) {
        *self = *self * rhs;
    }
}

/// Multiplies the amplitudes, starting from 1.0 and stopping at `Amplitude::MAX`.
impl core::iter::Product for Amplitude {
    fn product<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Amplitude::UNITY, |a, b| a * b)
    }
}

impl Amplitude {
    /// The amplitude 0.0, which silences a signal.
    pub const SILENT: Amplitude = Amplitude(0.0);
    /// The largest amplitude, `f64::MAX`.
    pub const MAX: Amplitude = Amplitude(f64::MAX);
    /// The amplitude 1.0, which leaves a signal unchanged.
    pub const UNITY: Amplitude = Amplitude(1.0);

    /// Returns `v` limited to `0.0..=f64::MAX`, with NaN giving [`SILENT`](Self::SILENT).
    #[inline]
    #[must_use]
    pub fn clamped(v: f64) -> Amplitude {
        if v.is_nan() {
            Amplitude::SILENT
        } else {
            Amplitude(v.clamp(0.0, f64::MAX))
        }
    }

    /// Returns the amplitude `t` of the way from `self` to `to`: `self` at 0.0 and `to` at 1.0.
    #[inline]
    #[must_use]
    pub fn lerp(self, to: Amplitude, t: crate::Normalized) -> Amplitude {
        // Rounding can step a hair outside the two ends; the result is held in the range.
        Amplitude::clamped(self.0 + (to.0 - self.0) * t.get())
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

/// A multiplier applied to a signal, which may be negative and so invert it: a polarity flip or a
/// routing weight.
///
/// Unlike [`Amplitude`], which is never negative, a `Gain` has no decibel value,
/// because a negative gain has no logarithm; use [`to_amplitude`](Gain::to_amplitude) or
/// [`magnitude`](Gain::magnitude) where a level is meant. For the coefficient of an all-pass
/// filter use [`AllPassCoefficient`](crate::AllPassCoefficient), and for the amount that a delay
/// feeds back use [`Feedback`].
///
/// # Arithmetic
///
/// `Gain` can be compared, added (the gain of two parallel paths), subtracted, negated, and
/// multiplied by another `Gain` (stages in series). It has no `*` by an `f64` and no `/`; use
/// [`apply`](Gain::apply) to scale a sample and [`recip`](Gain::recip) for the reciprocal.
///
/// # Examples
///
/// ```
/// use tutti_units::Gain;
///
/// assert_eq!(Gain::INVERTING.apply(0.5), -0.5);
/// assert_eq!(Gain::INVERTING * Gain::INVERTING, Gain::UNITY);
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(Ordered, Bounded, Additive, Signed, Atomic)]
pub struct Gain(f64);
// NOT `Scalable`: a `Gain * f64` would read differently from applying the gain to a
// sample for the same `x * 0.5`. Apply with `apply`; compose gains with `Gain * Gain`.
// NOT `Div` / `Ratio`: a quotient of gains divides by a zero gain. `recip` is
// the one reciprocal, and refuses zero.
// NOT a dB view: a negative gain has no logarithm. Take `to_amplitude` and its
// `Db::from_amplitude` where a level is meant.

impl Gain {
    /// The gain 0.0, which silences a signal.
    pub const SILENT: Gain = Gain(0.0);
    /// The gain 1.0, which leaves a signal unchanged.
    pub const UNITY: Gain = Gain(1.0);
    /// The gain -1.0, which inverts the polarity of a signal.
    pub const INVERTING: Gain = Gain(-1.0);

    /// Returns this gain as an [`Amplitude`], or `None` if it is negative, NaN or infinite.
    #[inline]
    #[must_use]
    pub fn to_amplitude(self) -> Option<Amplitude> {
        Amplitude::new(self.0)
    }

    /// Returns the absolute value of the gain as an [`Amplitude`]: an infinite gain gives
    /// `Amplitude::MAX` and a NaN gain gives [`Amplitude::SILENT`].
    #[inline]
    #[must_use]
    pub fn magnitude(self) -> Amplitude {
        Amplitude::clamped(self.0.abs())
    }

    /// Returns `sample` multiplied by this gain.
    #[inline]
    #[must_use]
    pub fn apply(self, sample: f64) -> f64 {
        self.0 * sample
    }

    /// Returns `1 / g`, or `None` if the result is not finite (the gain is zero, so small that
    /// the reciprocal overflows, or NaN).
    #[inline]
    #[must_use]
    pub fn recip(self) -> Option<Gain> {
        let r = 1.0 / self.0;
        if r.is_finite() { Some(Gain(r)) } else { None }
    }
}

/// Returns the gain of two stages in series.
impl core::ops::Mul for Gain {
    type Output = Gain;
    #[inline]
    fn mul(self, rhs: Gain) -> Gain {
        Gain(self.0 * rhs.0)
    }
}

/// Multiplies by the gain of another stage in series.
impl core::ops::MulAssign for Gain {
    #[inline]
    fn mul_assign(&mut self, rhs: Gain) {
        self.0 *= rhs.0;
    }
}

/// Multiplies the gains, starting from 1.0.
impl core::iter::Product for Gain {
    fn product<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Gain(1.0), |a, b| a * b)
    }
}

/// Converts an amplitude to the equal gain.
impl From<Amplitude> for Gain {
    #[inline]
    fn from(amp: Amplitude) -> Gain {
        Gain(amp.0)
    }
}

/// The attack and release times of a level meter, compressor or other smoother whose value rises
/// toward a target and falls back.
///
/// Each time is the number of seconds the value takes to cover about 63% (`1 - 1/e`) of the
/// distance to its target. Both are finite and not negative, and zero means instant.
/// [`new`](Ballistics::new) returns `None` otherwise.
/// [`to_coefficients`](Ballistics::to_coefficients) and
/// [`to_coefficient_over`](Ballistics::to_coefficient_over) give the coefficients `c` of a
/// smoother that moves as `current + c * (target - current)`.
///
/// # Examples
///
/// ```
/// use tutti_units::{Ballistics, SampleRate, Seconds};
///
/// let meter = Ballistics::new(Seconds::new(0.01), Seconds::new(0.1)).unwrap();
/// let (attack, release) = meter.to_coefficients(SampleRate::HZ_48000);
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

/// The error returned when converting a pair of times to [`Ballistics`], because one of them is
/// negative, NaN or infinite. It holds the times that were given.
#[derive(Clone, Copy, Debug, PartialEq, thiserror::Error)]
#[error(
    "({:?}, {:?}) is not an attack and release that are finite and not negative",
    .attack.get(),
    .release.get()
)]
pub struct TryFromBallisticsError {
    /// The attack time that was given.
    pub attack: Seconds,
    /// The release time that was given.
    pub release: Seconds,
}

/// A time that is finite and not negative.
fn valid(t: Seconds) -> bool {
    t.get().is_finite() && t.get() >= 0.0
}

impl Ballistics {
    /// Returns `Ballistics` with the given times, or `None` if either is negative, NaN or
    /// infinite.
    #[inline]
    #[must_use]
    pub fn new(attack: Seconds, release: Seconds) -> Option<Self> {
        if valid(attack) && valid(release) {
            Some(Self { attack, release })
        } else {
            None
        }
    }

    /// Returns the attack time: the time the value takes to cover about 63% of the distance to
    /// a higher target.
    #[inline]
    #[must_use]
    pub fn attack(self) -> Seconds {
        self.attack
    }

    /// Returns the release time: the time the value takes to cover about 63% of the distance to
    /// a lower target.
    #[inline]
    #[must_use]
    pub fn release(self) -> Seconds {
        self.release
    }

    /// Returns the coefficients `(attack, release)` of a one-pole smoother that is updated once
    /// per frame at `rate`, as `new = old + coefficient * (target - old)`.
    ///
    /// Each is `1 - exp(-1 / (t * rate))` (see [`Seconds::to_one_pole_coefficient`]), or 1.0 for a
    /// time of zero.
    #[inline]
    #[must_use]
    pub fn to_coefficients(self, rate: SampleRate) -> (f64, f64) {
        (
            self.attack.to_one_pole_coefficient(rate),
            self.release.to_one_pole_coefficient(rate),
        )
    }

    /// Returns the attack coefficient if `rising` is true, otherwise the release coefficient, for
    /// a smoother that is updated every `dt` seconds (see
    /// [`Seconds::to_one_pole_coefficient_over`]).
    ///
    /// A time of zero gives 1.0, and a `dt` that is not above zero gives 0.0 unless the time is
    /// zero.
    #[inline]
    #[must_use]
    pub fn to_coefficient_over(self, rising: bool, dt: Seconds) -> f64 {
        let time = if rising { self.attack } else { self.release };
        time.to_one_pole_coefficient_over(dt)
    }
}

/// Converts to `(attack, release)` in seconds.
impl From<Ballistics> for (f64, f64) {
    fn from(b: Ballistics) -> Self {
        (b.attack.get(), b.release.get())
    }
}

/// Converts an `(attack, release)` pair in seconds. With the `serde` feature, deserializing goes
/// through this conversion.
///
/// # Errors
///
/// Returns [`TryFromBallisticsError`] if either time is negative, NaN or infinite.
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
