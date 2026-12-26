use tutti_units::Frame;
use tutti_units::{Beat, BeatDuration, Bpm, SampleRate};

/// How far past a frame a beat may fall and still count as on it: 0.000001 frames.
///
/// Two ways of computing the same beat can differ in the last digit of an `f64`. This allowance,
/// about 21 picoseconds at 48 000 Hz, keeps them on one frame. [`first_frame_at_or_after`]
/// applies it.
///
/// # How far it reaches
///
/// It works while the last digit of a beat is worth less than 0.000001 frames. At 40 beats per
/// minute and 192 kHz that holds below beat 16 384 (6.8 hours). At 120 and 48 kHz it holds below
/// beat 262 144 (36 hours). Past that, a beat can land one frame late.
///
/// [`TempoView::frame_at_or_after`](crate::TempoView::frame_at_or_after) also has a limit on the
/// number of frames.
pub const FRAME_TOLERANCE: f64 = 1e-6;

/// Returns the first whole frame at or after a position given in frames.
///
/// Use it to decide which frame something that falls between two frames happens on. A position up
/// to [`FRAME_TOLERANCE`] past a whole frame counts as that frame. NaN gives 0.
///
/// `frames_ahead` counts from any starting frame you like, and the result counts from the same
/// one. It is negative for a position before that frame.
///
/// A block of `len` frames contains the position if the result is in `0..len`. So blocks that
/// follow each other put each position in exactly one of them.
///
/// [`TempoSegment::frame_of`] does this for a beat. For a span of beats, get `frames_ahead` from
/// [`FramesPerBeat::to_frames`](tutti_units::FramesPerBeat::to_frames).
///
/// # Examples
///
/// ```
/// use tutti_tempo::first_frame_at_or_after;
///
/// assert_eq!(first_frame_at_or_after(3.0), 3);
/// assert_eq!(first_frame_at_or_after(3.000_000_000_1), 3); // within the tolerance
/// assert_eq!(first_frame_at_or_after(3.25), 4);
/// assert_eq!(first_frame_at_or_after(-0.5), 0);
/// ```
#[inline]
pub fn first_frame_at_or_after(frames_ahead: f64) -> i64 {
    libm::ceil(frames_ahead - FRAME_TOLERANCE) as i64
}

/// A stretch of one tempo, for converting between frames and beats.
///
/// It starts at a given frame and beat and needs no [`TempoMap`](crate::TempoMap). The *frame*
/// numbers are yours: start at [`Frame::ZERO`] to count from the start of a block.
///
/// # Examples
///
/// At 90 beats per minute and 48 000 Hz, frame 96 000 is beat 3:
///
/// ```
/// use tutti_units::{Beat, Bpm, Frame, SampleRate};
/// use tutti_tempo::TempoSegment;
///
/// let rate = SampleRate::HZ_48000;
/// let seg = TempoSegment::new(Frame::ZERO, Beat::ZERO, Bpm::new(90.0).unwrap(), rate);
/// assert_eq!(seg.beat_at(Frame::new(96_000)), Beat::new(3.0));
/// assert_eq!(seg.frame_of(Beat::new(3.0)), Some(Frame::new(96_000)));
/// ```
///
/// # Precision
///
/// The beat is computed from the frame number in one step, never by adding up small steps. So the
/// error does not grow, and a frame always gives the same beat however you reached it.
///
/// The result is exact whenever the true beat is a number an `f64` can hold.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TempoSegment {
    /// The frame where the segment begins.
    pub origin_frame: Frame,
    /// The beat at [`origin_frame`](Self::origin_frame).
    pub origin_beat: Beat,
    /// The tempo of the segment.
    pub tempo: Bpm,
    /// The number of frames in a second.
    pub sample_rate: SampleRate,
}

impl TempoSegment {
    /// Creates a segment that starts at `origin_frame` and `origin_beat`.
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

    /// Returns the beat at `frame`.
    ///
    /// It is `origin_beat + n * tempo / (60 * rate)`, where `n` is the number of frames from the
    /// start. A frame before the start gives an earlier beat.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_tempo::TempoSegment;
    /// use tutti_units::{Beat, Bpm, Frame, SampleRate};
    ///
    /// let tempo = Bpm::new(120.0).unwrap();
    /// let seg = TempoSegment::new(Frame::new(1_000), Beat::ZERO, tempo, SampleRate::HZ_48000);
    /// assert_eq!(seg.beat_at(Frame::new(25_000)), Beat::new(1.0));
    /// ```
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

    /// Returns the first frame at or after `beat`.
    ///
    /// The segment extends backwards, so the frame may be before
    /// [`origin_frame`](Self::origin_frame). You decide whether such a beat still counts.
    /// [`first_frame_at_or_after`] does the rounding.
    ///
    /// Returns `None` if that frame would be before [`Frame::ZERO`], or if the segment does not move
    /// ([`Bpm::to_frames_per_beat`] is `None`).
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_tempo::TempoSegment;
    /// use tutti_units::{Beat, Bpm, Frame, SampleRate};
    ///
    /// let tempo = Bpm::new(120.0).unwrap();
    /// let seg = TempoSegment::new(Frame::ZERO, Beat::ZERO, tempo, SampleRate::HZ_48000);
    /// assert_eq!(seg.frame_of(Beat::new(2.0)), Some(Frame::new(48_000)));
    /// assert_eq!(seg.frame_of(Beat::new(-1.0)), None);
    /// ```
    #[inline]
    pub fn frame_of(self, beat: Beat) -> Option<Frame> {
        let k = self.offset_of(beat)?;
        let at = i128::from(self.origin_frame.get()) + i128::from(k);
        u64::try_from(at).ok().map(Frame::new)
    }

    /// Returns `true` if the frame of `beat` is at or before `frame`.
    ///
    /// Returns `false` if the segment does not move.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_tempo::TempoSegment;
    /// use tutti_units::{Beat, Bpm, Frame, SampleRate};
    ///
    /// let tempo = Bpm::new(120.0).unwrap();
    /// let seg = TempoSegment::new(Frame::ZERO, Beat::ZERO, tempo, SampleRate::HZ_48000);
    /// assert!(seg.reached_by(Frame::new(48_000), Beat::new(2.0)));
    /// assert!(!seg.reached_by(Frame::new(47_999), Beat::new(2.0)));
    /// ```
    #[inline]
    pub fn reached_by(self, frame: Frame, beat: Beat) -> bool {
        let Some(k) = self.offset_of(beat) else {
            return false;
        };
        i128::from(self.origin_frame.get()) + i128::from(k) <= i128::from(frame.get())
    }

    /// Frames from the origin to the frame of `beat`, negative before the origin.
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
