//! [`FrameClock`]: a playhead whose source of truth is an integer frame
//! count, wrapping at a [`LoopRange`](tutti_units::LoopRange). One implementation, so every
//! clock that counts frames with it reads the same beats.
//!
//! The frame is the source of truth. A clock that adds
//! one frame's span of beats to its beat, per frame or per block, drifts: at 90 BPM
//! and 48 kHz frame 96 000 is exactly beat 3, and the sum reads
//! `2.999999999999891` after 1 500 chunks of 64 frames. A clip placed at
//! beat 3 then enters a chunk late, and a MIDI note at beat 1 a frame early.
//!
//! A `FrameClock` counts frames and derives its beat in closed form from the
//! origin of its current [`TimelineSegment`]. The segment restarts, at an
//! integer frame, on a seek, a tempo or rate change and a loop wrap; a
//! stopped clock simply does not count. So the beat at a frame is the
//! same `f64` whether the clock got there one frame at a time or a block at a
//! time: they emit the same beats, bit for bit, by construction rather
//! than by agreeing to rounding.
//!
//! ```
//! use tutti_units::{Beat, Bpm, SampleRate, Samples};
//! use tutti_tempo::FrameClock;
//!
//! let mut clock = FrameClock::new(Beat::new(0.0), Bpm::new(90.0).unwrap(), SampleRate::new(48_000.0).unwrap());
//! for _ in 0..1_500 {
//!     clock.advance(Samples::new(64), None);
//! }
//! // 96 000 frames at 90 BPM is exactly beat 3, with no accumulated drift.
//! assert_eq!(clock.beat(), Beat::new(3.0));
//! ```

use crate::TimelineSegment;
use tutti_units::{Beat, Bpm, LoopRange, SampleRate};
use tutti_units::{Frame, Samples};

/// Where a counted playhead is: the beat at its current segment's first
/// frame, the frames rolled since, and the rate they are counted at.
///
/// What a [`FrameClock`] reports ([`FrameClock::origin`]) and rebuilds from
/// ([`FrameClock::from_origin`], with the tempo it moves at), so a second clock
/// continues the first with the first's arithmetic.
///
/// The rate is part of it: frames mean nothing without one, and a clock
/// rebuilt at another rate would derive another beat from the same count.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SegmentOrigin {
    /// The beat at the segment's first frame.
    pub beat: Beat,
    /// Frames rolled since that first frame. A [`Frame`] (`u64`) rather than
    /// a `Samples` count because a segment (one tempo, no seek) can outlast a
    /// `u32` on a 32-bit target.
    pub frame: Frame,
    /// The rate the frames are counted at.
    pub sample_rate: SampleRate,
}

/// A playhead kept as a frame count on a [`TimelineSegment`], with its beat
/// derived in closed form.
///
/// See the module docs for why the frame, not the beat, is counted.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameClock {
    /// The segment the beat is derived from, on this clock's frame count.
    segment: TimelineSegment,
    /// Frames rolled since the clock started, the segment's frame zero
    /// being wherever it started.
    at: Frame,
    /// Discontinuities since the clock was built: every segment restart,
    /// and every [`mark_play_start`](Self::mark_play_start). See
    /// [`generation`](Self::generation).
    generation: u64,
}

impl FrameClock {
    /// Creates a clock at `beat`, moving at `tempo`, counting frames at
    /// `sample_rate`.
    #[must_use]
    pub fn new(beat: Beat, tempo: Bpm, sample_rate: SampleRate) -> Self {
        Self {
            segment: TimelineSegment::new(Frame::ZERO, beat, tempo, sample_rate),
            at: Frame::ZERO,
            generation: 0,
        }
    }

    /// Rebuilds the clock `origin` describes, moving at `tempo`.
    ///
    /// A host's clock rebuilt from its own snapshot (`origin()`) continues
    /// with the same arithmetic, so it lands on the same bits the host does.
    #[must_use]
    pub fn from_origin(origin: SegmentOrigin, tempo: Bpm) -> Self {
        Self {
            segment: TimelineSegment::new(Frame::ZERO, origin.beat, tempo, origin.sample_rate),
            at: origin.frame,
            generation: 0,
        }
    }

    /// Returns the beat, in closed form from the segment's origin.
    #[inline]
    pub fn beat(self) -> Beat {
        self.segment.beat_at(self.at)
    }

    /// Returns the tempo the beat moves at.
    #[inline]
    pub fn tempo(self) -> Bpm {
        self.segment.tempo
    }

    /// Returns the rate frames are counted at.
    #[inline]
    pub fn sample_rate(self) -> SampleRate {
        self.segment.sample_rate
    }

    /// Returns where the beat is counted from, for a snapshot of the clock: the
    /// segment's origin beat, the frames rolled since it, and the rate they
    /// are counted at.
    pub fn origin(self) -> SegmentOrigin {
        SegmentOrigin {
            beat: self.segment.origin_beat,
            // `at` never falls behind the origin: every restart puts the
            // origin on `at`, and `at` only moves forward.
            frame: Frame::new(self.at.get() - self.segment.origin_frame.get()),
            sample_rate: self.segment.sample_rate,
        }
    }

    /// Jumps to `beat`, starting a new segment at this frame.
    pub fn seek(&mut self, beat: Beat) {
        self.restart(beat);
    }

    /// Moves at `tempo` from this frame on.
    ///
    /// Starts a new segment only when the tempo differs, so an unchanged tempo
    /// leaves the arithmetic untouched.
    pub fn set_tempo(&mut self, tempo: Bpm) {
        if tempo != self.segment.tempo {
            self.restart(self.beat());
            self.segment.tempo = tempo;
        }
    }

    /// Counts frames at `sample_rate` from this frame on, holding the beat.
    pub fn set_sample_rate(&mut self, sample_rate: SampleRate) {
        if sample_rate != self.segment.sample_rate {
            self.restart(self.beat());
            self.segment.sample_rate = sample_rate;
        }
    }

    /// Returns which stretch of straight-line time the beat is on: a count that
    /// moves on at every discontinuity — a [`seek`](Self::seek) (a seek,
    /// even to the beat already there), a tempo or rate change that starts
    /// a segment, a loop wrap inside [`advance`](Self::advance), and a
    /// [`mark_play_start`](Self::mark_play_start) — and at nothing else.
    ///
    /// What an owner can publish as the clock's generation,
    /// so a reader that caches a position computed at one beat can tell a
    /// jump that lands on the same beat from no jump at all: comparing
    /// beats cannot (a seek to where the playhead stands, a loop exactly one
    /// block long).
    ///
    /// Not part of the beat's arithmetic: a clock rebuilt from its
    /// [`origin`](Self::origin) starts again at 0 and derives the same
    /// beats.
    #[inline]
    pub fn generation(self) -> u64 {
        self.generation
    }

    /// Records that the clock started rolling from here.
    ///
    /// A discontinuity for a reader (it was not reading a moving playhead a
    /// moment ago) though not for the arithmetic, so the
    /// [`generation`](Self::generation) moves on and the segment does not
    /// restart.
    pub fn mark_play_start(&mut self) {
        self.generation = self.generation.wrapping_add(1);
    }

    /// Start a new segment at `beat` on the current frame.
    fn restart(&mut self, beat: Beat) {
        self.segment.origin_frame = self.at;
        self.segment.origin_beat = beat;
        self.generation = self.generation.wrapping_add(1);
    }

    /// Rolls `frames` forward, wrapping at `looping`.
    ///
    /// A wrap happens on the first frame whose beat reaches the loop's end,
    /// and only for a playhead that was before it: a loop armed behind the
    /// playhead does not jump ([`LoopRange::advance`]). On that frame the
    /// clock starts a new segment at the wrapped beat, so the next pass is
    /// as exact as the first. Rolling `n` frames at once lands where `n`
    /// single frames land, bit for bit: both find the same wrap frames and
    /// compute the same closed form.
    pub fn advance(&mut self, frames: Samples, looping: Option<LoopRange>) {
        let mut left = frames;
        while let Some(rolled) = self.advance_to_wrap(left, looping) {
            left = left.saturating_sub(rolled);
        }
    }

    /// Rolls forward to the loop's next wrap, if it falls within `frames`:
    /// returns the frames rolled, the clock on the wrap's frame at the
    /// wrapped beat (as [`advance`](Self::advance) leaves it there).
    /// Otherwise rolls all `frames` and returns `None`.
    ///
    /// For a reader that walks a block pass by pass: a wrap is at least a
    /// frame after the last, so a block of `n` frames has at most `n`,
    /// however short the loop.
    #[expect(
        clippy::missing_panics_doc,
        reason = "a wrap is found after the frame the roll starts from, so the expect cannot fail"
    )]
    pub fn advance_to_wrap(
        &mut self,
        frames: Samples,
        looping: Option<LoopRange>,
    ) -> Option<Samples> {
        let (from, target) = (self.at, self.at + frames);
        if let Some(region) = looping
            && self
                .segment
                .tempo
                .to_frames_per_beat(self.segment.sample_rate)
                .is_some()
            && self.beat() < region.end()
            && let Some(wrap) = self.wrap_frame(region.end(), target)
        {
            let reached = self.segment.beat_at(wrap);
            self.at = wrap;
            self.restart(region.wrap(reached));
            // `wrap_frame` finds a wrap after `from`, so `checked_samples_since` is `Some`.
            return Some(
                wrap.checked_samples_since(from)
                    .expect("a wrap lies after the frame the roll starts from"),
            );
        }
        self.at = target;
        None
    }

    /// The first frame after this one, and no later than `limit`, whose beat
    /// is at or past `end`; `None` when there is none. The beat is below
    /// `end` here, and non-decreasing in the frame (every step of the closed
    /// form is a correctly rounded, monotone operation), so the answer is
    /// the unique frame `f` with `beat_at(f - 1) < end <= beat_at(f)`. The
    /// estimate is within a frame or two of it; the walk makes it exact.
    fn wrap_frame(&self, end: Beat, limit: Frame) -> Option<Frame> {
        let next = self.at + Samples::new(1);
        if next > limit {
            return None;
        }
        // The common case, one frame at a time: not there yet.
        if self.segment.beat_at(next) < end {
            if next == limit {
                return None;
            }
        } else {
            return Some(next);
        }
        let fpb = self
            .segment
            .tempo
            .to_frames_per_beat(self.segment.sample_rate)?;
        let ahead = libm::ceil(fpb.to_frames(end - self.beat()));
        // Saturating: a far end is past `limit` anyway.
        let mut f = Frame::new(self.at.get().saturating_add(ahead.max(1.0) as u64)).max(next);
        while f > next && self.segment.beat_at(Frame::new(f.get() - 1)) >= end {
            f = Frame::new(f.get() - 1);
        }
        while f <= limit && self.segment.beat_at(f) < end {
            f += Samples::new(1);
        }
        (f <= limit).then_some(f)
    }
}

#[cfg(test)]
mod tests;
