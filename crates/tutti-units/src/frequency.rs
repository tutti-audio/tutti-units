//! Frequency and rate: `Hz` and `SampleRate`.

use crate::{Radians, Samples, Seconds, Unit};

/// A frequency in hertz (cycles per second), for example a filter cutoff or an oscillator pitch.
///
/// # Arithmetic
///
/// `Hz` can be compared, added, subtracted, negated, scaled by an `f64` and divided by another
/// `Hz` to give an `f64`. It has no `Default`, because no frequency is a natural starting
/// value (use [`Hz::ZERO`]), and no reciprocal operators such as `1.0 / hz`: use
/// [`period`](Hz::period) and [`Seconds::frequency`](crate::Seconds::frequency) to convert
/// between a frequency and a period.
///
/// # Examples
///
/// ```
/// use tutti_units::Hz;
///
/// assert_eq!(Hz::new(440.0) * 2.0, Hz::new(880.0));
/// assert_eq!(Hz::new(880.0) / Hz::new(440.0), 2.0);
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[unit(Serde(feature = "serde"))]
#[unit(Ordered, Bounded, Additive, Signed, Scalable, Ratio, Atomic)]
pub struct Hz(f64);

impl Hz {
    /// A frequency of zero hertz.
    pub const ZERO: Hz = Hz(0.0);

    /// Returns the duration of one cycle, `1 / f`, or `None` if the frequency is zero,
    /// negative or not finite. [`Seconds::frequency`] is the inverse.
    #[inline]
    #[must_use]
    pub fn period(self) -> Option<Seconds> {
        if self.0.is_finite() && self.0 > 0.0 {
            Some(Seconds::new(1.0 / self.0))
        } else {
            None
        }
    }

    /// Returns the angle that an oscillator at this frequency turns through in one frame at
    /// `rate`, `TAU * f / rate` (the digital angular frequency).
    ///
    /// The cycles per frame, `f / rate`, is computed first, so that a simple fraction of the
    /// rate (a quarter, an eighth) gives the same fraction of `TAU` exactly.
    #[inline]
    #[must_use]
    pub fn to_radians_per_frame(self, rate: SampleRate) -> Radians {
        Radians::new(core::f64::consts::TAU * (self.get() / rate.get()))
    }

    /// Returns the coefficient `c = 1 - exp(-2 pi fc / fs)` of the one-pole low-pass filter whose
    /// corner is this frequency, for a filter applied once per frame at `rate`:
    /// `y += c * (x - y)`. The time constant is `1 / (2 pi fc)`.
    ///
    /// It is computed as `-expm1(-2 pi fc / fs)`, so a low cutoff at a high rate keeps its
    /// relative precision where `1 - exp(..)` would lose it. For a cutoff in `0..=rate / 2`; a
    /// cutoff of zero gives 0.0 (the output never moves).
    ///
    /// ```
    /// use tutti_units::{Hz, SampleRate};
    ///
    /// let rate = SampleRate::HZ_48000;
    /// let fc = Hz::new(48_000.0 / core::f64::consts::TAU);
    /// // At `fc = fs / (2 pi)` the time constant is one frame: `c = 1 - 1/e`.
    /// assert!((fc.to_one_pole_coefficient(rate) - (1.0 - (-1.0f64).exp())).abs() < 1e-15);
    /// ```
    #[inline]
    #[must_use]
    pub fn to_one_pole_coefficient(self, rate: SampleRate) -> f64 {
        -libm::expm1(-self.to_radians_per_frame(rate).get())
    }

    /// Returns the pole `exp(-2 pi fc / fs)` of the one-pole low-pass filter whose corner is this
    /// frequency: the fraction of the distance to the target that remains after each frame, so
    /// that `y = x + r * (y - x)`. It is `1 - c` for `c` from
    /// [`to_one_pole_coefficient`](Self::to_one_pole_coefficient), and is the more accurate of
    /// the two when `c` is close to 1.
    ///
    /// ```
    /// use tutti_units::{Hz, SampleRate};
    ///
    /// let fc = Hz::new(48_000.0 / core::f64::consts::TAU);
    /// assert!((fc.to_one_pole_decay(SampleRate::HZ_48000) - (-1.0f64).exp()).abs() < 1e-15);
    /// ```
    #[inline]
    #[must_use]
    pub fn to_one_pole_decay(self, rate: SampleRate) -> f64 {
        libm::exp(-self.to_radians_per_frame(rate).get())
    }
}

/// The number of frames per second of an audio stream, in hertz.
///
/// A sample rate is always finite and greater than zero: [`new`](SampleRate::new) returns `None`
/// otherwise, and `SampleRate::new(..).unwrap()` works in a constant for a literal. Common rates
/// are available as constants such as [`HZ_44100`](SampleRate::HZ_44100) and
/// [`HZ_48000`](SampleRate::HZ_48000). Use [`from_hz`](SampleRate::from_hz) to convert a whole
/// number, as stored in file headers. It is stored as an `f64`, because the error of an `f32`
/// accumulates when a phase is summed over a long render.
///
/// There is no `Default`: use [`DEFAULT`](SampleRate::DEFAULT) where a rate is needed before the
/// real one is known. There is no `From<f32>`; write `SampleRate::new(f64::from(x))`.
///
/// # Arithmetic
///
/// `SampleRate` can be compared. It has no `+`, `*` or `/`: 44.1 kHz plus 48 kHz is not a rate,
/// a scaled rate is a different device rate, and the ratio of two rates is a conversion ratio
/// that the code doing the conversion should compute for itself. To scale a rate to a frequency
/// that is safely below the Nyquist frequency, use [`nyquist_scaled`](SampleRate::nyquist_scaled).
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
#[repr(transparent)]
#[derive(PartialOrd, Clone, Copy, Debug, PartialEq, Unit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(what = "finite and above zero", valid = |raw| raw > 0.0 && raw < f64::INFINITY), Atomic)]
pub struct SampleRate(f64);

impl SampleRate {
    /// Returns the sample rate of `hz` hertz, or `None` if `hz` is zero.
    #[inline]
    #[must_use]
    pub const fn from_hz(hz: u32) -> Option<Self> {
        Self::new(hz as f64)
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

impl core::fmt::Display for SampleRate {
    #[inline]
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Display::fmt(&self.0, f)
    }
}

// Deliberately absent: `Add`, `Sub`, `Mul<f64>`, `Div<f64>` and `Div<SampleRate>`, as
// the `# Arithmetic` section of `SampleRate` says. `nyquist_scaled` replaces the scaling, so
// that an anti-aliasing margin is not a bare float.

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

    /// Returns the number of frames in one second, rounded up. It is at least one frame.
    #[inline]
    #[must_use]
    pub fn one_second(self) -> Samples {
        Seconds::new(1.0).to_samples_ceil(self)
    }

    /// Returns the Nyquist frequency (half the sample rate) multiplied by `margin`.
    ///
    /// A `margin` of 1.0 gives the Nyquist frequency itself. `margin` is limited to
    /// `0.0..=1.0`, so the result is never above it. Use a margin below 1.0 to keep a filter
    /// cutoff away from the Nyquist frequency, where some filter designs break down; how far
    /// depends on the design (a state-variable filter tolerates 0.499).
    ///
    /// ```
    /// use tutti_units::{Hz, SampleRate};
    /// assert_eq!(SampleRate::HZ_48000.nyquist_scaled(1.0), Hz::new(24_000.0));
    /// assert_eq!(SampleRate::HZ_48000.nyquist_scaled(2.0), Hz::new(24_000.0));
    /// assert_eq!(SampleRate::HZ_48000.nyquist_scaled(0.5), Hz::new(12_000.0));
    /// ```
    #[inline]
    #[must_use]
    pub fn nyquist_scaled(self, margin: f64) -> Hz {
        Hz(self.0 * margin.clamp(0.0, 1.0) * 0.5)
    }
}

/// What a domain deliberately lacks is as load-bearing as what it has. Each omitted
/// operator below is a `compile_fail` example, so adding the operator fails a test.
///
/// - `From<raw> for Unit`, `From<Unit> for raw`, so `.into()` between a unit and its bare number: a bare float must not become a unit unnamed at the call site, and a unit must not leave as a float by an `.into()` that hides which quantity it was. Build with `new`, read with `get` (generic code: the `Unit` trait's `from_raw` / `Quantity::get`).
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
/// - Reciprocal operators (`1.0 / Hz`, `Seconds / Hz`): a frequency and a period are one quantity read two ways, and `Hz::period` / `Seconds::frequency` are the one route, with their `None` for a value that has no reciprocal.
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
