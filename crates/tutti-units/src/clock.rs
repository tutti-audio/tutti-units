//! [`Frame`], [`FrameOffset`] and [`Samples`].

use core::ops::{Add, AddAssign};

#[cfg(doc)]
use crate::Seconds;
use crate::Unit;

/// A position in an audio stream, counted in frames from its start.
///
/// A `Frame` is a position and [`Samples`] is a count of frames, so they do not have the same
/// operators. It is a `u64`, which does not wrap in practice: a `usize` count would wrap after
/// about a day at 48 kHz on a 32-bit target.
///
/// # Arithmetic
///
/// Adding a [`Samples`] to a `Frame` gives the later `Frame`, stopping at `u64::MAX` instead of
/// wrapping. Two `Frame`s cannot be added, `-` is not implemented, and neither is `+` or `*`
/// with a bare number; use [`checked_samples_since`](Frame::checked_samples_since) to find how
/// many frames lie between two `Frame`s.
///
/// # Examples
///
/// Two positions do not add, and do not subtract with `-`:
///
/// ```compile_fail
/// use tutti_units::Frame;
/// let _ = Frame::new(10) + Frame::new(20);
/// ```
///
/// ```compile_fail
/// use tutti_units::Frame;
/// let _ = Frame::new(20) - Frame::new(10);
/// ```
///
/// A bare integer is not a frame count either, and a position does not scale:
///
/// ```compile_fail
/// use tutti_units::Frame;
/// let _ = Frame::new(10) + 5u64;
/// ```
///
/// ```compile_fail
/// use tutti_units::Frame;
/// let _ = Frame::new(10) * 2;
/// ```
///
/// What does compile says what it means:
///
/// ```
/// use tutti_units::{Frame, Samples};
/// let start = Frame::new(48_000);
/// let later = start + Samples::new(512);
/// assert_eq!(later.checked_samples_since(start), Some(Samples::new(512)));
/// assert_eq!(start.checked_samples_since(later), None); // not a count: it is in the past
/// ```
#[repr(transparent)]
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Unit, bytemuck::Zeroable,
)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct Frame(u64);

impl Frame {
    /// The first frame the clock renders.
    pub const ZERO: Frame = Frame::new(0);

    /// Creates a `Frame` from a frame number.
    #[inline]
    #[must_use]
    pub const fn new(v: u64) -> Self {
        Self(v)
    }

    /// Returns the frame number.
    #[inline]
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }

    /// Returns the frame at the same point in time when the sample rate is `ratio` times what
    /// it was, rounded to the nearest frame (halves round away from zero).
    ///
    /// Use it when the sample rate of a stream changes. The arithmetic is in `f64`, which
    /// holds a frame number exactly up to 2^53 (about 5,900 years at 48 kHz).
    ///
    /// ```
    /// use tutti_units::Frame;
    /// assert_eq!(Frame::new(256).scaled(44_100.0 / 48_000.0), Frame::new(235));
    /// ```
    #[inline]
    #[must_use]
    pub fn scaled(self, ratio: f64) -> Frame {
        Frame::nearest(self.0 as f64 * ratio)
    }

    /// Returns the frame nearest to a fractional `position`, rounding halves away from zero.
    ///
    /// A negative or NaN `position` gives [`Frame::ZERO`], and a position too large for a
    /// `u64` gives the largest frame.
    ///
    /// ```
    /// use tutti_units::Frame;
    /// assert_eq!(Frame::nearest(2.5), Frame::new(3));
    /// assert_eq!(Frame::nearest(2.49), Frame::new(2));
    /// assert_eq!(Frame::nearest(-3.0), Frame::ZERO);
    /// ```
    #[inline]
    #[must_use]
    pub fn nearest(position: f64) -> Frame {
        Frame::new(libm::round(position) as u64)
    }

    /// Returns the frame at the same point in time at the sample rate `to`, where this frame
    /// was counted at the rate `from`: [`scaled`](Self::scaled) by `to / from`.
    ///
    /// ```
    /// use tutti_units::{Frame, SampleRate};
    /// let (cd, dat) = (SampleRate::HZ_44100, SampleRate::HZ_48000);
    /// assert_eq!(Frame::new(44_100).rescaled(cd, dat), Frame::new(48_000));
    /// // 7 frames at 44.1 kHz are 7.619 at 48 kHz: the nearest is 8.
    /// assert_eq!(Frame::new(7).rescaled(cd, dat), Frame::new(8));
    /// // 5 are 5.442: the nearest is 5.
    /// assert_eq!(Frame::new(5).rescaled(cd, dat), Frame::new(5));
    /// ```
    #[inline]
    #[must_use]
    pub fn rescaled(self, from: crate::SampleRate, to: crate::SampleRate) -> Frame {
        self.scaled(to.get() / from.get())
    }

    /// Returns the time of this frame, counted from frame 0 at `rate`.
    ///
    /// ```
    /// use tutti_units::{Frame, SampleRate, Seconds};
    /// assert_eq!(Frame::new(24_000).to_seconds(SampleRate::HZ_48000), Seconds::new(0.5));
    /// ```
    #[inline]
    #[must_use]
    pub fn to_seconds(self, rate: crate::SampleRate) -> crate::Seconds {
        crate::Seconds::new(self.0 as f64 / rate.get())
    }

    /// Returns the frame `offset` frames from this one, or `None` if it falls before frame 0 or
    /// past `u64::MAX`.
    #[inline]
    #[must_use]
    pub const fn checked_add_offset(self, offset: FrameOffset) -> Option<Frame> {
        match self.0.checked_add_signed(offset.get()) {
            Some(v) => Some(Frame(v)),
            None => None,
        }
    }

    /// Returns `self - earlier` as a signed distance (negative if `earlier` is later), or `None`
    /// if it does not fit a [`FrameOffset`].
    #[inline]
    #[must_use]
    pub const fn checked_offset_since(self, earlier: Frame) -> Option<FrameOffset> {
        let (a, b) = (self.0 as i128, earlier.0 as i128);
        let d = a - b;
        if d < i64::MIN as i128 || d > i64::MAX as i128 {
            None
        } else {
            Some(FrameOffset(d as i64))
        }
    }

    /// Returns how many frames `earlier` is before `self`, or `None` if `earlier` is later or
    /// the distance does not fit a [`Samples`] on this target.
    ///
    /// This is the replacement for `Frame - Frame`, which is not implemented: an unsigned
    /// subtraction either wraps or stops at zero, and both hide the mistake of an order that
    /// is the wrong way round.
    #[inline]
    pub fn checked_samples_since(self, earlier: Frame) -> Option<Samples> {
        let d = self.0.checked_sub(earlier.0)?;
        usize::try_from(d).ok().map(Samples::new)
    }
}

/// Returns the `Frame` that is `rhs` frames later, stopping at `u64::MAX` instead of wrapping.
impl Add<Samples> for Frame {
    type Output = Frame;
    #[inline]
    fn add(self, rhs: Samples) -> Frame {
        // `usize` fits in `u64` on every target Rust supports; the fallback
        // is the saturation the operator promises anyway.
        Frame(
            self.0
                .saturating_add(u64::try_from(rhs.get()).unwrap_or(u64::MAX)),
        )
    }
}

/// Moves the `Frame` `rhs` frames later, stopping at `u64::MAX` instead of wrapping.
impl AddAssign<Samples> for Frame {
    #[inline]
    fn add_assign(&mut self, rhs: Samples) {
        *self = *self + rhs;
    }
}

/// A signed distance in frames: how far a [`Frame`] lies before (negative) or after (positive)
/// another, or an offset of an event from the start of its block.
///
/// It is an `i64`, so it holds every [`Frame`] up to `i64::MAX` and the distance between two of
/// them. [`Frame`] is a position and cannot be negative, and [`Samples`] is a count and cannot
/// be either: a distance that may go back in time is this type.
///
/// # Arithmetic
///
/// Adding a [`Samples`] or another `FrameOffset` stops at `i64::MAX` instead of wrapping. There
/// is no `-`: use [`checked_sub`](FrameOffset::checked_sub). Convert with `TryFrom`, which is
/// exact: a [`Frame`] past `i64::MAX` and a negative offset do not convert.
///
/// # Examples
///
/// ```
/// use tutti_units::{Frame, FrameOffset, Samples};
///
/// let back = Frame::new(100).checked_offset_since(Frame::new(250)).unwrap();
/// assert_eq!(back, FrameOffset::new(-150));
/// assert_eq!(Frame::new(250).checked_add_offset(back), Some(Frame::new(100)));
/// assert_eq!(back + Samples::new(200), FrameOffset::new(50));
/// assert_eq!(Frame::try_from(FrameOffset::new(7)), Ok(Frame::new(7)));
/// assert!(Frame::try_from(back).is_err());
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, bytemuck::Zeroable)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct FrameOffset(i64);

impl FrameOffset {
    /// No distance.
    pub const ZERO: FrameOffset = FrameOffset(0);

    /// Creates an offset of `frames` frames, negative for a distance back in time.
    #[inline]
    #[must_use]
    pub const fn new(frames: i64) -> Self {
        Self(frames)
    }

    /// Returns the number of frames.
    #[inline]
    #[must_use]
    pub const fn get(self) -> i64 {
        self.0
    }

    /// Returns `self - rhs`, or `None` if the result does not fit an `i64`.
    #[inline]
    #[must_use]
    pub const fn checked_sub(self, rhs: FrameOffset) -> Option<FrameOffset> {
        match self.0.checked_sub(rhs.0) {
            Some(v) => Some(FrameOffset(v)),
            None => None,
        }
    }

    /// Returns the time this offset spans at `rate`, negative for a distance back in time.
    ///
    /// ```
    /// use tutti_units::{FrameOffset, SampleRate, Seconds};
    /// assert_eq!(FrameOffset::new(-48_000).to_seconds(SampleRate::HZ_48000), Seconds::new(-1.0));
    /// ```
    #[inline]
    #[must_use]
    pub fn to_seconds(self, rate: crate::SampleRate) -> crate::Seconds {
        crate::Seconds::new(self.0 as f64 / rate.get())
    }
}

/// Adds two offsets, stopping at `i64::MAX` or `i64::MIN` instead of wrapping.
impl Add for FrameOffset {
    type Output = FrameOffset;
    #[inline]
    fn add(self, rhs: FrameOffset) -> FrameOffset {
        FrameOffset(self.0.saturating_add(rhs.0))
    }
}

/// Moves the offset `rhs` frames later, stopping at `i64::MAX` instead of wrapping.
impl Add<Samples> for FrameOffset {
    type Output = FrameOffset;
    #[inline]
    fn add(self, rhs: Samples) -> FrameOffset {
        FrameOffset(
            self.0
                .saturating_add(i64::try_from(rhs.get()).unwrap_or(i64::MAX)),
        )
    }
}

/// A [`Frame`] past `i64::MAX` has no [`FrameOffset`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("frame {0:?} is past the largest frame offset, i64::MAX")]
pub struct FrameTooLate(pub Frame);

/// A negative [`FrameOffset`] has no [`Frame`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("a frame offset of {} is before frame 0", .0.get())]
pub struct NegativeOffset(pub FrameOffset);

/// Converts a position to the offset from frame 0, exactly.
impl TryFrom<Frame> for FrameOffset {
    type Error = FrameTooLate;
    #[inline]
    fn try_from(frame: Frame) -> Result<Self, FrameTooLate> {
        i64::try_from(frame.get())
            .map(FrameOffset)
            .map_err(|_| FrameTooLate(frame))
    }
}

/// Converts an offset from frame 0 to the position, exactly.
impl TryFrom<FrameOffset> for Frame {
    type Error = NegativeOffset;
    #[inline]
    fn try_from(offset: FrameOffset) -> Result<Self, NegativeOffset> {
        u64::try_from(offset.get())
            .map(Frame)
            .map_err(|_| NegativeOffset(offset))
    }
}

/// A number of audio frames, such as a latency, a delay length or a block size.
///
/// One frame holds one value for every channel, so `Samples` is not a count of interleaved
/// values. It is a count, not a position: for a position in a stream see [`Frame`], and for a
/// position in a buffer that may be fractional see [`ReadPosition`](crate::ReadPosition).
/// `Samples` does not implement [`Unit`]: it is an integer, so it is not
/// automated like a float quantity.
///
/// # Arithmetic
///
/// `+` stops at `usize::MAX` instead of wrapping, and `*` and `/` take a `usize`. Three
/// operations are not implemented, each shown by a `compile_fail` example below.
///
/// `Samples - Samples`: an unsigned count has no safe `-`, because wrapping gives a huge count
/// and stopping at zero hides the mistake of an order that is the wrong way round. Use
/// [`saturating_sub`](Samples::saturating_sub) or [`checked_sub`](Samples::checked_sub) instead.
///
/// ```compile_fail,E0369
/// use tutti_units::Samples;
/// let _ = Samples::new(512) - Samples::new(32);
/// ```
///
/// `Samples * Samples`: frames squared is not a quantity.
///
/// ```compile_fail,E0308
/// use tutti_units::Samples;
/// let _ = Samples::new(512) * Samples::new(2);
/// ```
///
/// `Samples + usize`: a bare number could be a count, an index or a channel number; write
/// `Samples::new(n)`.
///
/// ```compile_fail,E0308
/// use tutti_units::Samples;
/// let _ = Samples::new(512) + 32usize;
/// ```
///
#[repr(transparent)]
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Unit, bytemuck::Zeroable,
)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
#[unit(Counted, Saturating)]
pub struct Samples(usize);

// Written out, not derived with `Atomic`, so that the `metrics` feature can gate it.
/// Stores the count as one 64-bit word. A word above `usize::MAX` is read back as `usize::MAX`.
#[cfg(feature = "metrics")]
#[cfg_attr(docsrs, doc(cfg(feature = "metrics")))]
impl tutti_rt_metrics::Count for Samples {
    type Words = [u64; 1];
    #[inline]
    fn to_words(self) -> [u64; 1] {
        [self.0 as u64]
    }
    #[inline]
    fn from_words([count]: [u64; 1]) -> Self {
        Samples::saturating_from(count)
    }
}

impl Samples {
    /// Returns `frames` frames, or `usize::MAX` frames where `frames` is more than a `usize`
    /// holds, which takes a target whose `usize` is narrower than 64 bits.
    ///
    /// ```
    /// use tutti_units::Samples;
    /// assert_eq!(Samples::saturating_from(512), Samples::new(512));
    /// assert_eq!(Samples::saturating_from(u64::MAX), Samples::new(usize::MAX));
    /// ```
    #[inline]
    #[must_use]
    pub const fn saturating_from(frames: u64) -> Samples {
        if frames > usize::MAX as u64 {
            Samples(usize::MAX)
        } else {
            Samples(frames as usize)
        }
    }

    /// Returns `self - taken`, or zero if `taken` is larger.
    ///
    /// ```
    /// use tutti_units::Samples;
    /// assert_eq!(Samples::new(512).saturating_sub(Samples::new(32)), Samples::new(480));
    /// assert_eq!(Samples::new(5).saturating_sub(Samples::new(8)), Samples::ZERO);
    /// ```
    #[inline]
    #[must_use]
    pub const fn saturating_sub(self, taken: Samples) -> Samples {
        Samples(self.0.saturating_sub(taken.0))
    }

    /// Returns `self - rhs`, or `None` if `rhs` is larger.
    ///
    /// ```
    /// use tutti_units::Samples;
    /// assert_eq!(Samples::new(8).checked_sub(Samples::new(5)), Some(Samples::new(3)));
    /// assert_eq!(Samples::new(5).checked_sub(Samples::new(8)), None);
    /// ```
    #[inline]
    #[must_use]
    pub const fn checked_sub(self, rhs: Samples) -> Option<Samples> {
        match self.0.checked_sub(rhs.0) {
            Some(v) => Some(Samples(v)),
            None => None,
        }
    }

    /// Returns `true` if this is zero frames.
    ///
    /// ```
    /// use tutti_units::Samples;
    /// assert!(Samples::ZERO.is_zero());
    /// assert!(!Samples::new(1).is_zero());
    /// ```
    #[inline]
    #[must_use]
    pub const fn is_zero(self) -> bool {
        self.0 == 0
    }

    /// Returns the length of time these frames last at `rate`.
    ///
    /// This is the inverse of [`Seconds::to_samples`](crate::Seconds::to_samples), which must
    /// round to a whole number of frames. `to_seconds` has no rounding: the result is exact to
    /// `f64` precision, so an hour at 48 kHz is resolved to well under a nanosecond.
    ///
    /// ```
    /// use tutti_units::{SampleRate, Samples, Seconds};
    /// assert_eq!(Samples::new(24_000).to_seconds(SampleRate::HZ_48000), Seconds::new(0.5));
    /// ```
    #[inline]
    pub fn to_seconds(self, rate: crate::SampleRate) -> crate::Seconds {
        crate::Seconds::new(self.0 as f64 / rate.get())
    }
}

// A `u32` count fits a `usize` on every target the crate builds for; `Latency::MAX` relies on
// it too.
const _: () = assert!(usize::BITS >= u32::BITS);

/// A count of `frames` frames, as plugin and device interfaces give it (a CLAP or Audio Unit
/// frame count is a `u32`). Exact: a `usize` is at least 32 bits wide on every target the crate
/// builds for. The other way is `u32::try_from(samples.get())`, which refuses a count past
/// `u32::MAX`.
///
/// ```
/// use tutti_units::Samples;
///
/// assert_eq!(Samples::from(512u32), Samples::new(512));
/// assert_eq!(Samples::from(u32::MAX).get(), 4_294_967_295);
/// ```
impl From<u32> for Samples {
    #[inline]
    fn from(frames: u32) -> Samples {
        Samples(frames as usize)
    }
}

// `Counted` and `Saturating` give `ZERO`, `new`, `get` and the saturating `+`;
// scaling and dividing by truncating integer rules are written out below.
//
// Deliberately absent: `Sub`. See the ledger in the tests below.

/// Multiplies the number of frames by `k`, stopping at `usize::MAX` instead of overflowing.
impl core::ops::Mul<usize> for Samples {
    type Output = Self;
    #[inline]
    fn mul(self, k: usize) -> Self {
        Samples(self.0.saturating_mul(k))
    }
}

impl core::ops::MulAssign<usize> for Samples {
    #[inline]
    fn mul_assign(&mut self, k: usize) {
        *self = *self * k;
    }
}

/// Divides the number of frames by `k`, rounding down.
///
/// # Panics
///
/// Panics if `k` is zero.
impl core::ops::Div<usize> for Samples {
    type Output = Self;
    #[inline]
    fn div(self, k: usize) -> Self {
        Samples(self.0 / k)
    }
}

/// Divides the number of frames by `k`, rounding down.
///
/// # Panics
///
/// Panics if `k` is zero.
impl core::ops::DivAssign<usize> for Samples {
    #[inline]
    fn div_assign(&mut self, k: usize) {
        *self = *self / k;
    }
}

/// Returns how many times `rhs` fits in `self`, as a plain number.
///
/// # Panics
///
/// Panics if `rhs` is zero.
impl core::ops::Div for Samples {
    type Output = usize;
    #[inline]
    fn div(self, rhs: Self) -> usize {
        self.0 / rhs.0
    }
}

/// Returns the remainder of dividing by `rhs`, which wraps a position around a buffer of `rhs`
/// frames.
///
/// # Panics
///
/// Panics if `rhs` is zero.
impl core::ops::Rem for Samples {
    type Output = Self;
    #[inline]
    fn rem(self, rhs: Self) -> Self {
        Samples(self.0 % rhs.0)
    }
}

/// Replaces the number of frames with the remainder of dividing by `rhs`.
///
/// # Panics
///
/// Panics if `rhs` is zero.
impl core::ops::RemAssign for Samples {
    #[inline]
    fn rem_assign(&mut self, rhs: Self) {
        *self = *self % rhs;
    }
}

#[cfg(test)]
mod tests;
