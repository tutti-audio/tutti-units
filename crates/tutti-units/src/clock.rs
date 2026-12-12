//! [`Frame`] — an absolute position on a frame clock — and [`At`],
//! the "when" every scheduled command has to state.
//!
//! # Why a position type beside `Samples`
//!
//! [`Samples`] is a **count**: a latency, a ring length, a block length. A
//! frame on the timeline is a **position**, and the two have different
//! algebras, exactly as `Beat` and `BeatDuration` do: a position plus a count
//! is a position, the distance between two positions is a count, and two
//! positions do not add. Carrying both as bare integers is how an
//! off-by-a-block bug gets written — a block-relative offset handed to code
//! that wanted an absolute frame, or the reverse — and nothing notices until
//! a note lands one block late.
//!
//! `u64` rather than `usize`: `Samples` is `usize`, which on a 32-bit target
//! wraps after about a day at 48 kHz. A renderer left running is a position
//! that has to survive that.
//!
//! The block-relative half of the split (an *offset* into the current block,
//! valid only inside it) belongs to whatever owns the block; the only
//! conversion between the two goes through that block's environment.
//!
//! # Algebra
//!
//! - `Frame + Samples → Frame` ([`Add`]): advance a position.
//!   Saturating — the counter cannot overflow in practice, and wrapping a
//!   timeline position to zero would replay from the top.
//! - The distance between two frames is [`since`](Frame::since), a *checked*
//!   subtraction returning `Option<Samples>`: "how long ago" is only a count
//!   when it is not negative, and the caller has to say what a negative
//!   answer means.
//!
//! Omitted on purpose (the ledger is in the tests, and enforced by the
//! `compile_fail` examples on [`Frame`]):
//!
//! - `Frame + Frame` — two positions do not add.
//! - `Frame - Frame` — see [`since`](Frame::since).
//! - `Frame + u64` / `Frame + usize` — a bare operand could be a count, an
//!   offset or a channel; make the caller say `Samples::new(n)`.
//! - `Frame * k` — scaling a position depends on where zero is.
//!
//! [`Samples`] — a count of audio frames.
//!
//! An unassigned count, distinct from the float-backed *measure* units (`Hz`,
//! `Seconds`, `Beat`, `SamplePosition`, …). Those are
//! continuous quantities you interpolate and automate;
//! this is an integer you compare and add.
//!
//! Deliberately **not** implementing the [`Unit`](crate::Unit) marker trait: a
//! compensation delay is not an automatable DSP parameter and must not be
//! reachable as one. The practical difference shows up
//! in the derives: `Eq + Ord + Hash`, which counts need for map keys and
//! `max()`, and which the float units cannot have.
//!
//! Like every `#[derive(Unit)]` type it has no `From<usize>` and no `From<Samples> for
//! usize`: a bare count becomes frames with `new` and leaves with `get`,
//! named at the call site.

use core::ops::{Add, AddAssign};

#[cfg(doc)]
use crate::Seconds;
use crate::{Beat, Unit};

/// An absolute frame position on a frame clock: frames counted since it
/// started. See the module docs.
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
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Unit)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct Frame(u64);

impl Frame {
    /// The first frame the clock renders.
    pub const ZERO: Frame = Frame::new(0);

    /// Wraps a raw position already denominated in frames.
    #[inline]
    #[must_use]
    pub const fn new(v: u64) -> Self {
        Self(v)
    }

    /// Returns the raw position.
    #[inline]
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }

    /// The frame at the same wall-clock time at a rate `ratio` times this
    /// one's (`new / old`), to the nearest frame, half away from zero. What a
    /// renderer does to its clock when the sample rate changes; `f64`
    /// holds a frame exactly up to 2^53, about 5 900 years at 48 kHz.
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

    /// The frame nearest a fractional `position`, half away from zero:
    /// saturating, so a negative or NaN position is [`Frame::ZERO`]. A position
    /// that keeps its fraction as an order key, across a rate change, lands on
    /// the frame this rounds it to.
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

    /// The frame at the same wall-clock time at rate `to`, this one being a
    /// position at rate `from`: [`scaled`](Self::scaled) by `to / from`.
    ///
    /// ```
    /// use tutti_units::{Frame, SampleRate};
    /// let (cd, dat) = (SampleRate::new(44_100.0).unwrap(), SampleRate::new(48_000.0).unwrap());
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

    /// The time this frame is at, counted from frame 0 at `rate`.
    ///
    /// ```
    /// use tutti_units::{Frame, SampleRate, Seconds};
    /// assert_eq!(Frame::new(24_000).to_seconds(SampleRate::new(48_000.0).unwrap()), Seconds::new(0.5));
    /// ```
    #[inline]
    #[must_use]
    pub fn to_seconds(self, rate: crate::SampleRate) -> crate::Seconds {
        crate::Seconds::new(self.0 as f64 / rate.get())
    }

    /// Returns how many frames `earlier` is before `self`, or `None` when it is not
    /// before (it is later) or the distance does not fit a `Samples` on this
    /// target.
    ///
    /// The named replacement for `Frame - Frame`, which the module docs omit:
    /// an unsigned subtraction either wraps or saturates, and both hide the
    /// ordering bug that produced a negative distance.
    #[inline]
    pub fn checked_samples_since(self, earlier: Frame) -> Option<Samples> {
        let d = self.0.checked_sub(earlier.0)?;
        usize::try_from(d).ok().map(Samples::new)
    }
}

/// A position advanced by a count. Saturating: see the module docs.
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

impl AddAssign<Samples> for Frame {
    #[inline]
    fn add_assign(&mut self, rhs: Samples) {
        *self = *self + rhs;
    }
}

/// A position on a frame clock and the rate it was counted at: an instant
/// that stays the same instant when the rate changes.
///
/// A frame clock counts frames **at the current rate**, and a
/// change to another rate moves it to the same wall-clock time at the new
/// one ([`Frame::rescaled`]). A bare [`Frame`] read before such a change and
/// used after it names the wrong instant; a `Moment` carries the rate it was
/// read at, so whoever resolves it can rescale it.
///
/// ```
/// use tutti_units::{Frame, Moment, SampleRate, Samples};
/// let m = Moment::new(Frame::new(48_000), SampleRate::new(48_000.0).unwrap());
/// let later = m.saturating_add(Samples::new(480));
/// assert_eq!((later.frame(), later.rate()), (Frame::new(48_480), SampleRate::new(48_000.0).unwrap()));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Moment {
    frame: Frame,
    rate: crate::SampleRate,
}

impl Moment {
    /// `frame`, counted at `rate`.
    #[inline]
    #[must_use]
    pub const fn new(frame: Frame, rate: crate::SampleRate) -> Self {
        Self { frame, rate }
    }

    /// The frame, at [`rate`](Self::rate).
    #[inline]
    #[must_use]
    pub const fn frame(self) -> Frame {
        self.frame
    }

    /// The rate the frame was counted at.
    #[inline]
    #[must_use]
    pub const fn rate(self) -> crate::SampleRate {
        self.rate
    }

    /// `frames` later, at the same rate.
    #[inline]
    #[must_use]
    pub fn saturating_add(self, frames: Samples) -> Self {
        Self {
            frame: self.frame + frames,
            rate: self.rate,
        }
    }
}

/// When a scheduled command takes effect.
///
/// Every control-thread command that is meant to happen *during playback* —
/// a scheduled event or parameter ramp, and play / stop / seek on a
/// transport — states its time as one of these. There is
/// **no untimed overload**: "whenever the next block starts" is spelled
/// [`NextBlock`](At::NextBlock), a visible, greppable choice rather than a
/// default nobody chose.
///
/// A time already in the past when the command reaches the audio thread is
/// not dropped: it lands at the start of the next block and is counted as
/// late by whoever resolves it.
///
/// Not serialized: an `At` is the argument of a command in flight, resolved against the
/// transport when the command lands, so a stored one would name a moment of a run that is
/// over. A document holds the [`Frame`] or [`Beat`] inside.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum At {
    /// An absolute position on a frame clock.
    ///
    /// That clock counts frames at the **current** rate, and a change to
    /// another rate moves it to the same wall-clock time at the new one. It is
    /// not a count of frames rendered: a sender that counts those lands early
    /// or late after a rate change by what the rescale dropped. Read the clock
    /// where the renderer publishes it.
    Frame(Frame),
    /// A musical position, resolved against the transport snapshot of the
    /// block it falls in — so a tempo change before it moves it.
    Beat(Beat),
    /// The first frame of the next block the renderer renders.
    NextBlock,
}

impl From<Frame> for At {
    /// [`At::Frame`].
    fn from(frame: Frame) -> Self {
        Self::Frame(frame)
    }
}

// Serde `transparent`, which a count's derive list gives it: a `Samples` is `512`
// on the wire, not `[512]`, the same form as a bare `usize`, so two programs built
// at different versions still agree.
/// A count of audio frames: reported latency, compensation delay, ring length,
/// and every count of frames crossing an input or output.
///
/// "Samples" in the *sample-frame* sense — one tick of the clock, however many
/// channels wide — which is how `Seconds::to_samples` uses it. It is **never** a
/// count of interleaved samples; that quantity is a slice length, which a caller
/// derives from a frame count and a channel count.
///
/// Three operators are left out, each a `compile_fail` example:
///
/// `Samples - Samples`: an unsigned count has no safe `-`. A plain one wraps to
/// ~1.8e19 in release (a buffer size that reads off the end of the world); a
/// saturating one silently returns zero and hides the ordering bug that
/// produced it. The three real uses are named instead:
/// [`align_to`](Samples::align_to), [`saturating_sub`](Samples::saturating_sub)
/// and [`checked_sub`](Samples::checked_sub).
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
/// `Samples + usize`: the bare operand could be a count, an index or a channel
/// number; the caller says `Samples::new(n)`.
///
/// ```compile_fail,E0308
/// use tutti_units::Samples;
/// let _ = Samples::new(512) + 32usize;
/// ```
///
/// Integer by construction. Distinct from `SamplePosition`, which is an `f64`
/// *position* within a wave that may be fractional so interpolating readers can
/// address between two integer sample indices.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Unit)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
#[unit(Counted, Saturating, Atomic)]
pub struct Samples(usize);

impl Samples {
    /// Returns the delay needed so a signal arriving at `self` lines up with
    /// one arriving at `target`.
    ///
    /// Saturates: a signal already later than `target` needs no delay, and
    /// never a negative one.
    #[inline]
    #[must_use]
    pub const fn align_to(self, target: Samples) -> Samples {
        Samples(target.0.saturating_sub(self.0))
    }

    /// Returns the frames left after consuming `taken`.
    ///
    /// The mirror of [`align_to`](Self::align_to) — same subtraction, opposite
    /// argument order and opposite intent, which is why both are named rather
    /// than left to a bare `-`. Saturates at zero: a reader that consumed more
    /// than the buffer held has a bug upstream, and wrapping to ~1.8e19 would
    /// turn that bug into an out-of-bounds read.
    #[inline]
    #[must_use]
    pub const fn saturating_sub(self, taken: Samples) -> Samples {
        Samples(self.0.saturating_sub(taken.0))
    }

    /// Returns `self - rhs`, or `None` when `rhs` is larger.
    ///
    /// For callers that must *branch* on underflow rather than absorb it — the
    /// difference between "clamp to zero and carry on" and "this ordering was
    /// supposed to be impossible".
    #[inline]
    #[must_use]
    pub const fn checked_sub(self, rhs: Samples) -> Option<Samples> {
        match self.0.checked_sub(rhs.0) {
            Some(v) => Some(Samples(v)),
            None => None,
        }
    }

    /// Returns whether this is an empty span (no frames at all).
    #[inline]
    #[must_use]
    pub const fn is_zero(self) -> bool {
        self.0 == 0
    }

    /// Returns the span these frames occupy at `rate`; the inverse of
    /// [`Seconds::to_samples`](crate::Seconds::to_samples).
    ///
    /// No rounding variants, unlike the forward direction: that one lands on a
    /// unassigned count, so it has to say whether it is allocating, measuring or
    /// counting. This lands on a continuous quantity, where there is one answer.
    ///
    /// Divided in `f64`: a frame count leaves `f32`'s exact-integer range (2^24)
    /// after about six minutes at 48 kHz.
    ///
    /// The result is an `f64` [`Seconds`](crate::Seconds), so a long
    /// span keeps its frame: an hour at 48 kHz is resolved to well under a
    /// nanosecond.
    #[inline]
    pub fn to_seconds(self, rate: crate::SampleRate) -> crate::Seconds {
        crate::Seconds::new(self.0 as f64 / rate.get())
    }
}

// ── Operators ───────────────────────────────────────────────────────────────
//
// `Counted` and `Saturating` give `ZERO`, `new`, `get` and the saturating `+`;
// scaling and dividing by truncating integer rules are written out below.
//
// Deliberately absent: `Sub`. See the ledger in the tests below.

/// A count scaled by a bare integer is a count — mip levels, channel strides.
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

/// Splitting a span into `k` equal chunks. Truncates, like integer division.
///
/// # Panics
///
/// Panics when `k` is zero.
impl core::ops::Div<usize> for Samples {
    type Output = Self;
    #[inline]
    fn div(self, k: usize) -> Self {
        Samples(self.0 / k)
    }
}

/// # Panics
///
/// Panics when `k` is zero.
impl core::ops::DivAssign<usize> for Samples {
    #[inline]
    fn div_assign(&mut self, k: usize) {
        *self = *self / k;
    }
}

/// How many of `rhs` fit in `self` — a bare number, not a count. This is the
/// STFT overlap factor (`window / hop`), which is dimensionless by construction.
///
/// # Panics
///
/// Panics when `rhs` is zero.
impl core::ops::Div for Samples {
    type Output = usize;
    #[inline]
    fn div(self, rhs: Self) -> usize {
        self.0 / rhs.0
    }
}

/// Position within a repeating span — ring-buffer wraparound.
///
/// Safe here in a way `Modular` is not for the float units: unsigned
/// integer `%` has no sign to preserve, so there is no negative-input trap.
///
/// # Panics
///
/// Panics when `rhs` is zero.
impl core::ops::Rem for Samples {
    type Output = Self;
    #[inline]
    fn rem(self, rhs: Self) -> Self {
        Samples(self.0 % rhs.0)
    }
}

/// # Panics
///
/// Panics when `rhs` is zero.
impl core::ops::RemAssign for Samples {
    #[inline]
    fn rem_assign(&mut self, rhs: Self) {
        *self = *self % rhs;
    }
}

#[cfg(test)]
mod tests;
