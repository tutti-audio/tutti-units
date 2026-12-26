//! `Seconds` and `TimecodeFrames`.

#[cfg(doc)]
use crate::Frame;
use crate::{FrameOffset, Hz, SampleRate, Samples, Unit};

/// A length of time, or a point in time, in seconds.
///
/// Create one with [`Seconds::new`], or with `Seconds::finite` for a number from a user or a file,
/// which refuses NaN and infinity.
///
/// # Examples
///
/// Times add, and become a number of frames at a sample rate:
///
/// ```
/// use tutti_units::{SampleRate, Samples, Seconds};
///
/// assert_eq!(Seconds::new(0.5) + Seconds::new(0.25), Seconds::new(0.75));
///
/// let delay = Seconds::new(0.010_51); // 504.48 frames at 48 kHz
/// assert_eq!(delay.to_samples(SampleRate::HZ_48000), Samples::new(504));
/// assert_eq!(delay.to_samples_ceil(SampleRate::HZ_48000), Samples::new(505));
/// ```
///
/// # Rounding to frames
///
/// [`to_samples`](Seconds::to_samples) rounds to the nearest frame,
/// [`to_samples_floor`](Seconds::to_samples_floor) down and
/// [`to_samples_ceil`](Seconds::to_samples_ceil) up.
///
/// # Precision
///
/// The value is an `f64`, so it stays better than a nanosecond precise for up to an hour. An `f32`
/// would be 0.24 ms coarse at one hour.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(Default, Ordered, Bounded, Additive, Signed, Scalable, Ratio, Atomic)]
pub struct Seconds(f64);

impl Seconds {
    /// Returns the frequency of a wave whose cycle lasts this long, `1 / t`.
    ///
    /// Returns `None` if the time is zero, negative or not finite, or if the frequency overflows.
    /// [`Hz::period`] is the inverse.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_units::{Hz, Seconds};
    ///
    /// assert_eq!(Seconds::new(0.002).frequency(), Some(Hz::new(500.0)));
    /// assert_eq!(Seconds::new(0.0).frequency(), None);
    /// ```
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
    /// `i64`. The result is a [`FrameOffset`], because [`Frame`] is unsigned.
    ///
    /// ```
    /// use tutti_units::{SampleRate, Seconds};
    /// assert_eq!(Seconds::new(-0.5).to_frame_offset(SampleRate::HZ_48000).get(), -24_000);
    /// ```
    #[inline]
    pub fn to_frame_offset(self, sample_rate: SampleRate) -> FrameOffset {
        let raw = self.0 * sample_rate.get();
        // `as` saturates out-of-range and infinite values into `i64`.
        FrameOffset::new(if raw.is_nan() {
            0
        } else {
            libm::round(raw) as i64
        })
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

/// A count of video frames as used by SMPTE timecode, which may include a fraction.
///
/// *SMPTE timecode* is the `hours:minutes:seconds:frames` clock of film and video. Its frames are
/// pictures (24, 25, 30 or another number per second), not audio frames: for those, see [`Frame`].
///
/// Create one with [`from_count`](TimecodeFrames::from_count), or with `TimecodeFrames::new` for a
/// fraction. The number counts frames elapsed, not the label on a timecode display, which skips
/// some numbers in *drop-frame* timecode.
///
/// # Examples
///
/// [`floor`](TimecodeFrames::floor) stops at zero, and [`split`](TimecodeFrames::split) keeps a
/// count before zero:
///
/// ```
/// use tutti_units::TimecodeFrames;
///
/// let position = TimecodeFrames::new(-1.5);
/// assert_eq!(position.floor(), 0);
/// assert_eq!(position.split(), Some((-2, TimecodeFrames::new(0.5))));
/// assert_eq!(TimecodeFrames::from_count(25).round(), 25);
/// ```
///
/// # Arithmetic
///
/// `TimecodeFrames` can be compared, added, subtracted, negated and scaled by an `f64`.
///
/// It has no `*` or `/` with another `TimecodeFrames` and no `%`. A timecode label wraps by its own
/// fields of seconds, minutes and hours, not by a remainder of the count.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(Default, Ordered, Bounded, Additive, Signed, Scalable, Atomic)]
pub struct TimecodeFrames(f64);

/// The count of frames from which a whole number is no longer exact in an `f64`.
const EXACT_FRAMES: f64 = (1u64 << 53) as f64;

impl TimecodeFrames {
    /// Creates a `TimecodeFrames` from a whole number of frames, exact up to 2^53.
    ///
    /// See the [type's example](TimecodeFrames#examples).
    #[inline]
    #[must_use]
    pub const fn from_count(count: u64) -> Self {
        Self(count as f64)
    }

    /// Returns the absolute value.
    ///
    /// # Examples
    ///
    /// The count without its sign:
    ///
    /// ```
    /// use tutti_units::TimecodeFrames;
    ///
    /// assert_eq!(TimecodeFrames::new(-2.5).abs(), TimecodeFrames::new(2.5));
    /// ```
    #[inline]
    #[must_use]
    pub fn abs(self) -> Self {
        Self(self.0.abs())
    }

    /// Returns the number of frames rounded to the nearest whole number, halves away from zero.
    ///
    /// A NaN or negative count gives 0, and a count past `u64::MAX` gives `u64::MAX`.
    ///
    /// # Examples
    ///
    /// `round` goes to the nearest whole frame and `floor` down. Both stop at zero:
    ///
    /// ```
    /// use tutti_units::TimecodeFrames;
    ///
    /// let position = TimecodeFrames::new(29.5);
    /// assert_eq!((position.round(), position.floor()), (30, 29));
    /// assert_eq!(TimecodeFrames::new(-3.0).round(), 0);
    /// ```
    #[inline]
    #[must_use]
    pub fn round(self) -> u64 {
        libm::round(self.0) as u64
    }

    /// Returns the number of whole frames, rounded down.
    ///
    /// A NaN or negative count gives 0, and a count past `u64::MAX` gives `u64::MAX`.
    ///
    /// See the [example of `round`](Self::round).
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
    ///
    /// # Examples
    ///
    /// A count before zero keeps its sign in the whole part:
    ///
    /// ```
    /// use tutti_units::TimecodeFrames;
    ///
    /// assert_eq!(TimecodeFrames::new(-1.5).split(), Some((-2, TimecodeFrames::new(0.5))));
    /// assert_eq!(TimecodeFrames::new(f64::NAN).split(), None);
    /// ```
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
