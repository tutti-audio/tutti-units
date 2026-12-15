//! `Seconds` and `TimecodeFrames`.

#[cfg(doc)]
use crate::Frame;
use crate::{Hz, SampleRate, Samples, Unit};

/// A length of time, or a point in time, in seconds.
///
/// It is stored as an `f64`, so it keeps better than nanosecond precision for up to an hour
/// (an `f32` would be 0.24 ms apart at one hour). Convert to a number of frames with
/// [`to_samples`](Seconds::to_samples), [`to_samples_floor`](Seconds::to_samples_floor) or
/// [`to_samples_ceil`](Seconds::to_samples_ceil), which differ in how they round.
///
/// # Examples
///
/// ```
/// use tutti_units::{SampleRate, Samples, Seconds};
///
/// let delay = Seconds::new(0.010_51); // 504.48 frames at 48 kHz
/// assert_eq!(delay.to_samples(SampleRate::HZ_48000), Samples::new(504));
/// assert_eq!(delay.to_samples_ceil(SampleRate::HZ_48000), Samples::new(505));
/// assert_eq!(Seconds::new(0.5) + Seconds::new(0.25), Seconds::new(0.75));
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[unit(Serde(feature = "serde"))]
#[unit(Default, Ordered, Bounded, Additive, Signed, Scalable, Ratio, Atomic)]
pub struct Seconds(f64);

impl Seconds {
    /// Returns the frequency of a wave whose cycle lasts this long, `1 / t`, or `None` if the
    /// time is zero, negative or not finite, or the frequency overflows.
    ///
    /// [`Hz::period`] is the inverse.
    #[inline]
    #[must_use]
    pub fn frequency(self) -> Option<Hz> {
        if !(self.0.is_finite() && self.0 > 0.0) {
            return None;
        }
        let hz = 1.0 / self.0;
        if hz.is_finite() {
            Some(Hz::new(hz))
        } else {
            None
        }
    }

    /// Returns the number of frames in this time at `sample_rate`, rounded to the nearest.
    ///
    /// NaN, negative and non-finite values give zero, and a value too large for `usize` gives
    /// `usize::MAX`. See also [`to_samples_floor`](Self::to_samples_floor) and
    /// [`to_samples_ceil`](Self::to_samples_ceil).
    ///
    /// ```
    /// use tutti_units::{SampleRate, Samples, Seconds};
    /// assert_eq!(Seconds::new(0.5).to_samples(SampleRate::HZ_48000), Samples::new(24_000));
    /// assert_eq!(Seconds::new(-1.0).to_samples(SampleRate::HZ_48000), Samples::ZERO);
    /// ```
    #[inline]
    pub fn to_samples(self, sample_rate: SampleRate) -> Samples {
        Self::frames(self.0 * sample_rate.get(), libm::round)
    }

    /// Returns the number of frames in this time at `sample_rate`, rounded down: the number of
    /// whole frames that have elapsed.
    ///
    /// ```
    /// use tutti_units::{SampleRate, Samples, Seconds};
    /// let time = Seconds::new(0.010_51); // 504.48 frames
    /// assert_eq!(time.to_samples_floor(SampleRate::HZ_48000), Samples::new(504));
    /// ```
    #[inline]
    pub fn to_samples_floor(self, sample_rate: SampleRate) -> Samples {
        Self::frames(self.0 * sample_rate.get(), libm::floor)
    }

    /// Returns the number of frames in this time at `sample_rate`, rounded up: the number of
    /// frames needed to hold this time, for example to size a delay buffer.
    ///
    /// ```
    /// use tutti_units::{SampleRate, Samples, Seconds};
    /// let time = Seconds::new(0.010_51); // 504.48 frames
    /// assert_eq!(time.to_samples_ceil(SampleRate::HZ_48000), Samples::new(505));
    /// ```
    #[inline]
    pub fn to_samples_ceil(self, sample_rate: SampleRate) -> Samples {
        Self::frames(self.0 * sample_rate.get(), libm::ceil)
    }

    /// Returns the number of frames in this time at `sample_rate`, rounded to the nearest
    /// (halves away from zero), as a signed number.
    ///
    /// Unlike [`to_samples`](Self::to_samples) it keeps negative values. NaN gives 0, and a
    /// value too large for an `i64` (an infinity included) stops at the largest or smallest
    /// `i64`. The result is a plain `i64`, because the crate has no signed frame type:
    /// [`Frame`] is unsigned.
    ///
    /// ```
    /// use tutti_units::{SampleRate, Seconds};
    /// assert_eq!(Seconds::new(-0.5).to_frame_offset(SampleRate::HZ_48000), -24_000);
    /// ```
    #[inline]
    pub fn to_frame_offset(self, sample_rate: SampleRate) -> i64 {
        let raw = self.0 * sample_rate.get();
        // `as` saturates out-of-range and infinite values into `i64`.
        if raw.is_nan() {
            0
        } else {
            libm::round(raw) as i64
        }
    }

    /// Returns the coefficient `c = 1 - exp(-1 / (t * rate))`, computed as `-expm1(-1 / (t * rate))`
    /// so that a long time constant keeps its relative precision, of a one-pole smoothing filter
    /// with this time constant `t`, for a filter applied once per frame at `rate`:
    /// `y += c * (x - y)`.
    ///
    /// After `t` seconds, a step input has covered `1 - 1/e` (about 63%) of its way. A time
    /// constant of zero, negative or NaN gives 1.0 (instant), and infinity gives 0.0 (the
    /// output never moves).
    #[inline]
    pub fn to_one_pole_coefficient(self, rate: SampleRate) -> f64 {
        Self::one_pole(self.0 * rate.get())
    }

    /// Returns `exp(-1 / (t * rate))`: the fraction of the distance to the target that remains
    /// after each frame of a one-pole smoother with this time constant `t`, so that
    /// `y = x + r * (y - x)`.
    ///
    /// It equals `1 - c` for `c` from
    /// [`to_one_pole_coefficient`](Self::to_one_pole_coefficient), but is more accurate when `c`
    /// is close to 1. A time constant of zero, negative or NaN gives 0.0 (instant), and infinity
    /// gives 1.0.
    #[inline]
    #[must_use]
    pub fn to_one_pole_decay(self, rate: SampleRate) -> f64 {
        let n = self.0 * rate.get();
        if n > 0.0 { libm::exp(-1.0 / n) } else { 0.0 }
    }

    /// Returns `1 - exp(-step / t)`, the coefficient of a one-pole smoother with this time
    /// constant `t` that is updated every `step` seconds, rather than every frame.
    ///
    /// A time constant that is not above zero (or NaN) gives 1.0. A `step` that is not above
    /// zero (or NaN), with a positive time constant, gives 0.0.
    #[inline]
    #[must_use]
    pub fn to_one_pole_coefficient_over(self, step: Seconds) -> f64 {
        if self.0 > 0.0 {
            if step.0 > 0.0 {
                Self::one_pole(self.0 / step.0)
            } else {
                0.0
            }
        } else {
            1.0
        }
    }

    /// `1 − exp(−1 / n)` for a decay length of `n` steps: 1 for an `n`
    /// that is not above zero (or NaN), 0 for an infinite one. It is
    /// `−expm1(−1 / n)`, which keeps its relative precision for a long
    /// `n`, and `libm`'s, so it is the same on every target.
    #[inline]
    fn one_pole(n: f64) -> f64 {
        if n > 0.0 { -libm::expm1(-1.0 / n) } else { 1.0 }
    }

    /// Applies `round`, then converts to `usize`. Non-finite and negative inputs give zero.
    #[inline]
    fn frames(raw: f64, round: fn(f64) -> f64) -> Samples {
        if !raw.is_finite() || raw <= 0.0 {
            return Samples::ZERO;
        }
        Samples::new(round(raw) as usize)
    }
}

/// A number of SMPTE timecode frames, which may include a fraction.
///
/// A timecode frame is a video frame (24, 25, 30 or another number per second), not an audio
/// frame: for that, see [`Frame`]. The number counts the frames that have elapsed,
/// not the label shown on a timecode display; drop-frame timecode skips some labels. Use
/// [`round`](TimecodeFrames::round) and [`floor`](TimecodeFrames::floor) to get a whole count.
///
/// # Arithmetic
///
/// `TimecodeFrames` can be compared, added, subtracted, negated and scaled by an `f64`. It has
/// no `*` or `/` with another `TimecodeFrames` and no `%`: a label wraps by its own fields
/// (seconds, minutes, hours), not by a remainder of the count.
///
/// # Examples
///
/// ```
/// use tutti_units::TimecodeFrames;
///
/// let position = TimecodeFrames::new(-1.5);
/// assert_eq!(position.floor(), 0); // a count before zero has no whole frames
/// assert_eq!(position.split(), Some((-2, TimecodeFrames::new(0.5))));
/// assert_eq!(TimecodeFrames::from_count(25).round(), 25);
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[unit(Serde(feature = "serde"))]
#[unit(Default, Ordered, Bounded, Additive, Signed, Scalable, Atomic)]
pub struct TimecodeFrames(f64);

/// The count of frames from which a whole number is no longer exact in an `f64`.
const EXACT_FRAMES: f64 = (1u64 << 53) as f64;

impl TimecodeFrames {
    /// Creates a `TimecodeFrames` from a whole number of frames, exact up to 2^53.
    #[inline]
    #[must_use]
    pub const fn from_count(count: u64) -> Self {
        Self(count as f64)
    }

    /// Returns the absolute value.
    #[inline]
    #[must_use]
    pub fn abs(self) -> Self {
        Self(self.0.abs())
    }

    /// Returns the number of frames rounded to the nearest whole number, halves away from zero.
    ///
    /// A NaN or negative count gives 0, and a count past `u64::MAX` gives `u64::MAX`.
    #[inline]
    #[must_use]
    pub fn round(self) -> u64 {
        libm::round(self.0) as u64
    }

    /// Returns the number of whole frames, rounded down.
    ///
    /// A NaN or negative count gives 0, and a count past `u64::MAX` gives `u64::MAX`.
    #[inline]
    #[must_use]
    pub fn floor(self) -> u64 {
        libm::floor(self.0) as u64
    }

    /// Returns the whole frames (rounded toward negative infinity, so -1.5 is -2) and the
    /// remaining fraction in `0..1`, which add up to the count.
    ///
    /// Unlike [`floor`](Self::floor) it keeps a count before zero. It returns `None` for NaN,
    /// an infinity, and a count of 2^53 or more, whose whole part is no longer exact.
    #[inline]
    #[must_use]
    pub fn split(self) -> Option<(i64, TimecodeFrames)> {
        if !self.0.is_finite() || self.0.abs() >= EXACT_FRAMES {
            return None;
        }
        let whole = libm::floor(self.0);
        // `whole` is a whole number below 2^53 in magnitude, so both casts are exact.
        Some((whole as i64, Self(self.0 - whole)))
    }
}

#[cfg(test)]
mod tests;
