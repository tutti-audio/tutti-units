//! Positions and spans in frames: `SampleSpan`, `SamplePosition` and `ReadPosition`.

#[cfg(doc)]
use crate::{Beat, BeatDuration};
use crate::{SampleRate, Samples, Seconds, Unit};

/// A non-integer length in frames: a delay time, a delay line's length, an
/// all-pass's delay.
///
/// Distinct from [`Samples`], an integer count of frames, and from
/// [`SamplePosition`], an absolute offset: a span is how far apart two
/// positions are, as [`BeatDuration`] is to [`Beat`]. It stays in frames
/// because the read interpolates between two of them, and `f64`-backed like
/// [`SamplePosition`] and [`Seconds`], so a span survives being added to a
/// position far into a long buffer.
///
/// **Range-checked**, within `0..=f64::MAX`: [`new`](Self::new) refuses NaN, the
/// infinities and anything below zero, and so do `TryFrom<f64>` and serde; a
/// negative zero is held as zero. [`clamped`](Self::clamped)
/// is the one saturating constructor; [`Unit::from_raw`] is it too, since a
/// parameter cell holds any float.
///
/// ```
/// use tutti_units::{SamplePosition, SampleRate, SampleSpan, Seconds};
///
/// let rate = SampleRate::new(48_000.0).unwrap();
/// let delay = SampleSpan::from_seconds(Seconds::new(0.25), rate).unwrap();
/// assert_eq!(delay.get(), 12_000.0);
/// assert_eq!(SamplePosition::new(20_000.0) - delay, SamplePosition::new(8_000.0));
/// assert_eq!(SampleSpan::new(-1.0), None);
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(range(error = TryFromSampleSpanError, min = 0.0, max = f64::MAX, neutral = 0.0), Atomic)]
pub struct SampleSpan(f64);

// NOT `Sub`, `Neg`, `Mul<f64>`, `Div<f64>`: each can leave the range. The
// replacements are `checked_sub`, `saturating_sub` and `scaled`.
impl SampleSpan {
    /// The span of a whole number of frames, exact up to 2^53 frames.
    #[inline]
    #[must_use]
    pub const fn from_samples(frames: Samples) -> SampleSpan {
        SampleSpan(frames.get() as f64)
    }

    /// The frames `time` occupies at `rate`, kept fractional; the inverse of
    /// [`to_seconds`](Self::to_seconds).
    ///
    /// `None` for a negative or NaN time, and for a product past `f64::MAX`.
    #[inline]
    #[must_use]
    pub fn from_seconds(time: Seconds, rate: SampleRate) -> Option<SampleSpan> {
        SampleSpan::new(time.get() * rate.get())
    }

    /// The time this span takes at `rate`.
    #[inline]
    #[must_use]
    pub fn to_seconds(self, rate: SampleRate) -> Seconds {
        Seconds::new(self.get() / rate.get())
    }

    /// Whole frames within the span, rounded **down**: the integer index an
    /// interpolating read starts from. Saturates past `usize::MAX`.
    #[inline]
    #[must_use]
    pub fn to_samples_floor(self) -> Samples {
        Samples::new(libm::floor(self.0) as usize)
    }

    /// Whole frames that hold the span, rounded **up**: the size of a buffer
    /// that holds a delay of this length. Saturates past `usize::MAX`.
    #[inline]
    #[must_use]
    pub fn to_samples_ceil(self) -> Samples {
        Samples::new(libm::ceil(self.0) as usize)
    }

    /// The interpolation fraction between [`to_samples_floor`](Self::to_samples_floor)
    /// and the next frame, in `[0, 1)`.
    #[inline]
    #[must_use]
    pub fn fract(self) -> f64 {
        self.0 - libm::floor(self.0)
    }

    /// `self - rhs`, or `None` when `rhs` is longer.
    #[inline]
    #[must_use]
    pub fn checked_sub(self, rhs: SampleSpan) -> Option<SampleSpan> {
        SampleSpan::new(self.0 - rhs.0)
    }

    /// `self - rhs`, [`NEUTRAL`](Self::NEUTRAL) when `rhs` is longer.
    #[inline]
    #[must_use]
    pub fn saturating_sub(self, rhs: SampleSpan) -> SampleSpan {
        SampleSpan::clamped(self.0 - rhs.0)
    }

    /// This span times `factor`, or `None` when `factor` is negative or NaN, or
    /// the product leaves the range. A modulated delay time is its centre
    /// scaled by a non-negative factor.
    #[inline]
    #[must_use]
    pub fn scaled(self, factor: f64) -> Option<SampleSpan> {
        SampleSpan::new(self.0 * factor)
    }
}

/// Spans sum, saturating at `f64::MAX` so the sum stays in range.
impl core::ops::Add for SampleSpan {
    type Output = SampleSpan;
    #[inline]
    fn add(self, rhs: SampleSpan) -> SampleSpan {
        SampleSpan::clamped(self.0 + rhs.0)
    }
}

impl core::ops::AddAssign for SampleSpan {
    #[inline]
    fn add_assign(&mut self, rhs: SampleSpan) {
        *self = *self + rhs;
    }
}

/// The span of several, from zero.
impl core::iter::Sum for SampleSpan {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(SampleSpan::NEUTRAL, |a, b| a + b)
    }
}

/// How many times one span holds another, a bare number. A zero divisor gives
/// infinity, or NaN for `0 / 0`.
impl core::ops::Div for SampleSpan {
    type Output = f64;
    #[inline]
    fn div(self, rhs: SampleSpan) -> f64 {
        self.0 / rhs.0
    }
}

/// Absolute position within a wave, measured in samples.
///
/// Fractional positions are allowed so interpolating readers can address
/// between two integer sample indices. `f64`-backed because sample offsets
/// into long buffers routinely exceed `f32`'s integer-precision range and
/// the fractional part must survive sample-accurate arithmetic.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(Default, Ordered, Bounded, Additive, Scalable, Atomic)]
pub struct SamplePosition(f64);
// Self-closed rather than paired with a duration type: `Samples`
// is the frame-count vocabulary but is `usize`-backed, and
// `SamplePosition` is deliberately fractional so interpolating readers can
// address between integer indices — a `Sub` returning `Samples` would silently
// truncate.
//
// The omission ships with its replacements, per the rule: `advanced_by` is
// `pos + Samples` (exact — the fraction survives), and `to_samples_floor` /
// `to_samples_ceil` are the conversions back, named for their rounding the way
// `Seconds::to_samples*` is. An operator could not carry that choice; that is
// why this is three methods rather than an `impl Add`.

// The affine pairing with `SamplePosition`: a position moved by a span is a
// position, and the span between two positions is `checked_span_since`. There is no
// `pos - pos -> SampleSpan` operator: a later position minus an earlier one is
// a span, the reverse is not, and an operator cannot refuse.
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
    /// The span from `earlier` to this position, or `None` when `earlier` is
    /// the later of the two (or either is NaN): the delay between a read and a
    /// write position.
    #[inline]
    #[must_use]
    pub fn checked_span_since(self, earlier: SamplePosition) -> Option<SampleSpan> {
        SampleSpan::new(self.get() - earlier.get())
    }
}

impl SamplePosition {
    /// The integer sample index this position falls in.
    #[inline]
    #[must_use]
    pub fn floor(self) -> SamplePosition {
        SamplePosition(libm::floor(self.0))
    }

    /// The interpolation fraction between this index and the next, in `[0, 1)`
    /// for every finite position; NaN and the infinities give NaN.
    ///
    /// A position a hair under a whole index (`-1e-20`) gives the largest value
    /// under 1 rather than 1, as [`Beat::fract`] does.
    #[inline]
    #[must_use]
    pub fn fract(self) -> f64 {
        let f = self.0 - libm::floor(self.0);
        if f >= 1.0 { 1.0_f64.next_down() } else { f }
    }

    /// This position advanced by a frame count.
    ///
    /// The named replacement for `SamplePosition + Samples`, which the omission
    /// note above forbids: `Samples` is `usize` and this is fractional, so an
    /// affine pairing would have to round *somewhere*, and an operator has
    /// nowhere to put the choice. A method does — advancing is exact (the
    /// fractional part survives), and the caller picks the rounding only when it
    /// converts back, with [`to_samples_floor`](Self::to_samples_floor) or
    /// [`to_samples_ceil`](Self::to_samples_ceil).
    ///
    /// For example, a preload window: "keep `window` frames resident starting
    /// from `entry`" is `entry.advanced_by(window)`, keeping the fraction that
    /// rounding each side first would lose.
    #[inline]
    #[must_use]
    pub fn advanced_by(self, frames: Samples) -> SamplePosition {
        SamplePosition::new(self.0 + frames.get() as f64)
    }

    /// Whole frames fully elapsed before this position — rounds **down**.
    ///
    /// The *counting* form, mirroring [`Seconds::to_samples_floor`]. "How many
    /// complete frames are behind this cursor."
    ///
    /// Saturates at zero: a negative position has no frames behind it, and
    /// `as usize` on a negative `f64` is 0 in Rust but by saturation rather than
    /// by intent — stating it here means a caller cannot read the cast and
    /// wonder.
    #[inline]
    #[must_use]
    pub fn to_samples_floor(self) -> Samples {
        Samples::new(libm::floor(self.0).max(0.0) as usize)
    }

    /// Whole frames needed to *contain* this position — rounds **up**.
    ///
    /// The *allocation* form, mirroring [`Seconds::to_samples_ceil`]. A buffer
    /// sized to hold everything up to a fractional position must include the
    /// frame that position falls inside, so rounding down under-allocates for
    /// every non-integer input.
    ///
    /// This is the one a preload window wants: the window ends mid-frame, and
    /// that frame has to be resident or the reader interpolates against data it
    /// does not have.
    #[inline]
    #[must_use]
    pub fn to_samples_ceil(self) -> Samples {
        Samples::new(libm::ceil(self.0).max(0.0) as usize)
    }
}

/// A read position in frames: a `u64` Q32.32 count, whole frames in the high 32 bits and the
/// fraction in the low 32.
///
/// A delay's or a resampler's read head is a position, never a float: a float holds a frame
/// count to its own precision, so an `f32` at 10 s and 192 kHz (1.92 million frames) has
/// steps of 1/8 frame and none at all past 2^23, and a modulated read snaps. This one holds
/// every count to `2^-32` frame up to its range of `2^32` frames (6.2 hours at 192 kHz, far
/// past a delay's longest line). Past the range a position saturates at [`MAX`](Self::MAX),
/// and so does every operation on it, so a position never wraps.
///
/// A [`SampleSpan`] or a [`Seconds`] at a rate is a setting; [`from_time`](Self::from_time),
/// [`from_span`](Self::from_span) and [`from_frames`](Self::from_frames) turn one into a
/// position once, and a read loop takes a position as a whole frame ([`frames`](Self::frames))
/// and a fraction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct ReadPosition(u64);

impl ReadPosition {
    /// The bits of the fraction.
    pub const FRACTION_BITS: u32 = 32;
    /// The counts in one frame, `2^FRACTION_BITS`: the one scale between a position's count
    /// and a frame count held as a float.
    pub const COUNTS_PER_FRAME: f64 = (1_u64 << Self::FRACTION_BITS) as f64;
    /// No frames back.
    pub const ZERO: ReadPosition = ReadPosition(0);
    /// The last position, just under `2^32` frames: where every operation saturates.
    pub const MAX: ReadPosition = ReadPosition(u64::MAX);

    /// The position `count` times `2^-32` frames on.
    #[inline]
    #[must_use]
    pub const fn new(count: u64) -> ReadPosition {
        ReadPosition(count)
    }

    /// The position as a count of `2^-32` frames.
    #[inline]
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }

    /// A whole number of frames, saturating at [`MAX`](Self::MAX).
    #[inline]
    #[must_use]
    pub const fn from_frames(frames: Samples) -> ReadPosition {
        let n = frames.get() as u64;
        if n > u32::MAX as u64 {
            ReadPosition::MAX
        } else {
            ReadPosition(n << Self::FRACTION_BITS)
        }
    }

    /// The frames `time` occupies at `rate`, rounded to the nearest `2^-32` frame (the
    /// product is one `f64` multiply, within `2^-53` of itself). NaN and a negative time are
    /// [`ZERO`](Self::ZERO); a time past the range is [`MAX`](Self::MAX).
    #[inline]
    #[must_use]
    pub fn from_time(time: Seconds, rate: SampleRate) -> ReadPosition {
        // Scaling by 2^32 is exact; `as` saturates at both ends and maps NaN to 0.
        ReadPosition((time.get() * rate.get() * Self::COUNTS_PER_FRAME + 0.5) as u64)
    }

    /// The position of `span` frames, rounded to the nearest `2^-32` frame and saturating at
    /// [`MAX`](Self::MAX): [`from_time`](Self::from_time) for a span already in frames.
    #[inline]
    #[must_use]
    pub fn from_span(span: SampleSpan) -> ReadPosition {
        ReadPosition((span.get() * Self::COUNTS_PER_FRAME + 0.5) as u64)
    }

    /// The position as a span of frames, exact to `f64` (a position has 64 bits and the
    /// span 53, so it rounds a position past `2^21` frames).
    #[inline]
    #[must_use]
    pub fn span(self) -> SampleSpan {
        SampleSpan::clamped(self.0 as f64 / Self::COUNTS_PER_FRAME)
    }

    /// The whole frames: the position truncated.
    #[inline]
    #[must_use]
    pub const fn frames(self) -> Samples {
        Samples::new((self.0 >> Self::FRACTION_BITS) as usize)
    }

    /// The position `frames` frames nearer the start, [`ZERO`](Self::ZERO) at most.
    #[inline]
    #[must_use]
    pub const fn saturating_sub(self, frames: Samples) -> ReadPosition {
        ReadPosition(self.0.saturating_sub(ReadPosition::from_frames(frames).0))
    }

    /// This position moved on by `n` steps of `step` (a per-frame advance), in exact integer counts: `n` steps land where `n`
    /// single advances would, with no drift. Saturates at [`MAX`](Self::MAX), as
    /// every operation on a position does.
    #[inline]
    #[must_use]
    pub const fn saturating_add(self, step: ReadPosition, n: Samples) -> ReadPosition {
        ReadPosition(self.0.saturating_add(step.0.saturating_mul(n.get() as u64)))
    }
}

#[cfg(test)]
mod tests;
