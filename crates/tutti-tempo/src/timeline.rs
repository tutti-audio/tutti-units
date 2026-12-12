//! [`TimelineSegment`]: the one conversion between a frame and a beat, and
//! [`first_frame_at_or_after`], the one rule for which frame a beat lands on.
//!
//! # The frame is the source of truth
//!
//! A playhead that *accumulates* its beat — `beat += beats_per_sample`, per
//! frame or per block — drifts: at 90 BPM and 48 kHz one frame is 1/32 000
//! of a beat, which binary cannot represent, and after 1 500 chunks of 64
//! frames the sum reads `2.999999999999891` where frame 96 000 is exactly
//! beat 3. A reader deciding "has the playhead reached beat 3?" then answers
//! a chunk late, or a frame early, depending on which way the error went.
//!
//! So a clock keeps an **integer frame count** and derives the beat from it
//! in closed form: a segment's origin beat plus `frames × tempo / (60 × rate)`.
//! Each step is one correctly rounded IEEE operation on exact integers (a
//! frame count below 2⁵³, a tempo and rate that are whole numbers in
//! practice), so the beat is exact whenever the true value is representable:
//! `96 000 × 90 / (60 × 48 000)` is `8 640 000 / 2 880 000`, which is `3.0`.
//! And it is portable: no libm, only `*`, `/` and `+`, which IEEE 754 fixes
//! to the bit on every target.
//!
//! A segment ends where the arithmetic would stop being one straight line: a
//! tempo change, a seek, a loop wrap, a rate change. The clock starts a new
//! segment there, at an integer frame, so nothing accumulates across it
//! either.
//!
//! # One rule for "which frame"
//!
//! The other direction — a beat to the frame playback reaches it on — is the
//! **first frame at or after the beat, within a millionth of a frame**
//! ([`FRAME_TOLERANCE`]): a beat that falls exactly on a frame, but whose
//! `f64` came out an ulp late, still lands on that frame rather than the next.
//! Every reader that decides whether a beat is inside a block applies this
//! one rule to a frame distance ([`first_frame_at_or_after`]) and compares
//! integers, instead of comparing beats with `<` or flooring an offset with
//! `as u32`. Blocks that tile the frames then place every beat in exactly one
//! of them: a beat between a block's last frame and its end rounds up to the
//! next block's first frame (offset 0 there, `len` here), never to both or
//! neither.

use tutti_units::Frame;
use tutti_units::{Beat, BeatDuration, Bpm, SampleRate};

/// How far past a frame a beat may fall, in frames, and still land on it.
///
/// A millionth of a frame is far below anything musical (20 ns at 48 kHz).
/// Every reader that places a beat on a frame uses this one value, through
/// [`first_frame_at_or_after`].
///
/// # The bound
///
/// It absorbs a one-ulp disagreement between two `f64` beats (a clip start
/// and the playhead, computed two ways) while an ulp of the beat is under a
/// millionth of a frame: `ulp(beat) × frames_per_beat < 1e-6`. The worst
/// supported case, 40 BPM at 192 kHz (288 000 frames a beat), holds below
/// beat 2¹⁴ (16 384 beats, 6.8 h); 120 BPM at 48 kHz holds below beat 2¹⁸
/// (36 h). Past the bound a beat an ulp late can land one frame late; a beat
/// the clock itself derived still lands on its frame, since the clock is
/// exact. Scaling the tolerance by `ulp(beat)` would lift the bound, but the
/// rule takes a frame distance, not the beats it came from, and every reader
/// would have to pass them; not worth it for sessions past these lengths.
pub const FRAME_TOLERANCE: f64 = 1e-6;

/// Returns the frame on which playback reaches a point `frames_ahead` frames
/// after some origin frame: the first frame at or after it, within
/// [`FRAME_TOLERANCE`].
///
/// The result is relative to the origin, and negative when that frame is
/// before it.
///
/// **The** beat→frame rule: every "is this beat in this block, and where"
/// decision goes through it, so two readers cannot disagree about which
/// block a beat falls in. A point exactly on a frame is that frame; a point
/// a hair past one (up to the tolerance) is that frame too; anything later
/// is the next frame. A block `[0, len)` contains the point iff the result is
/// in `0..len`.
///
/// `frames_ahead` is a distance already converted to frames — a
/// [`TimelineSegment`] does that ([`TimelineSegment::frame_of`]); a reader
/// holding only a beat span and a per-frame beat span divides them. A NaN
/// distance is frame 0 (Rust's saturating cast), so guard the tempo first.
///
/// ```
/// use tutti_tempo::first_frame_at_or_after;
///
/// assert_eq!(first_frame_at_or_after(3.0), 3);
/// assert_eq!(first_frame_at_or_after(3.000_000_000_1), 3); // an ulp late
/// assert_eq!(first_frame_at_or_after(3.25), 4);
/// ```
#[inline]
pub fn first_frame_at_or_after(frames_ahead: f64) -> i64 {
    libm::ceil(frames_ahead - FRAME_TOLERANCE) as i64
}

/// Musical time covered by one audio sample at `tempo` and `sample_rate`.
///
/// The per-frame rate a reader needs to place a beat inside a block
/// (the MIDI clock, automation sampling): a beat span divided
/// by it is a frame distance, which the one placement rule
/// ([`first_frame_at_or_after`]) turns
/// into a frame, its tolerance absorbing the rate's rounding.
///
/// **No clock steps by it.** A playhead that adds this per frame or per block
/// drifts off the frames (at 90 BPM / 48 kHz it reads `2.999999999999891` on
/// frame 96 000, which is beat 3): the clocks count frames and derive the
/// beat in closed form ([`TimelineSegment`]).
///
/// One spelling, `(tempo / 60) / sample_rate`, so every reader that divides
/// by it divides by the same `f64`.
#[inline]
pub fn beats_per_sample(tempo: Bpm, sample_rate: SampleRate) -> BeatDuration {
    BeatDuration::new((tempo.get() / 60.0) / sample_rate.get())
}

/// A stretch of the timeline at one tempo: the beat at its first frame, and
/// the tempo and rate it rolls at.
///
/// Holds the frame→beat conversion ([`beat_at`](Self::beat_at)) and its
/// inverse ([`frame_of`](Self::frame_of)), in one place. See the
/// module docs.
///
/// Frames are counted on whatever clock the owner keeps (a clock counts frames
/// rolled since it started); `origin_frame` is where this
/// segment begins on it. A reader with no clock of its own (a block reading a
/// timeline) uses the block's first frame as [`Frame::ZERO`].
///
/// ```
/// use tutti_units::{Beat, Bpm, Frame, SampleRate};
/// use tutti_tempo::TimelineSegment;
/// let seg = TimelineSegment::new(Frame::ZERO, Beat::new(0.0), Bpm::new(90.0).unwrap(), SampleRate::new(48_000.0).unwrap());
/// // Exact, not 2.999999999999891: no accumulation.
/// assert_eq!(seg.beat_at(Frame::new(96_000)), Beat::new(3.0));
/// assert_eq!(seg.frame_of(Beat::new(3.0)), Some(Frame::new(96_000)));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimelineSegment {
    /// The segment's first frame, on its owner's clock.
    pub origin_frame: Frame,
    /// The beat at [`origin_frame`](Self::origin_frame).
    pub origin_beat: Beat,
    /// The tempo it rolls at.
    pub tempo: Bpm,
    /// The rate its frames are counted at.
    pub sample_rate: SampleRate,
}

impl TimelineSegment {
    /// Creates a segment at `origin_beat` from `origin_frame`, at `tempo` and
    /// `sample_rate`.
    #[inline]
    #[must_use]
    pub const fn new(
        origin_frame: Frame,
        origin_beat: Beat,
        tempo: Bpm,
        sample_rate: SampleRate,
    ) -> Self {
        Self {
            origin_frame,
            origin_beat,
            tempo,
            sample_rate,
        }
    }

    /// Returns the beat at `frame`, in closed form: `origin_beat + n × tempo /
    /// (60 × rate)` for the `n` frames from the origin (negative before it).
    ///
    /// Never accumulated, so exact whenever the true beat is representable,
    /// and bit-identical for the same segment and frame however the caller
    /// got there (frame by frame or a block at a time).
    #[inline]
    pub fn beat_at(self, frame: Frame) -> Beat {
        let n = match frame.checked_samples_since(self.origin_frame) {
            Some(d) => d.get() as f64,
            // Before the origin (or a distance past `usize`): signed, in
            // `f64`, which is exact below 2^53 frames.
            None => frame.get() as f64 - self.origin_frame.get() as f64,
        };
        self.origin_beat
            + BeatDuration::new((n * self.tempo.get()) / (60.0 * self.sample_rate.get()))
    }

    /// Returns the frame on which playback along this segment reaches `beat`:
    /// the first frame at or after it ([`first_frame_at_or_after`]).
    ///
    /// `None` when the segment does not move
    /// ([`Bpm::to_frames_per_beat`] is `None`), or when that frame would be before [`Frame::ZERO`] on the owner's
    /// clock. A frame before [`origin_frame`](Self::origin_frame) is
    /// returned as it is: the segment extrapolates backwards, and whether a
    /// point behind the playhead counts is the caller's rule.
    #[inline]
    pub fn frame_of(self, beat: Beat) -> Option<Frame> {
        let k = self.offset_of(beat)?;
        let at = i128::from(self.origin_frame.get()) + i128::from(k);
        u64::try_from(at).ok().map(Frame::new)
    }

    /// Returns whether playback along this segment has reached `beat` by
    /// `frame`: the beat's frame ([`frame_of`](Self::frame_of)) is at or
    /// before it.
    ///
    /// `false` when the segment does not move.
    #[inline]
    pub fn reached_by(self, frame: Frame, beat: Beat) -> bool {
        let Some(k) = self.offset_of(beat) else {
            return false;
        };
        i128::from(self.origin_frame.get()) + i128::from(k) <= i128::from(frame.get())
    }

    /// Frames from the origin to `beat`'s frame, signed.
    #[inline]
    fn offset_of(self, beat: Beat) -> Option<i64> {
        let fpb = self.tempo.to_frames_per_beat(self.sample_rate)?;
        Some(first_frame_at_or_after(
            fpb.to_frames(beat - self.origin_beat),
        ))
    }
}

#[cfg(test)]
mod tests;
