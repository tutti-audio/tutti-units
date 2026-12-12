use crate::TempoSegment;
use tutti_units::{Beat, Bpm, Frame, SampleRate};

/// A constant-tempo stretch of frames `start..end` inside one segment of a map.
///
/// In a step segment the tempo is the segment's own, to the bit, so a reader
/// that restarts when the tempo changes restarts only at a real change. In a
/// ramp it is the chord between the map's beats on `start` and `end`, which
/// differs from cell to cell: that is the ramp, not noise, and a reader that
/// restarts on a tempo change restarts once per cell for as long as the ramp
/// lasts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TempoCell {
    /// First frame of the cell.
    pub start: Frame,
    /// First frame of the next cell.
    pub end: Frame,
    /// The map's beat on `start`.
    pub beat: Beat,
    /// The cell's constant tempo.
    pub tempo: Bpm,
}

impl TempoCell {
    /// The beat on `frame` by the cell's constant tempo. Meant for `frame` in
    /// `start..=end`; outside it the line continues.
    #[must_use]
    pub fn beat_at(&self, frame: Frame, rate: SampleRate) -> Beat {
        TempoSegment::new(self.start, self.beat, self.tempo, rate).beat_at(frame)
    }
}
