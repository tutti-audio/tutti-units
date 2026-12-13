use crate::TempoSegment;
use tutti_units::{Beat, Bpm, LoopRange, SampleRate};
use tutti_units::{Frame, Samples};

/// A saved state of a [`FrameClock`], from which [`FrameClock::from_origin`] builds a clock
/// that continues from the same point.
///
/// [`FrameClock::origin`] returns it; the tempo is not part of it, so
/// [`from_origin`](FrameClock::from_origin) takes the tempo again. The sample rate is part of
/// it, because a frame count means nothing without one: a clock rebuilt at another rate would
/// compute another beat from the same count.
///
/// # Examples
///
/// ```
/// use tutti_tempo::FrameClock;
/// use tutti_units::{Beat, Bpm, SampleRate, Samples};
///
/// let tempo = Bpm::new(120.0).unwrap();
/// let mut clock = FrameClock::new(Beat::ZERO, tempo, SampleRate::HZ_48000);
/// clock.advance(Samples::new(24_000), None);
/// let copy = FrameClock::from_origin(clock.origin(), tempo);
/// assert_eq!(copy.beat(), clock.beat());
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SegmentOrigin {
    /// The beat the clock started counting from.
    pub beat: Beat,
    /// The frames counted since then.
    pub frame: Frame,
    /// The sample rate the frames are counted at.
    pub sample_rate: SampleRate,
}

/// A playhead: a position in beats that moves at a constant tempo, kept as a whole number of
/// frames so that it does not drift.
///
/// Adding one block's worth of beats to a beat on every block drifts: at 90 BPM and 48 kHz,
/// 1 500 blocks of 64 frames add up to `2.999999999999891` beats, although frame 96 000 is
/// exactly beat 3. A `FrameClock` instead stores the frame count and computes the beat each
/// time it is asked, as the beat it last started from plus `frames * tempo / (60 * rate)`. It
/// starts counting again from a new beat at every seek, tempo or rate change and loop wrap, so
/// advancing one frame at a time and advancing a block at a time give the same beat, bit for
/// bit. A clock that is not advanced does not count.
///
/// # Examples
///
/// ```
/// use tutti_units::{Beat, Bpm, SampleRate, Samples};
/// use tutti_tempo::FrameClock;
///
/// let mut clock = FrameClock::new(Beat::ZERO, Bpm::new(90.0).unwrap(), SampleRate::HZ_48000);
/// for _ in 0..1_500 {
///     clock.advance(Samples::new(64), None);
/// }
/// // 96 000 frames at 90 BPM is exactly beat 3, with no accumulated drift.
/// assert_eq!(clock.beat(), Beat::new(3.0));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameClock {
    /// The tempo and starting beat the beat is computed from, on this clock's frame count.
    segment: TempoSegment,
    /// Frames rolled since the clock started, the segment's frame zero
    /// being wherever it started.
    at: Frame,
    /// Jumps since the clock was built; see [`generation`](Self::generation).
    generation: u64,
}

impl FrameClock {
    /// Creates a clock at `beat`, moving at `tempo`, counting frames at
    /// `sample_rate`.
    #[must_use]
    pub fn new(beat: Beat, tempo: Bpm, sample_rate: SampleRate) -> Self {
        Self {
            segment: TempoSegment::new(Frame::ZERO, beat, tempo, sample_rate),
            at: Frame::ZERO,
            generation: 0,
        }
    }

    /// Rebuilds the clock that `origin` describes, moving at `tempo`.
    ///
    /// A clock rebuilt from another clock's [`origin`](Self::origin) continues from the same
    /// point and computes the same beats, bit for bit. Its [`generation`](Self::generation)
    /// starts again at 0.
    #[must_use]
    pub fn from_origin(origin: SegmentOrigin, tempo: Bpm) -> Self {
        Self {
            segment: TempoSegment::new(Frame::ZERO, origin.beat, tempo, origin.sample_rate),
            at: origin.frame,
            generation: 0,
        }
    }

    /// Returns the playhead's beat.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_tempo::FrameClock;
    /// use tutti_units::{Beat, Bpm, SampleRate, Samples};
    ///
    /// let mut clock = FrameClock::new(Beat::ZERO, Bpm::new(120.0).unwrap(), SampleRate::HZ_48000);
    /// clock.advance(Samples::new(48_000), None);
    /// assert_eq!(clock.beat(), Beat::new(2.0));
    /// ```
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

    /// Returns the clock's saved state: the beat it started counting from, the frames counted
    /// since then and the sample rate. [`from_origin`](Self::from_origin) rebuilds a clock from
    /// it.
    pub fn origin(self) -> SegmentOrigin {
        SegmentOrigin {
            beat: self.segment.origin_beat,
            // `at` never falls behind the origin: every restart puts the
            // origin on `at`, and `at` only moves forward.
            frame: Frame::new(self.at.get() - self.segment.origin_frame.get()),
            sample_rate: self.segment.sample_rate,
        }
    }

    /// Moves the playhead to `beat`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_tempo::FrameClock;
    /// use tutti_units::{Beat, Bpm, SampleRate};
    ///
    /// let mut clock = FrameClock::new(Beat::ZERO, Bpm::new(120.0).unwrap(), SampleRate::HZ_48000);
    /// clock.seek(Beat::new(8.0));
    /// assert_eq!(clock.beat(), Beat::new(8.0));
    /// ```
    pub fn seek(&mut self, beat: Beat) {
        self.restart(beat);
    }

    /// Moves at `tempo` from now on, keeping the current beat.
    ///
    /// Setting the tempo it already has changes nothing, including
    /// [`generation`](Self::generation).
    pub fn set_tempo(&mut self, tempo: Bpm) {
        if tempo != self.segment.tempo {
            self.restart(self.beat());
            self.segment.tempo = tempo;
        }
    }

    /// Counts frames at `sample_rate` from now on, keeping the current beat.
    ///
    /// Setting the rate it already has changes nothing, including
    /// [`generation`](Self::generation).
    pub fn set_sample_rate(&mut self, sample_rate: SampleRate) {
        if sample_rate != self.segment.sample_rate {
            self.restart(self.beat());
            self.segment.sample_rate = sample_rate;
        }
    }

    /// Returns a number that changes whenever the clock's beat jumps or changes direction of
    /// travel.
    ///
    /// The number increases on every [`seek`](Self::seek) (even to the beat the clock is already
    /// at), on a tempo or sample-rate change that takes effect, on a loop wrap inside
    /// [`advance`](Self::advance), and on [`mark_play_start`](Self::mark_play_start). Compare
    /// two readings to learn whether the playhead jumped in between; comparing beats cannot tell
    /// a seek to the current beat from no seek. It starts at 0 on a new clock, including one
    /// rebuilt with [`from_origin`](Self::from_origin), and wraps around at `u64::MAX`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_tempo::FrameClock;
    /// use tutti_units::{Beat, Bpm, SampleRate};
    ///
    /// let mut clock = FrameClock::new(Beat::ZERO, Bpm::new(120.0).unwrap(), SampleRate::HZ_48000);
    /// let before = clock.generation();
    /// clock.seek(Beat::ZERO); // to the beat it is already at
    /// assert_ne!(clock.generation(), before);
    /// ```
    #[inline]
    pub fn generation(self) -> u64 {
        self.generation
    }

    /// Notes that playback has just started.
    ///
    /// This changes [`generation`](Self::generation) but not the beat.
    pub fn mark_play_start(&mut self) {
        self.generation = self.generation.wrapping_add(1);
    }

    /// Starts counting again from `beat` at the current frame.
    fn restart(&mut self, beat: Beat) {
        self.segment.origin_frame = self.at;
        self.segment.origin_beat = beat;
        self.generation = self.generation.wrapping_add(1);
    }

    /// Moves the playhead forward by `frames`.
    ///
    /// If `looping` is `Some` and the playhead reaches the loop's end, it continues from the
    /// loop's start, as often as needed. A playhead that was already at or past the loop's end
    /// does not jump back. Advancing a block at once gives the same result, bit for bit, as
    /// advancing one frame at a time.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_tempo::FrameClock;
    /// use tutti_units::{Beat, Bpm, LoopRange, SampleRate, Samples};
    ///
    /// let mut clock = FrameClock::new(Beat::ZERO, Bpm::new(120.0).unwrap(), SampleRate::HZ_48000);
    /// let looping = LoopRange::new(Beat::ZERO, Beat::new(4.0));
    /// // 5 beats at 24 000 frames a beat: one beat past the loop's end, so one beat in.
    /// clock.advance(Samples::new(120_000), looping);
    /// assert_eq!(clock.beat(), Beat::new(1.0));
    /// ```
    pub fn advance(&mut self, frames: Samples, looping: Option<LoopRange>) {
        let mut left = frames;
        while let Some(rolled) = self.advance_to_wrap(left, looping) {
            left = left.saturating_sub(rolled);
        }
    }

    /// Like [`advance`](Self::advance), but stops at the first loop wrap if there is one within
    /// `frames`.
    ///
    /// Returns the frames moved up to and including the wrap, with the clock at the loop's start
    /// as [`advance`](Self::advance) leaves it. Returns `None` after moving all `frames` without
    /// a wrap. A wrap is at least a frame after the one before, so a block of `n` frames has at
    /// most `n` wraps, however short the loop.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_tempo::FrameClock;
    /// use tutti_units::{Beat, Bpm, LoopRange, SampleRate, Samples};
    ///
    /// let mut clock = FrameClock::new(Beat::ZERO, Bpm::new(120.0).unwrap(), SampleRate::HZ_48000);
    /// let looping = LoopRange::new(Beat::ZERO, Beat::new(1.0));
    /// let moved = clock.advance_to_wrap(Samples::new(30_000), looping);
    /// assert_eq!(moved, Some(Samples::new(24_000)));
    /// assert_eq!(clock.beat(), Beat::ZERO);
    /// ```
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

    /// The first frame after this one, and no later than `limit`, whose beat is at or past
    /// `end`; `None` when there is none. The beat is below `end` here and does not decrease with
    /// the frame, so the answer is the unique frame `f` with `beat_at(f - 1) < end <=
    /// beat_at(f)`. The estimate is within a frame or two of it; the walk makes it exact.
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
