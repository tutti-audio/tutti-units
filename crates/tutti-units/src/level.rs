//! `Db`, `FiniteDb`, `Amplitude`, `Gain` and `Ballistics`.

#[cfg(doc)]
use crate::Feedback;
use crate::{Seconds, Unit};

/// A level or a gain in decibels.
///
/// *Decibels* (dB) are a logarithmic scale: every 6.02 dB doubles the amplitude, and 0 dB leaves a
/// signal unchanged. Create one with [`Db::new`], or with `Db::finite` for a number from a user or
/// a file.
///
/// # Examples
///
/// Gain stages in series add. To scale a signal, convert to an [`Amplitude`]:
///
/// ```
/// use tutti_units::{Amplitude, Db};
///
/// assert_eq!(Db::new(-6.0) + Db::new(-6.0), Db::new(-12.0));
/// assert_eq!(Db::default(), Db::UNITY);
/// assert_eq!(Db::UNITY.to_amplitude(), Amplitude::UNITY);
/// ```
///
/// # Silence
///
/// Negative infinity is a level: that of silence, as [`from_amplitude`](Db::from_amplitude) gives
/// for an amplitude of zero. With the `serde` feature it is saved and read like any other level, as
/// the text `"-inf"` in a human-readable format such as JSON and as the number in a binary one.
/// NaN and positive infinity are refused both ways. `Db::finite` refuses silence too.
///
/// A human-readable format may also give a level as a text, such as `"-6.5"`, as those of query
/// strings, environment variables and XML attributes do. It is read from an XML attribute, but not
/// from an XML element: what an XML format hands over for an element is a map, which is refused.
///
/// # Arithmetic
///
/// `Db` can be compared, added, subtracted and negated.
///
/// It has no `*` or `/`. Multiplying decibels by a number would square the amplitude, and a
/// quotient of logarithms is not a level. To scale an amplitude, convert to [`Amplitude`] and
/// multiply.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde", negative_infinity))]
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

    /// Returns this level in nepers, `db * ln(10) / 20`.
    ///
    /// This is the neper of a field quantity such as amplitude, as the amplitude conversions of
    /// `Db` use: 20 dB is a factor of 10 in amplitude, which is `ln(10)` nepers. The result is a
    /// bare `f64`.
    ///
    /// ```
    /// use tutti_units::Db;
    /// assert_eq!(Db::new(0.0).nepers(), 0.0);
    /// assert!((Db::new(20.0).nepers() - core::f64::consts::LN_10).abs() < 1e-15);
    /// ```
    #[inline]
    #[must_use]
    pub fn nepers(self) -> f64 {
        self.0 * core::f64::consts::LN_10 / 20.0
    }

    /// Returns the level of a power ratio in decibels, `10 * log10(power)`.
    ///
    /// Use it for a ratio of powers or energies, and [`from_amplitude`](Db::from_amplitude) for a
    /// ratio of amplitudes. Zero gives `-inf` and a negative value gives NaN.
    ///
    /// # Examples
    ///
    /// Ten times the power is 10 dB:
    ///
    /// ```
    /// use tutti_units::Db;
    ///
    /// assert_eq!(Db::from_power(10.0), Db::new(10.0));
    /// ```
    #[inline]
    #[must_use]
    pub fn from_power(power: f64) -> Db {
        Db(10.0 * libm::log10(power))
    }
}

/// A level in decibels that is always finite, such as a compressor's threshold.
///
/// A plain [`Db`] can be negative infinity (silence) or NaN.
/// [`FiniteDb::new`](FiniteDb::new) returns `None` for those, and [`db`](FiniteDb::db) turns the
/// value into a [`Db`].
///
/// # Examples
///
/// ```
/// use tutti_units::{Db, FiniteDb};
///
/// assert_eq!(FiniteDb::new(-20.0).map(FiniteDb::db), Some(Db::new(-20.0)));
/// assert_eq!(FiniteDb::new(f64::NAN), None);
/// assert_eq!(FiniteDb::new(f64::NEG_INFINITY), None);
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(min = -f64::MAX, max = f64::MAX))]
pub struct FiniteDb(f64);

impl FiniteDb {
    /// Returns the level as a [`Db`].
    ///
    /// See the [type's example](FiniteDb#examples).
    #[inline]
    #[must_use]
    pub fn db(self) -> Db {
        Db::new(self.get())
    }
}

/// A factor that scales a signal: 1.0 leaves it unchanged, 0.0 silences it and 2.0 is about +6 dB.
///
/// Create one with [`Amplitude::new`], which returns `None` for a negative value, NaN and
/// infinity. It may be above 1.0, because a level can exceed full scale.
///
/// # Examples
///
/// Two stages in series multiply:
///
/// ```
/// use tutti_units::Amplitude;
///
/// let half = Amplitude::new(0.5).unwrap();
/// assert_eq!(half * half, Amplitude::new(0.25).unwrap());
/// assert_eq!(Amplitude::MAX * Amplitude::MAX, Amplitude::MAX);
/// assert_eq!(Amplitude::new(-1.0), None);
/// ```
///
/// # Other ways to create one
///
/// [`clamped`](Amplitude::clamped) moves a value into `0.0..=f64::MAX` (NaN gives 0.0), and so
/// does [`Unit::from_raw`]. `TryFrom<f64>` refuses what `new` refuses.
///
/// For a factor that may be negative, use [`Gain`]. For decibels, use [`Db::from_amplitude`].
///
/// # Arithmetic
///
/// `Amplitude` can be compared and multiplied by another `Amplitude`. A product that overflows
/// stops at `Amplitude::MAX`, and is never negative or NaN.
///
/// It has no `*` or `/` by an `f64`, because a negative factor would make a wrong amplitude: a
/// scale factor is itself an `Amplitude`. It has no `+`, because adding is what mixing two signals
/// does, not what two gains in a row do.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(min = 0.0, max = f64::MAX), Atomic)]
pub struct Amplitude(f64);
// NOT `Additive`: cascading two gain stages MULTIPLIES them. Summing
// amplitudes is what mixing two signals does, and that is the signals' job,
// not the gains'.
// NOT `Scalable`: a negative factor makes a wrong amplitude.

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
    pub const SILENT: Amplitude = Amplitude::MIN;
    /// The amplitude 1.0, which leaves a signal unchanged.
    pub const UNITY: Amplitude = Amplitude(1.0);
}

/// A factor that scales a signal and may be negative, which flips the signal upside down.
///
/// Flipping a signal is called inverting its *polarity*. Create one with [`Gain::new`], which
/// keeps any number, or use [`Gain::UNITY`] or [`Gain::INVERTING`].
///
/// # Examples
///
/// Gains in series multiply:
///
/// ```
/// use tutti_units::Gain;
///
/// assert_eq!(Gain::INVERTING * Gain::new(0.5), Gain::new(-0.5));
/// assert_eq!(Gain::INVERTING * Gain::INVERTING, Gain::UNITY);
/// ```
///
/// # Which type to use
///
/// An [`Amplitude`] is never negative and has a level in decibels. A `Gain` has none, because a
/// negative number has no logarithm: use [`to_amplitude`](Gain::to_amplitude) or
/// [`magnitude`](Gain::magnitude) where a level is meant.
///
/// For the coefficient of an all-pass filter, use
/// [`AllPassCoefficient`](crate::AllPassCoefficient). For the amount that a delay feeds back, use
/// [`Feedback`].
///
/// # Arithmetic
///
/// `Gain` can be compared, added (two parallel paths), subtracted, negated and multiplied by
/// another `Gain` (two stages in series).
///
/// It has no `*` by an `f64` and no `/`. Use [`recip`](Gain::recip) for the reciprocal.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(Ordered, Bounded, Additive, Signed, Atomic)]
pub struct Gain(f64);
// NOT `Scalable`: a `Gain * f64` would read differently from scaling a signal by the gain
// for the same `x * 0.5`. Compose gains with `Gain * Gain`.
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
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_units::{Amplitude, Gain};
    ///
    /// assert_eq!(Gain::UNITY.to_amplitude(), Some(Amplitude::UNITY));
    /// assert_eq!(Gain::INVERTING.to_amplitude(), None);
    /// ```
    #[inline]
    #[must_use]
    pub fn to_amplitude(self) -> Option<Amplitude> {
        Amplitude::new(self.0)
    }

    /// Returns the size of the gain without its sign, as an [`Amplitude`].
    ///
    /// An infinite gain gives `Amplitude::MAX` and a NaN gain gives [`Amplitude::SILENT`].
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_units::{Amplitude, Gain};
    ///
    /// assert_eq!(Gain::INVERTING.magnitude(), Amplitude::UNITY);
    /// ```
    #[inline]
    #[must_use]
    pub fn magnitude(self) -> Amplitude {
        Amplitude::clamped(self.0.abs())
    }

    /// Returns the gain that undoes this one, `1 / g`.
    ///
    /// Returns `None` if the result is not finite: the gain is zero, NaN, or so small that the
    /// reciprocal overflows.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_units::Gain;
    ///
    /// assert_eq!(Gain::new(2.0).recip(), Some(Gain::new(0.5)));
    /// assert_eq!(Gain::SILENT.recip(), None);
    /// ```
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

/// How fast a level meter or a compressor follows a signal up and down.
///
/// The *attack* is the time to react to a rise and the *release* the time to react to a fall.
/// Each is the time the value takes to cover about 63% (`1 - 1/e`) of the distance to its target,
/// and zero means instant.
///
/// Create one with [`Ballistics::new`], which returns `None` unless both times are finite and not
/// negative. The code that does the smoothing turns the times into its own coefficients.
///
/// # Examples
///
/// ```
/// use tutti_units::{Ballistics, Seconds};
///
/// let meter = Ballistics::new(Seconds::new(0.01), Seconds::new(0.1)).unwrap();
/// assert_eq!(meter.attack(), Seconds::new(0.01));
/// assert_eq!(meter.release(), Seconds::new(0.1));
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

/// `t` moved into `0..=f64::MAX`, with a NaN read as 0.
const fn clamped_time(t: Seconds) -> Seconds {
    // `raw > 0.0` is false for a NaN and for -0.0, which both become +0.0.
    let raw = t.get();
    Seconds::new(if raw > f64::MAX {
        f64::MAX
    } else if raw > 0.0 {
        raw
    } else {
        0.0
    })
}

/// A time that is finite and not negative.
fn valid(t: Seconds) -> bool {
    t.get().is_finite() && t.get() >= 0.0
}

impl Ballistics {
    /// Returns `Ballistics` with the given times, or `None` if either is negative, NaN or
    /// infinite.
    ///
    /// See the [type's example](Ballistics#examples).
    #[inline]
    #[must_use]
    pub fn new(attack: Seconds, release: Seconds) -> Option<Self> {
        if valid(attack) && valid(release) {
            Some(Self { attack, release })
        } else {
            None
        }
    }

    /// Returns `Ballistics` with each time moved into its range: a time that is negative or NaN
    /// becomes 0 (instant) and one that is infinite becomes the longest finite time.
    ///
    /// Use it for times that change while audio runs, where there is nobody to return an error
    /// to; use [`new`](Self::new) to validate a setting, which returns `None` instead of
    /// changing the value.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_units::{Ballistics, Seconds};
    ///
    /// let times = Ballistics::clamped(Seconds::new(f64::NAN), Seconds::new(0.2));
    /// assert_eq!(times, Ballistics::new(Seconds::ZERO, Seconds::new(0.2)).unwrap());
    /// ```
    #[inline]
    #[must_use]
    pub const fn clamped(attack: Seconds, release: Seconds) -> Self {
        Self {
            attack: clamped_time(attack),
            release: clamped_time(release),
        }
    }

    /// Returns the attack time: the time the value takes to cover about 63% of the distance to
    /// a higher target.
    ///
    /// See the [type's example](Ballistics#examples).
    #[inline]
    #[must_use]
    pub fn attack(self) -> Seconds {
        self.attack
    }

    /// Returns the release time: the time the value takes to cover about 63% of the distance to
    /// a lower target.
    ///
    /// See the [type's example](Ballistics#examples).
    #[inline]
    #[must_use]
    pub fn release(self) -> Seconds {
        self.release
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
/// - `Amplitude + Amplitude`: cascading gains multiply; summing is what the signals do, not their
///   gains.
///
/// ```compile_fail,E0369
/// use tutti_units::Amplitude;
/// let _ = Amplitude::new(0.5) + Amplitude::new(0.25);
/// ```
///
/// - `Gain * f64`, `f64 * Gain`, `Gain / f64`: `Amplitude` is scalable, so the same `x * 0.5` would
///   scale the gain there, and a gain here is a multiplier of a signal, not a value to scale.
///   Compose with `Gain * Gain`.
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
/// - `Gain / Gain`, `Gain::to_db`: a quotient divides by a zero gain, and a negative gain has no
///   logarithm. `Gain::recip` refuses a non-finite reciprocal; `to_amplitude` gives the `Amplitude`
///   that `Db::from_amplitude` turns into the level.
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
/// - `From<Gain> for Amplitude`: a negative gain has no amplitude. `to_amplitude` refuses it;
///   `magnitude` names dropping the sign. (`From<Amplitude> for Gain` is present: total and
///   lossless.)
///
/// ```compile_fail,E0277
/// use tutti_units::{Amplitude, Gain};
/// let _: Amplitude = Gain::new(0.5).into();
/// ```
///
/// - An `f32` twin of a unit or of a converter (`Db::to_amplitude_f32`): the level units are `f64`,
///   and a routine that runs in `f32` narrows the value once per block, not per call.
///
/// ```compile_fail,E0599
/// use tutti_units::Db;
/// let _ = Db::new(-6.0).to_amplitude_f32();
/// ```
///
/// - `From<raw> for Unit`, `From<Unit> for raw`, so `.into()` between a unit and its bare number: a
///   bare float must not become a unit unnamed at the call site, and a unit must not leave as a
///   float by an `.into()` that hides which quantity it was. Build with `new`, read with `get`
///   (generic code: the `Unit` trait's `from_raw` / `Quantity::get`).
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
