use tutti_units::Frame;
use tutti_units::{Beat, BeatDuration, Bpm, SampleRate};

/// How far past a frame a beat may fall, in frames, and still count as on it: a millionth of a
/// frame.
///
/// That is far below anything musical (20 ns at 48 kHz). It absorbs a one-ulp (smallest
/// representable step) disagreement between two `f64` beats, such as a clip start and the
/// playhead computed two ways, while an ulp of the beat is under a millionth of a frame:
/// `ulp(beat) * frames_per_beat < 1e-6`. The worst supported case, 40 BPM at 192 kHz (288 000
/// frames a beat), holds below beat 2^14 (16 384 beats, 6.8 hours); 120 BPM at 48 kHz holds
/// below beat 2^18 (36 hours). Past that, a beat an ulp late can land one frame late; a beat a
/// [`FrameClock`](crate::FrameClock) computed itself still lands on its frame.
///
/// [`first_frame_at_or_after`] applies it. [`TempoView::frame_at_or_after`](crate::TempoView::frame_at_or_after)
/// has a second limit, on the frame count, for the same reason: the tolerance is absolute, and
/// an `f64` frame count resolves less than a millionth of a frame only below 2^32 frames.
pub const FRAME_TOLERANCE: f64 = 1e-6;

/// Returns the first frame at or after a point `frames_ahead` frames past an origin frame,
/// ignoring an excess of up to [`FRAME_TOLERANCE`] over a whole frame.
///
/// So `3.0` and `3.000_000_001` are frame 3, and `3.25` is frame 4. The result is relative to
/// the origin, and negative when the point is before it. A NaN gives 0. A block `[0, len)`
/// contains the point if and only if the result is in `0..len`, so blocks that tile the frames
/// place every point in exactly one of them.
///
/// `frames_ahead` is a distance already converted to frames: [`TempoSegment::frame_of`] does
/// that for a beat, or take [`FramesPerBeat::to_frames`](tutti_units::FramesPerBeat::to_frames)
/// for a span of beats.
///
/// # Examples
///
/// ```
/// use tutti_tempo::first_frame_at_or_after;
///
/// assert_eq!(first_frame_at_or_after(3.0), 3);
/// assert_eq!(first_frame_at_or_after(3.000_000_000_1), 3); // an ulp late
/// assert_eq!(first_frame_at_or_after(3.25), 4);
/// assert_eq!(first_frame_at_or_after(-0.5), 0);
/// ```
#[inline]
pub fn first_frame_at_or_after(frames_ahead: f64) -> i64 {
    libm::ceil(frames_ahead - FRAME_TOLERANCE) as i64
}

/// A constant tempo, starting at a known frame and beat, that converts frames to beats
/// ([`beat_at`](Self::beat_at)) and beats to frames ([`frame_of`](Self::frame_of)) at a sample
/// rate.
///
/// The beat is computed from the frame count as `origin_beat + frames * tempo / (60 * rate)`,
/// never by adding up small steps, so it is exact whenever the true value can be represented
/// (96 000 frames at 90 BPM and 48 kHz is exactly beat 3) and is the same however the frame was
/// reached.
///
/// `origin_frame` is the frame number at which the segment begins, in whatever numbering you
/// use; use [`Frame::ZERO`] if you count from the start of a block.
///
/// # Examples
///
/// ```
/// use tutti_units::{Beat, Bpm, Frame, SampleRate};
/// use tutti_tempo::TempoSegment;
/// let seg = TempoSegment::new(Frame::ZERO, Beat::ZERO, Bpm::new(90.0).unwrap(), SampleRate::HZ_48000);
/// // Exact, not 2.999999999999891: no accumulation.
/// assert_eq!(seg.beat_at(Frame::new(96_000)), Beat::new(3.0));
/// assert_eq!(seg.frame_of(Beat::new(3.0)), Some(Frame::new(96_000)));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TempoSegment {
    /// The frame at which the segment begins.
    pub origin_frame: Frame,
    /// The beat at [`origin_frame`](Self::origin_frame).
    pub origin_beat: Beat,
    /// The tempo of the segment.
    pub tempo: Bpm,
    /// The sample rate its frames are counted at.
    pub sample_rate: SampleRate,
}

impl TempoSegment {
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

    /// Returns the beat at `frame`: `origin_beat + n * tempo / (60 * rate)` for the `n` frames
    /// from the origin (negative before it).
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_tempo::TempoSegment;
    /// use tutti_units::{Beat, Bpm, Frame, SampleRate};
    ///
    /// let seg = TempoSegment::new(Frame::new(1_000), Beat::ZERO, Bpm::new(120.0).unwrap(), SampleRate::HZ_48000);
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

    /// Returns the first frame at or after `beat` ([`first_frame_at_or_after`]).
    ///
    /// Returns `None` when the segment does not move ([`Bpm::to_frames_per_beat`] is `None`) or
    /// when that frame would be before [`Frame::ZERO`]. A frame before
    /// [`origin_frame`](Self::origin_frame) is returned as it is: the segment extends
    /// backwards, and whether a beat behind the playhead counts is up to the caller.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_tempo::TempoSegment;
    /// use tutti_units::{Beat, Bpm, Frame, SampleRate};
    ///
    /// let seg = TempoSegment::new(Frame::ZERO, Beat::ZERO, Bpm::new(120.0).unwrap(), SampleRate::HZ_48000);
    /// assert_eq!(seg.frame_of(Beat::new(2.0)), Some(Frame::new(48_000)));
    /// // Before frame 0 there is no frame.
    /// assert_eq!(seg.frame_of(Beat::new(-1.0)), None);
    /// ```
    #[inline]
    pub fn frame_of(self, beat: Beat) -> Option<Frame> {
        let k = self.offset_of(beat)?;
        let at = i128::from(self.origin_frame.get()) + i128::from(k);
        u64::try_from(at).ok().map(Frame::new)
    }

    /// Returns whether `beat` has been reached by `frame`: the beat's frame
    /// ([`frame_of`](Self::frame_of)) is at or before `frame`.
    ///
    /// Returns `false` when the segment does not move.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_tempo::TempoSegment;
    /// use tutti_units::{Beat, Bpm, Frame, SampleRate};
    ///
    /// let seg = TempoSegment::new(Frame::ZERO, Beat::ZERO, Bpm::new(120.0).unwrap(), SampleRate::HZ_48000);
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
