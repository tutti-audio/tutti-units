//! `SampleSpan` and `ReadPosition`.

use crate::{SampleRate, Samples, Seconds, Unit};

/// A length in frames that may include a fraction, such as a delay time that falls between two
/// samples.
///
/// It is never negative: [`new`](SampleSpan::new) returns `None` for NaN, an infinity and a
/// negative value, and so does `TryFrom<f64>`; [`clamped`](SampleSpan::clamped) limits the value
/// instead. Use [`Samples`] for a whole number of frames, and [`ReadPosition`] for a place in a
/// buffer.
///
/// # Arithmetic
///
/// `SampleSpan` can be compared, added (the sum stops at `f64::MAX`) and divided by another
/// span, giving an `f64`. It has no `-`, negation, `*` or `/` by a number, because each could
/// leave the range. Use [`checked_sub`](SampleSpan::checked_sub),
/// [`saturating_sub`](SampleSpan::saturating_sub) and [`scaled`](SampleSpan::scaled) instead.
///
/// # Examples
///
/// ```
/// use tutti_units::{SampleRate, SampleSpan, Seconds};
///
/// let rate = SampleRate::HZ_48000;
/// let delay = SampleSpan::from_seconds(Seconds::new(0.25), rate).unwrap();
/// assert_eq!(delay.get(), 12_000.0);
/// assert_eq!(delay + delay, SampleSpan::new(24_000.0).unwrap());
/// assert_eq!(SampleSpan::new(-1.0), None);
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(min = 0.0, max = f64::MAX, neutral = 0.0), Atomic)]
pub struct SampleSpan(f64);

impl SampleSpan {
    /// Returns the span of `frames` frames. The value is exact up to 2^53 frames.
    #[inline]
    #[must_use]
    pub const fn from_samples(frames: Samples) -> SampleSpan {
        SampleSpan(frames.get() as f64)
    }

    /// Returns the number of frames that last `time` at `rate`, with the fraction kept. It is
    /// the inverse of [`to_seconds`](Self::to_seconds).
    ///
    /// Returns `None` if `time` is negative or NaN, or the result is too large.
    #[inline]
    #[must_use]
    pub fn from_seconds(time: Seconds, rate: SampleRate) -> Option<SampleSpan> {
        SampleSpan::new(time.get() * rate.get())
    }

    /// Returns the time this span lasts at `rate`.
    #[inline]
    #[must_use]
    pub fn to_seconds(self, rate: SampleRate) -> Seconds {
        Seconds::new(self.get() / rate.get())
    }

    /// Returns the span rounded down to a whole number of frames, stopping at `usize::MAX`.
    #[inline]
    #[must_use]
    pub fn to_samples_floor(self) -> Samples {
        Samples::new(libm::floor(self.0) as usize)
    }

    /// Returns the span rounded up to a whole number of frames, which is the size of a buffer
    /// that holds it. The result stops at `usize::MAX`.
    #[inline]
    #[must_use]
    pub fn to_samples_ceil(self) -> Samples {
        Samples::new(libm::ceil(self.0) as usize)
    }

    /// Returns the fractional part of the span, in `[0, 1)`: the distance from
    /// [`to_samples_floor`](Self::to_samples_floor) to the span.
    #[inline]
    #[must_use]
    pub fn fract(self) -> f64 {
        self.0 - libm::floor(self.0)
    }

    /// Returns `self - rhs`, or `None` if `rhs` is longer.
    #[inline]
    #[must_use]
    pub fn checked_sub(self, rhs: SampleSpan) -> Option<SampleSpan> {
        SampleSpan::new(self.0 - rhs.0)
    }

    /// Returns `self - rhs`, or a span of zero if `rhs` is longer.
    #[inline]
    #[must_use]
    pub fn saturating_sub(self, rhs: SampleSpan) -> SampleSpan {
        SampleSpan::clamped(self.0 - rhs.0)
    }

    /// Returns the span multiplied by `factor`, or `None` if `factor` is negative or NaN or the
    /// result is too large.
    #[inline]
    #[must_use]
    pub fn scaled(self, factor: f64) -> Option<SampleSpan> {
        SampleSpan::new(self.0 * factor)
    }
}

/// Adds two spans, stopping at `f64::MAX`.
impl core::ops::Add for SampleSpan {
    type Output = SampleSpan;
    #[inline]
    fn add(self, rhs: SampleSpan) -> SampleSpan {
        SampleSpan::clamped(self.0 + rhs.0)
    }
}

/// Adds a span, stopping at `f64::MAX`.
impl core::ops::AddAssign for SampleSpan {
    #[inline]
    fn add_assign(&mut self, rhs: SampleSpan) {
        *self = *self + rhs;
    }
}

/// Sums spans, starting from zero.
impl core::iter::Sum for SampleSpan {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(SampleSpan::NEUTRAL, |a, b| a + b)
    }
}

/// Returns how many times `rhs` fits in `self`, as a plain number. Dividing by zero gives
/// infinity, or NaN for 0 / 0.
impl core::ops::Div for SampleSpan {
    type Output = f64;
    #[inline]
    fn div(self, rhs: SampleSpan) -> f64 {
        self.0 / rhs.0
    }
}

/// A position in frames stored as a 64-bit fixed-point number, with 32 bits of whole frames and
/// 32 bits of fraction.
///
/// Unlike an `f32` or `f64`, its precision is the same everywhere in its range of `2^32` frames
/// (about 6.2 hours at 192 kHz), so a delay line or resampler that reads at a steadily moving
/// position does not drift: an `f32` at 10 s and 192 kHz has steps of 1/8 frame. Every operation
/// stops at [`MAX`](ReadPosition::MAX) instead of wrapping.
///
/// Use [`from_seconds`](ReadPosition::from_seconds), [`from_span`](ReadPosition::from_span) or
/// [`from_samples`](ReadPosition::from_samples) to create one from a time or a length, and
/// [`frames`](ReadPosition::frames) and [`span`](ReadPosition::span) to read it back.
///
/// # Examples
///
/// ```
/// use tutti_units::{ReadPosition, Samples};
///
/// let start = ReadPosition::from_samples(Samples::new(100));
/// let half_frame = ReadPosition::new(ReadPosition::COUNTS_PER_FRAME as u64 / 2);
/// assert_eq!(start.saturating_add(half_frame, Samples::new(4)).frames(), Samples::new(102));
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct ReadPosition(u64);

impl ReadPosition {
    /// The number of fraction bits, 32.
    pub const FRACTION_BITS: u32 = 32;
    /// The number of counts in one frame, `2^32`.
    pub const COUNTS_PER_FRAME: f64 = (1_u64 << Self::FRACTION_BITS) as f64;
    /// A position of zero frames.
    pub const ZERO: ReadPosition = ReadPosition(0);
    /// The largest position, just under `2^32` frames.
    pub const MAX: ReadPosition = ReadPosition(u64::MAX);

    /// Creates a position of `count / 2^32` frames.
    #[inline]
    #[must_use]
    pub const fn new(count: u64) -> ReadPosition {
        ReadPosition(count)
    }

    /// Returns the position as a count of `2^-32` frames.
    #[inline]
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }

    /// Returns the position of `frames` whole frames, stopping at [`MAX`](Self::MAX).
    #[inline]
    #[must_use]
    pub const fn from_samples(frames: Samples) -> ReadPosition {
        let n = frames.get() as u64;
        if n > u32::MAX as u64 {
            ReadPosition::MAX
        } else {
            ReadPosition(n << Self::FRACTION_BITS)
        }
    }

    /// Returns the position of `time` at `rate`, rounded to the nearest `2^-32` frame.
    ///
    /// NaN and a negative time give [`ZERO`](Self::ZERO), and a time past the range gives
    /// [`MAX`](Self::MAX).
    #[inline]
    #[must_use]
    pub fn from_seconds(time: Seconds, rate: SampleRate) -> ReadPosition {
        // Scaling by 2^32 is exact; `as` saturates at both ends and maps NaN to 0.
        ReadPosition((time.get() * rate.get() * Self::COUNTS_PER_FRAME + 0.5) as u64)
    }

    /// Returns the position of `span` frames, rounded to the nearest `2^-32` frame and stopping
    /// at [`MAX`](Self::MAX). It is [`from_seconds`](Self::from_seconds) for a span that is
    /// already in frames.
    #[inline]
    #[must_use]
    pub fn from_span(span: SampleSpan) -> ReadPosition {
        ReadPosition((span.get() * Self::COUNTS_PER_FRAME + 0.5) as u64)
    }

    /// Returns the position as a [`SampleSpan`].
    ///
    /// A position has 64 bits and an `f64` has 53, so a position beyond `2^21` frames is
    /// rounded.
    #[inline]
    #[must_use]
    pub fn span(self) -> SampleSpan {
        SampleSpan::clamped(self.0 as f64 / Self::COUNTS_PER_FRAME)
    }

    /// Returns the number of whole frames, rounding down.
    #[inline]
    #[must_use]
    pub const fn frames(self) -> Samples {
        Samples::new((self.0 >> Self::FRACTION_BITS) as usize)
    }

    /// Returns the fraction of a frame as a 64-bit binary fraction: the `2^-32` counts in the
    /// top 32 bits, so `2^63` is half a frame and the value is the fraction times `2^64`. It is
    /// never `2^64`, so the fraction stays below one frame.
    ///
    /// ```
    /// use tutti_units::{ReadPosition, Samples};
    ///
    /// let p = ReadPosition::new((7_u64 << 32) | (1 << 31));
    /// assert_eq!(p.frames(), Samples::new(7));
    /// assert_eq!(p.fraction_bits(), 1 << 63);
    /// ```
    #[inline]
    #[must_use]
    pub const fn fraction_bits(self) -> u64 {
        self.0 << Self::FRACTION_BITS
    }

    /// Returns the position `frames` frames after this one (before it if `frames` is negative).
    ///
    /// The offset is rounded to the nearest `2^-32` frame, with ties away from zero. The result
    /// stops at [`ZERO`](Self::ZERO) and [`MAX`](Self::MAX) instead of wrapping, an infinite
    /// offset goes to the matching end, and a NaN offset returns `self`.
    ///
    /// ```
    /// use tutti_units::ReadPosition;
    ///
    /// let p = ReadPosition::new(10_u64 << 32);
    /// assert_eq!(p.saturating_add_frames(0.5).get(), (10_u64 << 32) + (1 << 31));
    /// assert_eq!(p.saturating_add_frames(-11.0), ReadPosition::ZERO);
    /// ```
    #[inline]
    #[must_use]
    pub fn saturating_add_frames(self, frames: f64) -> ReadPosition {
        let counts = frames * Self::COUNTS_PER_FRAME;
        // The nearest count, ties away from zero, without a call: this runs per sample. The
        // addend is the float just under 1/2, so a sum reaches the next whole count only from a
        // half or more of one (and from `2^52` up, where a float is whole, it changes nothing).
        // `as` truncates, saturates at the `u64` range and maps NaN to 0.
        let moved = (counts.abs() + 0.499_999_999_999_999_94) as u64;
        ReadPosition(if counts >= 0.0 {
            self.0.saturating_add(moved)
        } else {
            self.0.saturating_sub(moved)
        })
    }

    /// Returns the position `frames` frames earlier, or [`ZERO`](Self::ZERO) if that is before
    /// the start.
    #[inline]
    #[must_use]
    pub const fn saturating_sub(self, frames: Samples) -> ReadPosition {
        ReadPosition(self.0.saturating_sub(ReadPosition::from_samples(frames).0))
    }

    /// Returns the position after `n` steps of `step`, computed in integers so that it equals
    /// `n` single additions, with no drift. The result stops at [`MAX`](Self::MAX).
    #[inline]
    #[must_use]
    pub const fn saturating_add(self, step: ReadPosition, n: Samples) -> ReadPosition {
        ReadPosition(self.0.saturating_add(step.0.saturating_mul(n.get() as u64)))
    }
}

#[cfg(test)]
mod tests;
