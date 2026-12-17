//! `SampleSpan`, `SamplePosition` and `ReadPosition`.

#[cfg(doc)]
use crate::{Beat, BeatDuration};
use crate::{SampleRate, Samples, Seconds, Unit};

/// A length in frames that may include a fraction, such as a delay time that falls between two
/// samples.
///
/// It is never negative: [`new`](SampleSpan::new) returns `None` for NaN, an infinity and a
/// negative value, and so does `TryFrom<f64>`; [`clamped`](SampleSpan::clamped) limits the value
/// instead. Use [`Samples`] for a whole number of frames, and [`SamplePosition`] for a place in a
/// buffer. A `SampleSpan` is the distance between two positions, as [`BeatDuration`] is between
/// two [`Beat`]s.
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
/// use tutti_units::{SamplePosition, SampleRate, SampleSpan, Seconds};
///
/// let rate = SampleRate::HZ_48000;
/// let delay = SampleSpan::from_seconds(Seconds::new(0.25), rate).unwrap();
/// assert_eq!(delay.get(), 12_000.0);
/// assert_eq!(SamplePosition::new(20_000.0) - delay, SamplePosition::new(8_000.0));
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

/// A place in an audio buffer, counted in frames from its start.
///
/// It can be fractional, which lets an interpolating reader (a delay line or a sample player)
/// read between two samples. `SamplePosition + SampleSpan` and `SamplePosition - SampleSpan` give
/// a position, and [`checked_span_since`](SamplePosition::checked_span_since) gives the span
/// between two positions.
///
/// # Arithmetic
///
/// `SamplePosition + Samples` is not implemented, because a whole number of frames and a
/// fractional position would have to be rounded somewhere, and an operator has nowhere to
/// say where. Use [`advanced_by`](SamplePosition::advanced_by), which keeps the fraction, and
/// convert back with [`to_samples_floor`](SamplePosition::to_samples_floor) or
/// [`to_samples_ceil`](SamplePosition::to_samples_ceil).
///
/// # Examples
///
/// ```
/// use tutti_units::{SamplePosition, Samples};
///
/// let position = SamplePosition::new(10.25).advanced_by(Samples::new(5));
/// assert_eq!(position, SamplePosition::new(15.25));
/// assert_eq!(position.to_samples_floor(), Samples::new(15));
/// assert_eq!(position.to_samples_ceil(), Samples::new(16));
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(Default, Ordered, Bounded, Additive, Scalable, Atomic)]
pub struct SamplePosition(f64);
// The pairing with `SampleSpan`: a position moved by a span is a position, and the span between
// two positions is `checked_span_since`. There is no `pos - pos -> SampleSpan` operator: a later
// position minus an earlier one is a span, the reverse is not, and an operator cannot refuse.
impl core::ops::Add<SampleSpan> for SamplePosition {
    type Output = SamplePosition;
    #[inline]
    fn add(self, rhs: SampleSpan) -> SamplePosition {
        SamplePosition::new(self.get() + rhs.get())
    }
}

impl core::ops::Sub<SampleSpan> for SamplePosition {
    type Output = SamplePosition;
    #[inline]
    fn sub(self, rhs: SampleSpan) -> SamplePosition {
        SamplePosition::new(self.get() - rhs.get())
    }
}

impl core::ops::AddAssign<SampleSpan> for SamplePosition {
    #[inline]
    fn add_assign(&mut self, rhs: SampleSpan) {
        *self = SamplePosition::new(self.get() + rhs.get());
    }
}

impl core::ops::SubAssign<SampleSpan> for SamplePosition {
    #[inline]
    fn sub_assign(&mut self, rhs: SampleSpan) {
        *self = SamplePosition::new(self.get() - rhs.get());
    }
}

impl SamplePosition {
    /// Returns how far this position is after `earlier`, or `None` if `earlier` is later or
    /// either is NaN.
    #[inline]
    #[must_use]
    pub fn checked_span_since(self, earlier: SamplePosition) -> Option<SampleSpan> {
        SampleSpan::new(self.get() - earlier.get())
    }
}

impl SamplePosition {
    /// Returns this position rounded down to a whole frame.
    #[inline]
    #[must_use]
    pub fn floor(self) -> SamplePosition {
        SamplePosition(libm::floor(self.0))
    }

    /// Returns the fractional part of the position, in `[0, 1)` for every finite position; NaN
    /// and the infinities give NaN.
    ///
    /// A position just below a whole frame (`-1e-20`) gives the largest value below 1.0 and
    /// not 1.0, as [`Beat::fract`] does.
    #[inline]
    #[must_use]
    pub fn fract(self) -> f64 {
        let f = self.0 - libm::floor(self.0);
        if f >= 1.0 { 1.0_f64.next_down() } else { f }
    }

    /// Returns this position moved on by `frames` frames. The fraction of the position is kept.
    #[inline]
    #[must_use]
    pub fn advanced_by(self, frames: Samples) -> SamplePosition {
        SamplePosition::new(self.0 + frames.get() as f64)
    }

    /// Returns the number of whole frames before this position, rounded down. A negative
    /// position gives zero.
    #[inline]
    #[must_use]
    pub fn to_samples_floor(self) -> Samples {
        Samples::new(libm::floor(self.0).max(0.0) as usize)
    }

    /// Returns the number of whole frames needed to reach this position, rounded up. A negative
    /// position gives zero.
    ///
    /// Use it to size a buffer that must hold everything up to this position, including the
    /// frame that the position falls inside.
    #[inline]
    #[must_use]
    pub fn to_samples_ceil(self) -> Samples {
        Samples::new(libm::ceil(self.0).max(0.0) as usize)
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
        // `as` saturates at the `u64` range and maps NaN to 0.
        let moved = libm::round(counts.abs()) as u64;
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
