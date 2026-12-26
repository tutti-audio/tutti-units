use crate::error::TempoError;
use crate::first_frame_at_or_after;
use crate::point::{TempoPoint, Transition};
use crate::segment::Seg;
use alloc::vec::Vec;
use tutti_units::{Beat, BeatDuration, Bpm, Frame, PlaybackRate, SampleRate, Seconds};

/// The tempo changes of a piece, for converting between beats, seconds and frames.
///
/// Build one with [`new`](Self::new), or with [`constant`](Self::constant) for a single tempo. For
/// questions in frames, take a [`view`](Self::view).
///
/// # Examples
///
/// Four beats at 120 beats per minute last two seconds:
///
/// ```
/// use tutti_tempo::{TempoMap, TempoPoint};
/// use tutti_units::{Beat, Bpm, Seconds};
///
/// let map = TempoMap::new([
///     TempoPoint::step(Beat::ZERO, Bpm::new(120.0).unwrap()),
///     TempoPoint::step(Beat::new(4.0), Bpm::new(180.0).unwrap()),
/// ])?;
/// assert_eq!(map.seconds_at(Beat::new(4.0)), Seconds::new(2.0));
/// # Ok::<(), tutti_tempo::TempoError>(())
/// ```
///
/// # Memory
///
/// Building a map allocates. Asking it a question does not, and neither does
/// [`set_constant`](Self::set_constant).
#[derive(Clone, Debug, PartialEq)]
pub struct TempoMap {
    pts: Vec<TempoPoint>,
    segs: Vec<Seg>,
}

// A map is written as its points, in order, and read back through `TempoMap::new`, so a
// point list that `new` refuses is refused on reading, with its reason.
#[cfg(feature = "serde")]
mod serde_map {
    use super::TempoMap;
    use crate::point::TempoPoint;
    use alloc::vec::Vec;
    use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};

    #[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
    impl Serialize for TempoMap {
        fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
            self.pts.serialize(s)
        }
    }

    #[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
    impl<'de> Deserialize<'de> for TempoMap {
        fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
            Self::new(Vec::<TempoPoint>::deserialize(d)?).map_err(D::Error::custom)
        }
    }
}

/// The tempo a segment out of a point with `transition` reaches at the beat of
/// `next`: the ramp's own end, else `next`'s tempo.
fn reached(transition: Transition, next: &TempoPoint) -> Bpm {
    match transition {
        Transition::RampTime { end } | Transition::RampBeats { end } => end.unwrap_or(next.tempo),
        Transition::Step => next.tempo,
    }
}

/// The position where the last lookup was found, kept by a [`TempoView`](crate::TempoView).
/// Nearby questions find the same or the next segment; a wrong guess costs one binary search
/// and never changes a result.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Cursor(usize);

impl TempoMap {
    /// Creates a map with one tempo from beat 0 on.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_tempo::TempoMap;
    /// use tutti_units::{Beat, Bpm, Seconds};
    ///
    /// let map = TempoMap::constant(Bpm::new(120.0).unwrap());
    /// assert_eq!(map.seconds_at(Beat::new(4.0)), Seconds::new(2.0));
    /// assert_eq!(map.beat_at_seconds(Seconds::new(1.0)), Beat::new(2.0));
    /// ```
    #[expect(
        clippy::missing_panics_doc,
        reason = "a Bpm is at least the smallest normal f64, so one step from beat 0 always builds"
    )]
    pub fn constant(tempo: Bpm) -> Self {
        Self::new([TempoPoint::step(Beat::ZERO, tempo)]).expect(
            "a Bpm is at least the smallest normal f64, so one step from beat 0 is representable",
        )
    }

    /// Replaces every point by the one tempo `tempo`.
    ///
    /// The map is then as [`constant`](Self::constant) would build it. It reuses its memory and
    /// never allocates or frees, so an audio callback that learns the tempo of each block can call
    /// it.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_tempo::TempoMap;
    /// use tutti_units::Bpm;
    ///
    /// let mut map = TempoMap::constant(Bpm::new(120.0).unwrap());
    /// map.set_constant(Bpm::new(90.0).unwrap());
    /// assert_eq!(map, TempoMap::constant(Bpm::new(90.0).unwrap()));
    /// ```
    pub fn set_constant(&mut self, tempo: Bpm) {
        let point = TempoPoint::step(Beat::ZERO, tempo);
        // A map has at least one point and one segment, so there is room for one of each.
        self.pts.clear();
        self.pts.push(point);
        self.segs.clear();
        self.segs.push(Seg::new(
            point.beat,
            Seconds::new(0.0),
            tempo,
            tempo.get() / 60.0,
            point.transition,
            BeatDuration::new(f64::INFINITY),
        ));
    }

    /// Creates a map from `points`, in increasing order of beat.
    ///
    /// The first point is at beat 0 and the last one is a step. Allocates.
    ///
    /// # Errors
    ///
    /// Returns a [`TempoError`] if:
    ///
    /// - there are no points;
    /// - the first point is not at beat 0;
    /// - a beat is not finite, or not later than the one before;
    /// - the last point is a ramp;
    /// - an `f64` cannot hold the time between two points.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_tempo::{TempoError, TempoMap, TempoPoint};
    /// use tutti_units::{Beat, Bpm};
    ///
    /// let late = TempoPoint::step(Beat::new(1.0), Bpm::new(120.0).unwrap());
    /// assert_eq!(TempoMap::new([late]), Err(TempoError::FirstNotAtZero));
    /// ```
    pub fn new(points: impl IntoIterator<Item = TempoPoint>) -> Result<Self, TempoError> {
        let mut pts: Vec<TempoPoint> = points.into_iter().collect();
        let first = pts.first().ok_or(TempoError::Empty)?;
        if first.beat.get() != 0.0 {
            return Err(TempoError::FirstNotAtZero);
        }
        for (i, p) in pts.iter().enumerate() {
            if i > 0 && !(p.beat.get().is_finite() && p.beat > pts[i - 1].beat) {
                return Err(TempoError::BadOrder(i));
            }
        }
        if pts.last().is_some_and(|p| p.transition != Transition::Step) {
            return Err(TempoError::RampWithoutEnd);
        }
        // One representation per map: a ramp's end equal to the next tempo is
        // no end. The last point is a step, so no ramp is left without a next.
        for i in 1..pts.len() {
            let next = pts[i].tempo;
            if let Transition::RampTime { end } | Transition::RampBeats { end } =
                &mut pts[i - 1].transition
                && *end == Some(next)
            {
                *end = None;
            }
        }
        // Anchors: a Neumaier-compensated running sum of segment durations, so
        // a map of 10^5 points keeps the error of one addition, not of 10^5.
        let mut segs = Vec::with_capacity(pts.len());
        let (mut sum, mut comp) = (0.0f64, 0.0f64);
        for (i, p) in pts.iter().enumerate() {
            let (r1, db) = match pts.get(i + 1) {
                Some(n) => (reached(p.transition, n).get() / 60.0, n.beat - p.beat),
                None => (p.tempo.get() / 60.0, BeatDuration::new(f64::INFINITY)),
            };
            let s = Seg::new(
                p.beat,
                Seconds::new(sum + comp),
                p.tempo,
                r1,
                p.transition,
                db,
            );
            if i + 1 < pts.len() {
                if !s.is_sound(db) {
                    return Err(TempoError::Unrepresentable(i));
                }
                // The compensated sum's own arithmetic is on the raw seconds.
                let dsec = s.dsec.get();
                let t = sum + dsec;
                comp += if sum.abs() >= dsec.abs() {
                    (sum - t) + dsec
                } else {
                    (dsec - t) + sum
                };
                sum = t;
                if !(sum + comp).is_finite() {
                    return Err(TempoError::Unrepresentable(i));
                }
            }
            segs.push(s);
        }
        Ok(Self { pts, segs })
    }

    /// Returns a copy that plays `factor` times as fast.
    ///
    /// Every tempo is multiplied by `factor`, including the end of each ramp. Points keep their
    /// beats and their kind of [`Transition`]. The time of every beat, before beat 0 too, is
    /// divided by `factor`. Allocates.
    ///
    /// # Errors
    ///
    /// - [`TempoError::TempoOutOfRange`] if a tempo times `factor` is not a [`Bpm`]. Nothing is
    ///   limited to the range.
    /// - [`TempoError::Unrepresentable`] if the time between two points then gets too long or too
    ///   short for an `f64`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_tempo::TempoMap;
    /// use tutti_units::{Beat, Bpm, PlaybackRate, Seconds};
    ///
    /// let map = TempoMap::constant(Bpm::new(120.0).unwrap());
    /// let faster = map.scaled(PlaybackRate::new(1.25).unwrap())?;
    /// assert_eq!(faster.constant_tempo(), Bpm::new(150.0));
    /// assert_eq!(faster.seconds_at(Beat::new(5.0)), Seconds::new(2.0));
    /// # Ok::<(), tutti_tempo::TempoError>(())
    /// ```
    pub fn scaled(&self, factor: PlaybackRate) -> Result<Self, TempoError> {
        let mut points = self.pts.clone();
        for (i, point) in points.iter_mut().enumerate() {
            let scale = |tempo: Bpm| {
                Bpm::new(tempo.get() * factor.get()).ok_or(TempoError::TempoOutOfRange(i))
            };
            point.tempo = scale(point.tempo)?;
            if let Transition::RampTime { end } | Transition::RampBeats { end } =
                &mut point.transition
            {
                *end = end.map(scale).transpose()?;
            }
        }
        Self::new(points)
    }

    /// Returns the points of the map, in order of beat.
    #[must_use]
    pub fn points(&self) -> &[TempoPoint] {
        &self.pts
    }

    /// Returns the beat of the first point after `beat`, or `None` if there is none.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_tempo::{TempoMap, TempoPoint};
    /// use tutti_units::{Beat, Bpm};
    ///
    /// let map = TempoMap::new([
    ///     TempoPoint::step(Beat::ZERO, Bpm::new(120.0).unwrap()),
    ///     TempoPoint::step(Beat::new(4.0), Bpm::new(180.0).unwrap()),
    /// ])?;
    /// assert_eq!(map.point_after(Beat::ZERO), Some(Beat::new(4.0)));
    /// assert_eq!(map.point_after(Beat::new(4.0)), None);
    /// # Ok::<(), tutti_tempo::TempoError>(())
    /// ```
    #[must_use]
    pub fn point_after(&self, beat: Beat) -> Option<Beat> {
        self.pts
            .get(self.pts.partition_point(|p| p.beat.get() <= beat.get()))
            .map(|p| p.beat)
    }

    /// Returns the tempo if the map has exactly one point, otherwise `None`.
    ///
    /// It helps code that cannot follow changes of tempo.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_tempo::TempoMap;
    /// use tutti_units::Bpm;
    ///
    /// let tempo = Bpm::new(120.0).unwrap();
    /// assert_eq!(TempoMap::constant(tempo).constant_tempo(), Some(tempo));
    /// ```
    #[must_use]
    pub fn constant_tempo(&self) -> Option<Bpm> {
        match self.pts.as_slice() {
            [only] => Some(only.tempo),
            _ => None,
        }
    }

    /// The segment holding `x` by `key` (`beat0` or `sec0`), starting from the
    /// hint. Segment `i` holds `key(i) <= x < key(i + 1)`; below the first it is
    /// the first.
    #[inline]
    fn locate<T: PartialOrd + Copy>(
        &self,
        key: impl Fn(&Seg) -> T,
        x: T,
        hint: &mut Cursor,
    ) -> usize {
        let holds =
            |i: usize| key(&self.segs[i]) <= x && self.segs.get(i + 1).is_none_or(|n| x < key(n));
        let h = hint.0.min(self.segs.len() - 1);
        let i = if holds(h) {
            h
        } else if h + 1 < self.segs.len() && holds(h + 1) {
            h + 1
        } else {
            self.segs.partition_point(|s| key(s) <= x).saturating_sub(1)
        };
        hint.0 = i;
        i
    }

    fn by_beat(&self, beat: Beat, hint: &mut Cursor) -> &Seg {
        &self.segs[self.locate(|s| s.beat0, beat, hint)]
    }

    fn by_sec(&self, sec: Seconds, hint: &mut Cursor) -> &Seg {
        &self.segs[self.locate(|s| s.sec0, sec, hint)]
    }

    /// The segment that owns `frame`, with the frame where it starts and the
    /// frame where the next one does. A point's frame is the first frame at or
    /// after its time ([`first_frame_at_or_after`]); that frame and the ones
    /// after it belong to the point.
    pub(crate) fn by_frame(
        &self,
        frame: Frame,
        rate: SampleRate,
        hint: &mut Cursor,
    ) -> (&Seg, u64, Option<u64>) {
        let cut = |s: &Seg| first_frame_at_or_after(s.sec0.get() * rate.get()).max(0) as u64;
        let i = self.locate(cut, frame.get(), hint);
        (
            &self.segs[i],
            cut(&self.segs[i]),
            self.segs.get(i + 1).map(cut),
        )
    }

    /// Returns the time from beat 0 to `beat`.
    ///
    /// It is negative before beat 0, where the first tempo applies. A [`view`](Self::view) gives
    /// the same answers faster when you ask about nearby beats one after another.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_tempo::TempoMap;
    /// use tutti_units::{Beat, Bpm, Seconds};
    ///
    /// let map = TempoMap::constant(Bpm::new(120.0).unwrap());
    /// assert_eq!(map.seconds_at(Beat::new(4.0)), Seconds::new(2.0));
    /// assert_eq!(map.seconds_at(Beat::new(-2.0)), Seconds::new(-1.0));
    /// ```
    #[must_use]
    pub fn seconds_at(&self, beat: Beat) -> Seconds {
        self.seconds_at_from(beat, &mut Cursor::default())
    }

    #[inline]
    pub(crate) fn seconds_at_from(&self, beat: Beat, hint: &mut Cursor) -> Seconds {
        let s = self.by_beat(beat, hint);
        s.sec0 + s.sec_in(beat - s.beat0)
    }

    /// Returns the beat that plays `seconds` after beat 0.
    ///
    /// It is the inverse of [`seconds_at`](Self::seconds_at).
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_tempo::TempoMap;
    /// use tutti_units::{Beat, Bpm, Seconds};
    ///
    /// let map = TempoMap::constant(Bpm::new(120.0).unwrap());
    /// assert_eq!(map.beat_at_seconds(Seconds::new(1.0)), Beat::new(2.0));
    /// ```
    #[must_use]
    pub fn beat_at_seconds(&self, seconds: Seconds) -> Beat {
        self.beat_at_seconds_from(seconds, &mut Cursor::default())
    }

    #[inline]
    pub(crate) fn beat_at_seconds_from(&self, seconds: Seconds, hint: &mut Cursor) -> Beat {
        let s = self.by_sec(seconds, hint);
        s.beat0 + s.beat_in(seconds - s.sec0)
    }

    /// Returns the tempo at `beat`.
    ///
    /// On the beat of a point, that point's tempo applies.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_tempo::{TempoMap, TempoPoint};
    /// use tutti_units::{Beat, Bpm};
    ///
    /// let map = TempoMap::new([
    ///     TempoPoint::step(Beat::ZERO, Bpm::new(120.0).unwrap()),
    ///     TempoPoint::step(Beat::new(4.0), Bpm::new(180.0).unwrap()),
    /// ])?;
    /// assert_eq!(map.tempo_at(Beat::new(3.9)), Bpm::new(120.0).unwrap());
    /// assert_eq!(map.tempo_at(Beat::new(4.0)), Bpm::new(180.0).unwrap());
    /// # Ok::<(), tutti_tempo::TempoError>(())
    /// ```
    #[must_use]
    pub fn tempo_at(&self, beat: Beat) -> Bpm {
        self.tempo_at_from(beat, &mut Cursor::default())
    }

    #[inline]
    pub(crate) fn tempo_at_from(&self, beat: Beat, hint: &mut Cursor) -> Bpm {
        let s = self.by_beat(beat, hint);
        s.bpm_at_beat(beat - s.beat0)
    }

    #[inline]
    pub(crate) fn tempo_at_seconds_from(&self, seconds: Seconds, hint: &mut Cursor) -> Bpm {
        let s = self.by_sec(seconds, hint);
        s.bpm_at_sec(seconds - s.sec0)
    }

    #[inline]
    pub(crate) fn tempo_slope_from(&self, from: Seconds, to: Seconds, hint: &mut Cursor) -> f64 {
        let s = self.by_sec(from, hint);
        let ds0 = from - s.sec0;
        let ds1 = (to - s.sec0).min(s.dsec);
        let span = (ds1 - ds0).get();
        // `is_nan` too: a NaN span is no span.
        if span.is_nan() || span <= 0.0 {
            return 0.0;
        }
        (s.bpm_at_sec(ds1).get() - s.bpm_at_sec(ds0).get()) / span
    }

    #[inline]
    pub(crate) fn frame_at_or_after_from(
        &self,
        beat: Beat,
        rate: SampleRate,
        hint: &mut Cursor,
    ) -> Frame {
        let frames = self.seconds_at_from(beat, hint).get() * rate.get();
        Frame::new(first_frame_at_or_after(frames).max(0) as u64)
    }

    #[inline]
    pub(crate) fn next_change_from(
        &self,
        frame: Frame,
        rate: SampleRate,
        hint: &mut Cursor,
    ) -> Option<Frame> {
        let (seg, start, next) = self.by_frame(frame, rate, hint);
        // Only the first segment starts at beat 0, and that is not a change.
        if start == frame.get() && seg.beat0 != Beat::ZERO {
            return Some(frame);
        }
        next.map(Frame::new)
    }
}
