use crate::TempoSegment;
use tutti_units::{Beat, Bpm, Frame, SampleRate};

/// A stretch of frames `start..end` played at one constant tempo, as returned by
/// [`TempoView::cell_at`](crate::TempoView::cell_at).
///
/// Inside a step the tempo is exactly the step's tempo. Inside a ramp it is the average tempo
/// over the cell, so it differs from one cell to the next.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TempoCell {
    /// The first frame of the cell.
    pub start: Frame,
    /// The first frame after the cell, which is the next cell's `start`.
    pub end: Frame,
    /// The beat at `start`, from the map.
    pub beat: Beat,
    /// The cell's constant tempo.
    pub tempo: Bpm,
}

impl TempoCell {
    /// Returns the beat at `frame` at the cell's constant tempo.
    ///
    /// Meant for a `frame` in `start..=end`; outside it, the same constant tempo is
    /// extended.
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
    /// let cell = map.view(rate).cell_at(Frame::new(30_000), NonZeroU64::new(24_000).unwrap());
    /// assert_eq!(cell.beat_at(Frame::new(48_000), rate), Beat::new(2.0));
    /// ```
    #[must_use]
    pub fn beat_at(&self, frame: Frame, rate: SampleRate) -> Beat {
        TempoSegment::new(self.start, self.beat, self.tempo, rate).beat_at(frame)
    }
}
