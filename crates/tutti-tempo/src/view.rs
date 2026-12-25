use crate::grid::TempoCell;
use crate::map::{Cursor, TempoMap};
use crate::segment::Law;
use core::num::NonZeroU64;
use tutti_units::{Beat, Bpm, Frame, FrameOffset, SampleRate, Seconds};

impl TempoMap {
    /// Returns a [`TempoView`] of this map at `rate`, for questions in frames.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_tempo::TempoMap;
    /// use tutti_units::{Beat, Bpm, Frame, SampleRate};
    ///
    /// let map = TempoMap::constant(Bpm::new(120.0).unwrap());
    /// let mut view = map.view(SampleRate::HZ_48000);
    /// assert_eq!(view.frame_at_or_after(Beat::new(2.0)), Frame::new(48_000));
    /// ```
    #[must_use]
    pub fn view(&self, rate: SampleRate) -> TempoView<'_> {
        TempoView::new(self, rate)
    }
}

/// A [`TempoMap`] together with a sample rate, for answering questions in frames.
///
/// A view remembers where the last answer was found, so a sequence of nearby questions (the
/// usual case when rendering audio in order) is faster than the same questions asked of the map
/// directly. The answers are identical either way. Making a view allocates nothing. A view
/// borrows the map, so it cannot outlive it. Queries take `&mut self` because they update the
/// remembered position. Frames are counted from beat 0 at the view's rate.
///
/// # Examples
///
/// ```
/// use tutti_tempo::{TempoMap, TempoPoint};
/// use tutti_units::{Beat, Bpm, Frame, SampleRate};
///
/// let map = TempoMap::new([
///     TempoPoint::step(Beat::ZERO, Bpm::new(120.0).unwrap()),
///     TempoPoint::step(Beat::new(4.0), Bpm::new(180.0).unwrap()),
/// ])?;
/// let mut view = map.view(SampleRate::HZ_48000);
/// assert_eq!(view.frame_at_or_after(Beat::new(4.0)), Frame::new(96_000));
/// assert_eq!(view.beat_at_frame(Frame::new(96_000)), Beat::new(4.0));
/// # Ok::<(), tutti_tempo::TempoError>(())
/// ```
#[derive(Clone, Debug)]
pub struct TempoView<'a> {
    map: &'a TempoMap,
    rate: SampleRate,
    hint: Cursor,
}

impl<'a> TempoView<'a> {
    pub(crate) fn new(map: &'a TempoMap, rate: SampleRate) -> Self {
        Self {
            map,
            rate,
            hint: Cursor::default(),
        }
    }

    /// Returns the map this view reads.
    #[must_use]
    pub fn map(&self) -> &'a TempoMap {
        self.map
    }

    /// Returns the sample rate frames are counted at.
    #[must_use]
    pub fn sample_rate(&self) -> SampleRate {
        self.rate
    }

    /// Returns the time from beat 0 to `beat`, as [`TempoMap::seconds_at`] does.
    #[must_use]
    #[inline]
    pub fn seconds_at(&mut self, beat: Beat) -> Seconds {
        self.map.seconds_at_from(beat, &mut self.hint)
    }

    /// Returns the beat `seconds` after beat 0, as [`TempoMap::beat_at_seconds`] does.
    #[must_use]
    #[inline]
    pub fn beat_at_seconds(&mut self, seconds: Seconds) -> Beat {
        self.map.beat_at_seconds_from(seconds, &mut self.hint)
    }

    /// Returns the tempo at `beat`, as [`TempoMap::tempo_at`] does.
    #[must_use]
    #[inline]
    pub fn tempo_at(&mut self, beat: Beat) -> Bpm {
        self.map.tempo_at_from(beat, &mut self.hint)
    }

    /// Returns the rate of change of the tempo between two times, in BPM per second.
    ///
    /// The span is cut where the tempo point that contains `from` ends, so a sudden change of
    /// tempo (a step) is never counted as a slope. The result is exact for
    /// [`Transition::RampTime`](crate::Transition::RampTime); for
    /// [`Transition::RampBeats`](crate::Transition::RampBeats) it is the average over the span.
    /// It is zero for a step, an empty span or `to <= from`. Divide by the sample rate to get a
    /// per-sample increment such as CLAP's `tempo_inc`.
    ///
    /// The result is a bare `f64` because no unit covers a tempo's rate of change.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_tempo::{TempoMap, TempoPoint};
    /// use tutti_units::{Beat, Bpm, SampleRate, Seconds};
    ///
    /// // 120 to 180 BPM over four beats: 1.6 s, so 37.5 BPM per second.
    /// let map = TempoMap::new([
    ///     TempoPoint::ramp_time(Beat::ZERO, Bpm::new(120.0).unwrap()),
    ///     TempoPoint::step(Beat::new(4.0), Bpm::new(180.0).unwrap()),
    /// ])?;
    /// let slope = map.view(SampleRate::HZ_48000).tempo_slope(Seconds::ZERO, Seconds::new(1.6));
    /// assert!((slope - 37.5).abs() < 1e-9);
    /// # Ok::<(), tutti_tempo::TempoError>(())
    /// ```
    #[must_use]
    #[inline]
    pub fn tempo_slope(&mut self, from: Seconds, to: Seconds) -> f64 {
        self.map.tempo_slope_from(from, to, &mut self.hint)
    }

    /// Returns the tempo at `frame`, exactly on the curve (not the average over a
    /// [`TempoCell`]).
    #[must_use]
    #[inline]
    pub fn tempo_at_frame(&mut self, frame: Frame) -> Bpm {
        let seconds = Seconds::new(frame.get() as f64 / self.rate.get());
        self.map.tempo_at_seconds_from(seconds, &mut self.hint)
    }

    /// Returns the beat at `frame`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_tempo::TempoMap;
    /// use tutti_units::{Beat, Bpm, Frame, SampleRate};
    ///
    /// let map = TempoMap::constant(Bpm::new(120.0).unwrap());
    /// let mut view = map.view(SampleRate::HZ_48000);
    /// assert_eq!(view.beat_at_frame(Frame::new(24_000)), Beat::new(1.0));
    /// ```
    #[must_use]
    #[inline]
    pub fn beat_at_frame(&mut self, frame: Frame) -> Beat {
        let seconds = Seconds::new(frame.get() as f64 / self.rate.get());
        self.beat_at_seconds(seconds)
    }

    /// Returns the first frame at or after `beat`.
    ///
    /// A beat within [`FRAME_TOLERANCE`](crate::FRAME_TOLERANCE) of a frame is on it (see
    /// [`first_frame_at_or_after`](crate::first_frame_at_or_after)), and a beat before frame 0
    /// gives frame 0. The tolerance is an absolute figure in frames, so it can only separate
    /// frames while the frame count is below 2^32 (about 24.8 hours at 48 kHz, 6.2 hours at
    /// 192 kHz); after that the result can be one frame off. [`FRAME_TOLERANCE`](crate::FRAME_TOLERANCE)
    /// gives a second limit, on the beat.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_tempo::TempoMap;
    /// use tutti_units::{Beat, Bpm, Frame, SampleRate};
    ///
    /// let map = TempoMap::constant(Bpm::new(120.0).unwrap());
    /// let mut view = map.view(SampleRate::HZ_48000);
    /// assert_eq!(view.frame_at_or_after(Beat::new(1.0)), Frame::new(24_000));
    /// // A beat a little after a frame falls on the next frame.
    /// assert_eq!(view.frame_at_or_after(Beat::new(1.0001)), Frame::new(24_003));
    /// ```
    #[must_use]
    #[inline]
    pub fn frame_at_or_after(&mut self, beat: Beat) -> Frame {
        self.map
            .frame_at_or_after_from(beat, self.rate, &mut self.hint)
    }

    /// Returns the number of frames from beat `from` to beat `to`, negative when `to` is before
    /// `from`.
    ///
    /// The result is the first whole frame at or after the span (see
    /// [`first_frame_at_or_after`](crate::first_frame_at_or_after)). The tempo may change
    /// anywhere in the span; it is integrated, not read at an end.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_tempo::TempoMap;
    /// use tutti_units::{Beat, Bpm, SampleRate};
    ///
    /// let map = TempoMap::constant(Bpm::new(120.0).unwrap());
    /// let mut view = map.view(SampleRate::HZ_48000);
    /// assert_eq!(view.frames_between(Beat::ZERO, Beat::new(4.0)).get(), 96_000);
    /// assert_eq!(view.frames_between(Beat::new(4.0), Beat::ZERO).get(), -96_000);
    /// ```
    #[must_use]
    #[inline]
    pub fn frames_between(&mut self, from: Beat, to: Beat) -> FrameOffset {
        let ahead = (self.seconds_at(to).get() - self.seconds_at(from).get()) * self.rate.get();
        FrameOffset::new(crate::first_frame_at_or_after(ahead))
    }

    /// Returns the first frame at or after `frame` on which a tempo point of the map takes
    /// effect (a step, or the start or end of a ramp), or `None` when there is none left.
    ///
    /// The first point, at beat 0, is not a change. A renderer can cut a block here, because
    /// from this frame on the tempo is that of the next point. A point that falls between two
    /// frames takes effect on the next one.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_tempo::{TempoMap, TempoPoint};
    /// use tutti_units::{Beat, Bpm, Frame, SampleRate};
    ///
    /// let map = TempoMap::new([
    ///     TempoPoint::step(Beat::ZERO, Bpm::new(120.0).unwrap()),
    ///     TempoPoint::step(Beat::new(4.0), Bpm::new(180.0).unwrap()),
    /// ])?;
    /// let mut view = map.view(SampleRate::HZ_48000);
    /// assert_eq!(view.next_change(Frame::ZERO), Some(Frame::new(96_000)));
    /// assert_eq!(view.next_change(Frame::new(96_001)), None);
    /// # Ok::<(), tutti_tempo::TempoError>(())
    /// ```
    #[must_use]
    #[inline]
    pub fn next_change(&mut self, frame: Frame) -> Option<Frame> {
        self.map.next_change_from(frame, self.rate, &mut self.hint)
    }

    /// Returns the stretch of frames around `frame` that can be played at one constant tempo.
    ///
    /// The cell ends at the next multiple of `grid` frames or at the next tempo point
    /// ([`next_change`](Self::next_change)), whichever comes first, and starts at the previous
    /// multiple or the point's frame, whichever is later. After a point the cells go back to
    /// the same multiples of `grid`.
    ///
    /// Inside a step the cell's tempo is exactly the step's tempo. During a ramp it is the
    /// average tempo over the cell (the straight line between the ramp's beats at the two ends
    /// of the cell), which differs from the true curve by a small fraction of a frame that
    /// shrinks with the square of `grid` (about 0.04 frames for a ramp from 60 to 240 BPM over
    /// 8 beats at a grid of 128).
    ///
    /// The result depends only on the map, the rate, `frame` and `grid`, never on where your
    /// blocks begin and end, so the same frame gives the same cell at any buffer size. To stop
    /// sooner (a command on a frame), stop inside the cell and carry on with the same cell.
    ///
    /// # Examples
    ///
    /// ```
    /// use core::num::NonZeroU64;
    /// use tutti_tempo::{TempoMap, TempoPoint};
    /// use tutti_units::{Beat, Bpm, Frame, SampleRate};
    ///
    /// let map = TempoMap::new([
    ///     TempoPoint::step(Beat::ZERO, Bpm::new(120.0).unwrap()),
    ///     TempoPoint::step(Beat::new(4.0), Bpm::new(180.0).unwrap()),
    /// ])?;
    /// let mut view = map.view(SampleRate::HZ_48000);
    /// let cell = view.cell_at(Frame::new(95_000), NonZeroU64::new(7_000).unwrap());
    /// // The grid would end the cell at 98 000; the tempo change at 96 000 comes first.
    /// assert_eq!((cell.start, cell.end), (Frame::new(91_000), Frame::new(96_000)));
    /// assert_eq!(cell.tempo, Bpm::new(120.0).unwrap());
    /// # Ok::<(), tutti_tempo::TempoError>(())
    /// ```
    #[must_use]
    pub fn cell_at(&mut self, frame: Frame, grid: NonZeroU64) -> TempoCell {
        let rate = self.rate;
        let (seg, cut, next_cut) = self.map.by_frame(frame, rate, &mut self.hint);
        let on_grid = frame.get() / grid * grid.get();
        let start = on_grid.max(cut);
        let end = on_grid
            .saturating_add(grid.get())
            .min(next_cut.unwrap_or(u64::MAX));
        let (law, bpm0) = (seg.law, seg.bpm0);
        let b0 = self.beat_at_frame(Frame::new(start)).get();
        let tempo = match law {
            Law::Step => bpm0,
            // The map's beat at both ends, not this segment's closed form: a
            // segment shorter than a frame ends inside its last cell, and its
            // form past that point is not the map's.
            Law::Time { .. } | Law::Beats { .. } => {
                let chord = (self.beat_at_frame(Frame::new(end)).get() - b0) * 60.0 * rate.get()
                    / (end - start).max(1) as f64;
                Bpm::new(chord).unwrap_or(bpm0)
            }
        };
        TempoCell {
            start: Frame::new(start),
            end: Frame::new(end),
            beat: Beat::new(b0),
            tempo,
        }
    }
}
