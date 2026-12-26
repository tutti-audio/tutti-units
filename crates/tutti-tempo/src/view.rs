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

/// A [`TempoMap`] at one sample rate, for answering questions in frames.
///
/// The *sample rate* is the number of frames in a second. Frames are counted from beat 0.
///
/// A view remembers where it found the last answer. Audio code that asks about one frame after
/// another is therefore faster than with the map itself, and gets the same answers. This is why
/// the questions take `&mut self`.
///
/// Making a view allocates nothing. It borrows the map.
///
/// # Examples
///
/// ```
/// use tutti_tempo::{TempoMap, TempoPoint};
/// use tutti_units::{Beat, Bpm, Frame, SampleRate, Seconds};
///
/// let map = TempoMap::new([
///     TempoPoint::step(Beat::ZERO, Bpm::new(120.0).unwrap()),
///     TempoPoint::step(Beat::new(4.0), Bpm::new(180.0).unwrap()),
/// ])?;
/// let mut view = map.view(SampleRate::HZ_48000);
/// assert_eq!(view.frame_at_or_after(Beat::new(4.0)), Frame::new(96_000));
/// assert_eq!(view.beat_at_frame(Frame::new(96_000)), Beat::new(4.0));
///
/// // Four beats at 120 per minute take 2 s; from there the tempo is 180.
/// assert_eq!(view.seconds_at(Beat::new(4.0)), Seconds::new(2.0));
/// assert_eq!(view.beat_at_seconds(Seconds::new(2.0)), Beat::new(4.0));
/// assert_eq!(view.tempo_at(Beat::new(4.0)), Bpm::new(180.0).unwrap());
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

    /// Returns the map of this view.
    #[must_use]
    pub fn map(&self) -> &'a TempoMap {
        self.map
    }

    /// Returns the sample rate of this view.
    #[must_use]
    pub fn sample_rate(&self) -> SampleRate {
        self.rate
    }

    /// Returns the time from beat 0 to `beat`, as [`TempoMap::seconds_at`] does.
    ///
    /// See [`TempoView`](Self#examples) for an example.
    #[must_use]
    #[inline]
    pub fn seconds_at(&mut self, beat: Beat) -> Seconds {
        self.map.seconds_at_from(beat, &mut self.hint)
    }

    /// Returns the beat at `seconds`, as [`TempoMap::beat_at_seconds`] does.
    ///
    /// See [`TempoView`](Self#examples) for an example.
    #[must_use]
    #[inline]
    pub fn beat_at_seconds(&mut self, seconds: Seconds) -> Beat {
        self.map.beat_at_seconds_from(seconds, &mut self.hint)
    }

    /// Returns the tempo at `beat`, as [`TempoMap::tempo_at`] does.
    ///
    /// See [`TempoView`](Self#examples) for an example.
    #[must_use]
    #[inline]
    pub fn tempo_at(&mut self, beat: Beat) -> Bpm {
        self.map.tempo_at_from(beat, &mut self.hint)
    }

    /// Returns how fast the tempo is changing between two times, in BPM per second.
    ///
    /// A jump in tempo never counts as a slope: the span stops where the point containing `from`
    /// ends. The result is exact for [`Transition::RampTime`](crate::Transition::RampTime), and an
    /// average over the span for [`Transition::RampBeats`](crate::Transition::RampBeats). It is
    /// zero for a step, an empty span or `to <= from`.
    ///
    /// Divide by the sample rate for an increase per sample, such as CLAP's `tempo_inc`. No unit
    /// type covers this quantity, so it is a bare `f64`.
    ///
    /// # Examples
    ///
    /// A ramp from 120 to 180 over four beats lasts 1.6 s, so it gains 37.5 each second:
    ///
    /// ```
    /// use tutti_tempo::{TempoMap, TempoPoint};
    /// use tutti_units::{Beat, Bpm, SampleRate, Seconds};
    ///
    /// let map = TempoMap::new([
    ///     TempoPoint::ramp_time(Beat::ZERO, Bpm::new(120.0).unwrap()),
    ///     TempoPoint::step(Beat::new(4.0), Bpm::new(180.0).unwrap()),
    /// ])?;
    /// let mut view = map.view(SampleRate::HZ_48000);
    /// let slope = view.tempo_slope(Seconds::ZERO, Seconds::new(1.6));
    /// assert!((slope - 37.5).abs() < 1e-9);
    /// # Ok::<(), tutti_tempo::TempoError>(())
    /// ```
    #[must_use]
    #[inline]
    pub fn tempo_slope(&mut self, from: Seconds, to: Seconds) -> f64 {
        self.map.tempo_slope_from(from, to, &mut self.hint)
    }

    /// Returns the tempo at `frame`, exactly on the curve.
    ///
    /// A [`TempoCell`] has instead the average over its frames.
    ///
    /// # Examples
    ///
    /// Half way in time through a ramp from 120 to 180 that lasts 1.6 s:
    ///
    /// ```
    /// use tutti_tempo::{TempoMap, TempoPoint};
    /// use tutti_units::{Beat, Bpm, Frame, SampleRate};
    ///
    /// let map = TempoMap::new([
    ///     TempoPoint::ramp_time(Beat::ZERO, Bpm::new(120.0).unwrap()),
    ///     TempoPoint::step(Beat::new(4.0), Bpm::new(180.0).unwrap()),
    /// ])?;
    /// let mut view = map.view(SampleRate::HZ_48000);
    /// let tempo = view.tempo_at_frame(Frame::new(38_400)); // 0.8 s
    /// assert!((tempo.get() - 150.0).abs() < 1e-9);
    /// # Ok::<(), tutti_tempo::TempoError>(())
    /// ```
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
    /// A beat before frame 0 gives frame 0. A beat within
    /// [`FRAME_TOLERANCE`](crate::FRAME_TOLERANCE) of a frame is on that frame.
    ///
    /// # Long sessions
    ///
    /// The tolerance can tell frames apart only while the frame number is below 2^32. That is about
    /// 24.8 hours at 48 kHz, or 6.2 hours at 192 kHz. After that the result can be one frame off.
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

    /// Returns the number of frames from beat `from` to beat `to`.
    ///
    /// It is negative when `to` is before `from`, and rounds up as [`first_frame_at_or_after`]
    /// does. The tempo may change anywhere between the two beats.
    ///
    /// [`first_frame_at_or_after`]: crate::first_frame_at_or_after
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

    /// Returns the first frame at or after `frame` where a point of the map takes effect.
    ///
    /// A point is where the tempo jumps, or where a ramp starts or ends. The one at beat 0 does not
    /// count. A point between two frames takes effect on the second. Returns `None` if there are no
    /// more points.
    ///
    /// A renderer can cut its block at this frame.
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

    /// Returns the stretch of frames around `frame` to play at one tempo.
    ///
    /// Use it to drive code that cannot follow a ramp. You choose `grid`, the longest a cell may
    /// be, in frames. Cells end at every multiple of `grid` and at every point of the map
    /// ([`next_change`](Self::next_change)).
    ///
    /// # Examples
    ///
    /// A tempo change at frame 96 000 cuts a cell short:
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
    /// assert_eq!((cell.start, cell.end), (Frame::new(91_000), Frame::new(96_000)));
    /// assert_eq!(cell.tempo, Bpm::new(120.0).unwrap());
    /// # Ok::<(), tutti_tempo::TempoError>(())
    /// ```
    ///
    /// # The tempo of a cell
    ///
    /// Where the tempo is steady, the cell has exactly that tempo. During a ramp it has the average
    /// over its frames, so that the beat is right at both ends.
    ///
    /// Between the ends the beat is off by a small fraction of a frame, which shrinks with the
    /// square of `grid`. A ramp from 60 to 240 over 8 beats is about 0.04 frames off at a grid of
    /// 128.
    ///
    /// # Blocks
    ///
    /// The cell depends only on the map, the rate, `frame` and `grid`. So a ramp gives the same
    /// cells at any buffer size. To stop inside a cell, stop there and later carry on with the same
    /// cell.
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
