//! [`LoopRange`]: a region of the timeline a playhead wraps at, never empty or
//! reversed.

use tutti_units::{Beat, BeatDuration};

/// A loop region on the timeline: `start..end`, guaranteed finite, non-empty
/// and correctly ordered.
///
/// The check lives in the constructor ([`TryFrom<Range<Beat>>`], which names
/// the reason a region is refused as a [`TryFromLoopRangeError`]; [`new`](Self::new)
/// is the same check as an `Option`), so a consumer holding one of these needs
/// no `end > start` guard of its own, and `wrap` relies on exactly that.
///
/// ```
/// use tutti_tempo::LoopRange;
/// use tutti_units::Beat;
///
/// let region = LoopRange::new(Beat::new(4.0), Beat::new(8.0)).unwrap();
/// // Past the end a beat wraps back, keeping its overshoot.
/// assert_eq!(region.wrap(Beat::new(9.5)), Beat::new(5.5));
/// // An empty or reversed region is no region.
/// assert!(LoopRange::new(Beat::new(8.0), Beat::new(8.0)).is_none());
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LoopRange {
    start: Beat,
    end: Beat,
}

/// Why a [`LoopRange`] was refused. A beat is the raw the region was given.
#[derive(Clone, Copy, Debug, PartialEq, thiserror::Error)]
pub enum TryFromLoopRangeError {
    /// A bound is NaN or infinite.
    #[error("a loop's bounds must be finite beats, not {}..{}", .start.get(), .end.get())]
    NotFinite {
        /// The start given.
        start: Beat,
        /// The end given.
        end: Beat,
    },
    /// The end is the start: a loop of no length.
    #[error("a loop cannot be empty (both bounds at beat {})", .at.get())]
    Empty {
        /// The beat both bounds are at.
        at: Beat,
    },
    /// The end is before the start.
    #[error("a loop's end ({}) must come after its start ({})", .end.get(), .start.get())]
    Reversed {
        /// The start given.
        start: Beat,
        /// The end given.
        end: Beat,
    },
}

impl TryFrom<core::ops::Range<Beat>> for LoopRange {
    type Error = TryFromLoopRangeError;

    fn try_from(range: core::ops::Range<Beat>) -> Result<Self, TryFromLoopRangeError> {
        let (start, end) = (range.start, range.end);
        if !(start.get().is_finite() && end.get().is_finite()) {
            Err(TryFromLoopRangeError::NotFinite { start, end })
        } else if end == start {
            Err(TryFromLoopRangeError::Empty { at: start })
        } else if end < start {
            Err(TryFromLoopRangeError::Reversed { start, end })
        } else {
            Ok(Self { start, end })
        }
    }
}

#[cfg(feature = "serde")]
mod loop_range_serde {
    use super::LoopRange;
    use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};
    use tutti_units::Beat;

    /// A region crosses as its `(start, end)` pair and is read back through
    /// `TryFrom<Range<Beat>>`, so a document cannot name a region the type refuses.
    impl Serialize for LoopRange {
        fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
            (self.start, self.end).serialize(s)
        }
    }

    impl<'de> Deserialize<'de> for LoopRange {
        fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
            let (start, end) = <(Beat, Beat)>::deserialize(d)?;
            Self::try_from(start..end).map_err(D::Error::custom)
        }
    }
}

impl LoopRange {
    /// Creates a region, or returns `None` if it is not finite, empty or
    /// inverted. [`TryFrom<Range<Beat>>`] is the same check with the reason.
    pub fn new(start: Beat, end: Beat) -> Option<Self> {
        Self::try_from(start..end).ok()
    }

    /// Returns the first beat of the region, inclusive.
    #[inline]
    pub fn start(self) -> Beat {
        self.start
    }

    /// Returns the end of the region, exclusive.
    #[inline]
    pub fn end(self) -> Beat {
        self.end
    }

    /// Returns the length in beats; always positive, by construction.
    #[inline]
    #[must_use]
    pub fn length(self) -> BeatDuration {
        self.end - self.start
    }

    /// Returns whether `beat` falls in `[start, end)`.
    ///
    /// The end beat is *not* contained: it is the first beat of the next pass.
    #[inline]
    #[must_use]
    pub fn contains(self, beat: Beat) -> bool {
        beat >= self.start && beat < self.end
    }

    /// Returns where a playhead that moved forward from `from` to `to` lands
    /// under this loop: wrapped back into the region when the move crossed the
    /// end, and **unchanged when `from` was already at or past the end**.
    ///
    /// Arming a loop whose end is at or behind the playhead does not jump
    /// (the common DAW behaviour): the loop takes
    /// effect once the playhead is inside it, by a seek or by playing into it
    /// from before `start`. [`FrameClock::advance`](crate::FrameClock::advance) reads a loop the same way (a
    /// playhead at or past the loop end is not looping), so the two agree.
    #[inline]
    pub fn advance(self, from: Beat, to: Beat) -> Beat {
        if from < self.end { self.wrap(to) } else { to }
    }

    /// Wraps `beat` back into the region, preserving overshoot.
    ///
    /// A beat below the end is returned unchanged.
    ///
    /// The remainder needs no zero guard because `length()` is positive by
    /// construction.
    #[inline]
    pub fn wrap(self, beat: Beat) -> Beat {
        if beat < self.end {
            return beat;
        }
        let wrapped = self.start + (beat - self.start).rem_euclid(self.length());
        // `start + rem` can round up to `end` when `rem` is within an ulp of
        // the length (a sub-frame loop makes that common). `end` is outside
        // the region, and a clock parked on it would read the loop as armed
        // behind and stop wrapping: clamp to the last beat inside.
        if wrapped < self.end {
            wrapped
        } else {
            Beat::new(self.end.get().next_down()).max(self.start)
        }
    }
}

#[cfg(test)]
mod tests;
