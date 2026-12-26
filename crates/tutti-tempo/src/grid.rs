use crate::TempoSegment;
use tutti_units::{Beat, Bpm, Frame, SampleRate};

/// A short stretch of frames that plays at one tempo.
///
/// [`TempoView::cell_at`](crate::TempoView::cell_at) returns it. The frames are `start..end`.
/// Where the map's tempo is steady, the cell has that tempo. In a ramp it has the average over
/// its frames.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TempoCell {
    /// The first frame of the cell.
    pub start: Frame,
    /// The first frame after the cell, where the next one starts.
    pub end: Frame,
    /// The beat at `start`, from the map.
    pub beat: Beat,
    /// The one tempo of the cell.
    pub tempo: Bpm,
}

impl TempoCell {
    /// Returns the beat at `frame`, at the cell's tempo.
    ///
    /// It is meant for a `frame` in `start..=end`. Outside that, the same tempo carries on.
    ///
    /// # Examples
    ///
    /// ```
    /// use core::num::NonZeroU64;
    /// use tutti_tempo::TempoMap;
    /// use tutti_units::{Beat, Bpm, Frame, SampleRate};
    ///
    /// let rate = SampleRate::HZ_48000;
    /// let map = TempoMap::constant(Bpm::new(120.0).unwrap());
    /// let grid = NonZeroU64::new(24_000).unwrap();
    /// let cell = map.view(rate).cell_at(Frame::new(30_000), grid);
    /// assert_eq!(cell.beat_at(Frame::new(48_000), rate), Beat::new(2.0));
    /// ```
    #[must_use]
    pub fn beat_at(&self, frame: Frame, rate: SampleRate) -> Beat {
        TempoSegment::new(self.start, self.beat, self.tempo, rate).beat_at(frame)
    }
}
