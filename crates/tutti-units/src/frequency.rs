//! Frequency and rate: `Hz`, `PositiveHz`, `NonNegativeHz` and `SampleRate`.

use crate::{FrequencyRatio, Radians, Samples, Seconds, Unit};

/// A frequency in hertz (cycles per second), such as a filter cutoff or an oscillator's pitch.
///
/// Create one with [`Hz::new`], which keeps any number, or with `Hz::finite`, which refuses NaN
/// and infinity, for a number from a user or a file.
///
/// # Examples
///
/// Frequencies scale by a number, and two of them divide to a plain ratio:
///
/// ```
/// use tutti_units::Hz;
///
/// assert_eq!(Hz::new(440.0) * 2.0, Hz::new(880.0));
/// assert_eq!(Hz::new(880.0) / Hz::new(440.0), 2.0);
/// ```
///
/// `new` keeps a NaN, and `finite` refuses it:
///
/// ```
/// use tutti_units::Hz;
///
/// assert!(Hz::new(f64::NAN).get().is_nan());
/// assert_eq!(Hz::finite(f64::NAN), None);
/// assert_eq!(Hz::finite(440.0), Some(Hz::new(440.0)));
/// ```
///
/// # Arithmetic
///
/// `Hz` can be compared, added, subtracted, negated, scaled by an `f64` and divided by another
/// `Hz`.
///
/// It has no `Default`, because no frequency is a natural starting value: use [`Hz::ZERO`].
///
/// It has no `1.0 / hz`. To go between a frequency and a period, use [`period`](Hz::period) and
/// [`Seconds::frequency`](crate::Seconds::frequency).
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(Ordered, Bounded, Additive, Signed, Scalable, Ratio, Atomic)]
pub struct Hz(f64);

impl Hz {
    /// A frequency of zero hertz.
    pub const ZERO: Hz = Hz(0.0);

    /// Returns the duration of one cycle, `1 / f`.
    ///
    /// Returns `None` if the frequency is zero, negative or not finite.
    /// [`Seconds::frequency`] is the inverse.
    ///
    /// # Examples
    ///
    /// A 500 Hz wave repeats every 2 milliseconds:
    ///
    /// ```
    /// use tutti_units::{Hz, Seconds};
    ///
    /// assert_eq!(Hz::new(500.0).period(), Some(Seconds::new(0.002)));
    /// assert_eq!(Hz::ZERO.period(), None);
    /// ```
    #[inline]
    #[must_use]
    pub fn period(self) -> Option<Seconds> {
        if self.0.is_finite() && self.0 > 0.0 {
            Some(Seconds::new(1.0 / self.0))
        } else {
            None
        }
    }

    /// Returns how many times `other` goes into this frequency, `self / other`.
    ///
    /// The result is the interval between the two pitches. Convert it to cents with
    /// [`Cents::from_pitch_ratio`](crate::Cents::from_pitch_ratio).
    ///
    /// Returns `None` where the quotient is not a [`FrequencyRatio`]: a zero, negative or
    /// non-finite frequency, or a quotient past `f64::MAX`.
    ///
    /// # Examples
    ///
    /// 880 Hz is one octave (1200 cents) above 440 Hz:
    ///
    /// ```
    /// use tutti_units::{Cents, FrequencyRatio, Hz};
    ///
    /// let octave = Hz::new(880.0).ratio_to(Hz::new(440.0));
    /// assert_eq!(octave, Some(FrequencyRatio::OCTAVE));
    /// assert_eq!(Cents::from_pitch_ratio(octave.unwrap()), Cents::new(1200.0));
    /// assert_eq!(Hz::new(440.0).ratio_to(Hz::ZERO), None);
    /// ```
    #[inline]
    #[must_use]
    pub fn ratio_to(self, other: Hz) -> Option<FrequencyRatio> {
        FrequencyRatio::new(self.0 / other.0)
    }

    /// Returns the angle an oscillator at this frequency turns through in one frame at `rate`.
    ///
    /// This is `TAU * f / rate`, also called the digital angular frequency. `f / rate` is computed
    /// first, so a simple fraction of the rate, such as a quarter, gives the same fraction of `TAU`
    /// exactly.
    ///
    /// # Examples
    ///
    /// A quarter of the sample rate turns a quarter of a circle each frame:
    ///
    /// ```
    /// use tutti_units::{Hz, Radians, SampleRate};
    ///
    /// let angle = Hz::new(12_000.0).to_radians_per_frame(SampleRate::HZ_48000);
    /// assert_eq!(angle, Radians::new(core::f64::consts::FRAC_PI_2));
    /// ```
    #[inline]
    #[must_use]
    pub fn to_radians_per_frame(self, rate: SampleRate) -> Radians {
        Radians::new(core::f64::consts::TAU * (self.get() / rate.get()))
    }
}

/// A frequency in hertz that is above zero and finite.
///
/// Use it where a frequency is a divisor or goes into a logarithm, such as the lowest bin of a
/// spectrum or the spacing between bins.
///
/// [`PositiveHz::new`](PositiveHz::new) returns `None` for zero, a negative value, NaN and
/// infinity. [`hz`](PositiveHz::hz) turns it into an [`Hz`].
///
/// # Examples
///
/// ```
/// use tutti_units::{Hz, PositiveHz};
///
/// assert_eq!(PositiveHz::new(440.0).map(PositiveHz::hz), Some(Hz::new(440.0)));
/// assert_eq!(PositiveHz::new(0.0), None);
/// assert_eq!(PositiveHz::new(-1.0), None);
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(min = f64::MIN_POSITIVE, max = f64::MAX))]
pub struct PositiveHz(f64);

impl PositiveHz {
    /// Returns the frequency as an [`Hz`].
    ///
    /// See the [type's example](PositiveHz#examples).
    #[inline]
    #[must_use]
    pub fn hz(self) -> Hz {
        Hz::new(self.get())
    }
}

/// A frequency in hertz that is zero or more, and finite.
///
/// Use it for the edge of a frequency band, where zero means the constant offset (DC).
///
/// [`NonNegativeHz::new`](NonNegativeHz::new) returns `None` for a negative value, NaN and
/// infinity. [`hz`](NonNegativeHz::hz) turns it into an [`Hz`].
///
/// # Examples
///
/// ```
/// use tutti_units::{Hz, NonNegativeHz};
///
/// assert_eq!(NonNegativeHz::new(0.0).map(NonNegativeHz::hz), Some(Hz::ZERO));
/// assert_eq!(NonNegativeHz::new(-1.0), None);
/// assert_eq!(NonNegativeHz::new(f64::INFINITY), None);
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(min = 0.0, max = f64::MAX, neutral = 0.0))]
pub struct NonNegativeHz(f64);

impl NonNegativeHz {
    /// Returns the frequency as an [`Hz`].
    ///
    /// See the [type's example](NonNegativeHz#examples).
    #[inline]
    #[must_use]
    pub fn hz(self) -> Hz {
        Hz::new(self.get())
    }
}

/// The number of frames per second of a stream of audio, such as 48 000.
///
/// A *frame* is one sample for each channel. Create a rate with [`SampleRate::new`], with
/// [`from_hz`](SampleRate::from_hz) for a whole number from a file header, or with a constant
/// such as [`HZ_48000`](SampleRate::HZ_48000).
///
/// A rate is always finite and above zero: `new` returns `None` otherwise. For a literal,
/// `SampleRate::new(..).unwrap()` works in a constant.
///
/// # Examples
///
/// ```
/// use tutti_units::SampleRate;
///
/// assert_eq!(SampleRate::new(0.0), None);
/// assert_eq!(SampleRate::from_hz(0), None);
/// assert_eq!(SampleRate::from_hz(48_000), Some(SampleRate::HZ_48000));
/// ```
///
/// # Defaults and conversions
///
/// There is no `Default`. Where a rate is needed before the real one is known, use
/// [`DEFAULT`](SampleRate::DEFAULT).
///
/// There is no `From<f32>`: write `SampleRate::new(f64::from(x))`. The rate is stored as an
/// `f64`, because the error of an `f32` accumulates when a phase is summed over a long render.
///
/// # Equality and hashing
///
/// `SampleRate` is [`Eq`] and [`Hash`](core::hash::Hash), so it can key a map, such as a table of
/// filter settings per rate. It is never NaN, and two equal rates have the same bits.
///
/// # Arithmetic
///
/// `SampleRate` can be compared. It has no `+`, `*` or `/`. 44.1 kHz plus 48 kHz is not a rate,
/// and a scaled rate is the rate of another device.
///
/// The ratio of two rates is a resampling ratio, which the code that resamples computes itself.
/// The *Nyquist frequency*, the highest a stream can carry, is `rate.get() / 2.0`. A safety margin
/// below it belongs to the filter design that needs one.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(min = f64::MIN_POSITIVE, max = f64::MAX), Atomic)]
pub struct SampleRate(f64);

// The range starts above zero, so there is no NaN and `==` is reflexive.
impl Eq for SampleRate {}

// No NaN and no zero of either sign, so rates that are `==` have one bit pattern.
impl core::hash::Hash for SampleRate {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.0.to_bits().hash(state);
    }
}

impl SampleRate {
    /// Returns the sample rate of `hz` hertz, or `None` if `hz` is zero.
    ///
    /// See the [type's example](SampleRate#examples).
    #[inline]
    #[must_use]
    pub const fn from_hz(hz: u32) -> Option<Self> {
        Self::new(hz as f64)
    }
}

// Deliberately absent: `Add`, `Sub`, `Mul<f64>`, `Div<f64>` and `Div<SampleRate>`, as
// the `# Arithmetic` section of `SampleRate` says.

impl SampleRate {
    /// 44.1 kHz, the sample rate of audio CDs.
    pub const HZ_44100: Self = Self(44_100.0);

    /// 48 kHz, the usual sample rate of professional audio and video.
    pub const HZ_48000: Self = Self(48_000.0);

    /// 88.2 kHz, twice the CD rate.
    pub const HZ_88200: Self = Self(88_200.0);

    /// 96 kHz.
    pub const HZ_96000: Self = Self(96_000.0);

    /// 192 kHz.
    pub const HZ_192000: Self = Self(192_000.0);

    /// 22.05 kHz, half the CD rate.
    pub const HZ_22050: Self = Self(22_050.0);

    /// 8 kHz, the telephone rate.
    pub const HZ_8000: Self = Self(8_000.0);

    /// 44.1 kHz, for use where a rate is needed before the real one is known.
    pub const DEFAULT: Self = Self::HZ_44100;

    /// Returns the number of frames in one second, rounded up, which is at least one.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_units::{SampleRate, Samples};
    ///
    /// assert_eq!(SampleRate::HZ_44100.one_second(), Samples::new(44_100));
    /// ```
    #[inline]
    #[must_use]
    pub fn one_second(self) -> Samples {
        Seconds::new(1.0).to_samples_ceil(self)
    }
}

/// What a domain deliberately lacks is as load-bearing as what it has. Each omitted
/// operator below is a `compile_fail` example, so adding the operator fails a test.
///
/// - `From<raw> for Unit`, `From<Unit> for raw`, so `.into()` between a unit and its bare number: a
///   bare float must not become a unit unnamed at the call site, and a unit must not leave as a
///   float by an `.into()` that hides which quantity it was. Build with `new`, read with `get`
///   (generic code: the `Unit` trait's `from_raw` / `Quantity::get`).
///
/// ```compile_fail,E0277
/// use tutti_units::Hz;
/// let _: Hz = 1.0_f64.into();
/// ```
///
/// ```compile_fail,E0277
/// use tutti_units::Hz;
/// let _: f64 = Hz::new(440.0).into();
/// ```
///
/// - Reciprocal operators (`1.0 / Hz`, `Seconds / Hz`): a frequency and a period are one quantity
///   read two ways, and `Hz::period` / `Seconds::frequency` are the one route, with their `None`
///   for a value that has no reciprocal.
///
/// ```compile_fail,E0277
/// use tutti_units::Hz;
/// let _ = 1.0 / Hz::new(440.0);
/// ```
///
/// ```compile_fail,E0277
/// use tutti_units::{Hz, Seconds};
/// let _ = Seconds::new(1.0) / Hz::new(440.0);
/// ```
#[cfg(doctest)]
struct OmittedFrequencyOperators;

/// `Default` is listed only where zero is the type's obvious resting value (`Db` 0 dB,
/// `Seconds::ZERO`, the angles' and offsets' 0). A unit whose zero is outside its range or a
/// trap has none, and each omission is a `compile_fail` example.
///
/// - `Hz`, `Velocity`, `Drive`: no frequency, velocity or drive is the one to rest at.
///
/// ```compile_fail,E0277
/// use tutti_units::Hz;
/// let _ = Hz::default();
/// ```
#[cfg(doctest)]
struct OmittedFrequencyDefaults;

#[cfg(test)]
mod tests;
