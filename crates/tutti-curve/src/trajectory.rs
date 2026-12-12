use alloc::vec::Vec;
use tutti_units::{Beat, LineRange, Normalized, Unit};

use crate::{Law, Piece};

/// A breakpoint of a [`Trajectory`]: a value in the trajectory's unit at a beat,
/// and the [`Law`] of the piece that starts there and runs to the next
/// breakpoint.
///
/// Its time is finite: [`new`](Self::new) refuses a NaN or an infinite beat, and a
/// document with one does not read back, so no breakpoint holds one.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(
        try_from = "BreakpointParts<U>",
        bound(deserialize = "U: Unit + serde::Deserialize<'de>")
    )
)]
pub struct Breakpoint<U: Unit> {
    time: Beat,
    value: U,
    law: Law,
}

/// A breakpoint as a document holds it, checked on the way in: its time is finite.
#[cfg(feature = "serde")]
#[derive(serde::Deserialize)]
#[serde(bound(deserialize = "U: Unit + serde::Deserialize<'de>"))]
struct BreakpointParts<U: Unit> {
    time: Beat,
    value: U,
    law: Law,
}

/// The time of a breakpoint a document holds is not finite.
#[cfg(feature = "serde")]
#[derive(Clone, Copy, Debug, PartialEq)]
struct NonFiniteTime(f64);

#[cfg(feature = "serde")]
impl core::fmt::Display for NonFiniteTime {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "a breakpoint's time must be finite, got {}", self.0)
    }
}

#[cfg(feature = "serde")]
impl<U: Unit> TryFrom<BreakpointParts<U>> for Breakpoint<U> {
    type Error = NonFiniteTime;

    fn try_from(parts: BreakpointParts<U>) -> Result<Self, NonFiniteTime> {
        Breakpoint::new(parts.time, parts.value)
            .map(|breakpoint| breakpoint.with_law(parts.law))
            .ok_or(NonFiniteTime(parts.time.get()))
    }
}

impl<U: Unit> Breakpoint<U> {
    /// A breakpoint whose piece is [`Law::Linear`], or `None` when `time` is NaN or infinite
    /// (a position that sorts nowhere and has no piece to start).
    #[must_use]
    pub const fn new(time: Beat, value: U) -> Option<Self> {
        if !time.get().is_finite() {
            return None;
        }
        Some(Self {
            time,
            value,
            law: Law::Linear,
        })
    }

    /// Where the breakpoint is: finite.
    #[must_use]
    pub const fn time(self) -> Beat {
        self.time
    }

    /// The value there.
    #[must_use]
    pub const fn value(self) -> U {
        self.value
    }

    /// How the value moves from here to the next breakpoint: the [`Law`] of its piece.
    #[must_use]
    pub const fn law(self) -> Law {
        self.law
    }

    /// The breakpoint whose piece follows `law`.
    #[must_use]
    pub const fn with_law(mut self, law: Law) -> Self {
        self.law = law;
        self
    }
}

/// Breakpoints in time order, read at a beat: the least an automation lane
/// needs.
///
/// Before the first breakpoint and from the last on, the value is that breakpoint's.
/// Between two breakpoints it is the first's value moving to the second's along the
/// first's [`Law`]. A trajectory may carry a range its values are clamped to.
/// It has no value (`None`) while it has no breakpoint.
///
/// It is typed over the unit `U` of the quantity it automates, so a breakpoint,
/// its range and the value it reads are all in that unit. A piece is evaluated
/// in `f64`.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(
        from = "TrajectoryParts<U>",
        bound(deserialize = "U: Unit + serde::Deserialize<'de>")
    )
)]
pub struct Trajectory<U: Unit> {
    breakpoints: Vec<Breakpoint<U>>,
    range: Option<LineRange<U>>,
}

/// A trajectory as a document holds it: the breakpoints in any order, read back through
/// [`Trajectory::add_breakpoint`].
#[cfg(feature = "serde")]
#[derive(serde::Deserialize)]
#[serde(bound(deserialize = "U: Unit + serde::Deserialize<'de>"))]
struct TrajectoryParts<U: Unit> {
    breakpoints: Vec<Breakpoint<U>>,
    range: Option<LineRange<U>>,
}

#[cfg(feature = "serde")]
impl<U: Unit> From<TrajectoryParts<U>> for Trajectory<U> {
    fn from(parts: TrajectoryParts<U>) -> Self {
        let mut trajectory = Self::new();
        trajectory.range = parts.range;
        for breakpoint in parts.breakpoints {
            trajectory.add_breakpoint(breakpoint);
        }
        trajectory
    }
}

impl<U: Unit> Default for Trajectory<U> {
    fn default() -> Self {
        Self {
            breakpoints: Vec::new(),
            range: None,
        }
    }
}

impl<U: Unit> Trajectory<U> {
    /// An empty trajectory with no range.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The same trajectory with every value it reads clamped to `range`.
    #[must_use]
    pub fn with_range(mut self, range: LineRange<U>) -> Self {
        self.range = Some(range);
        self
    }

    /// The range values are clamped to, if there is one.
    #[must_use]
    pub fn range(&self) -> Option<LineRange<U>> {
        self.range
    }

    /// The breakpoints, in time order.
    #[must_use]
    pub fn breakpoints(&self) -> &[Breakpoint<U>] {
        &self.breakpoints
    }

    /// How many breakpoints there are.
    #[must_use]
    pub fn len(&self) -> usize {
        self.breakpoints.len()
    }

    /// Whether there is no breakpoint.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.breakpoints.is_empty()
    }

    /// Inserts `breakpoint` in time order; it replaces a breakpoint at the same time.
    pub fn add_breakpoint(&mut self, breakpoint: Breakpoint<U>) -> &mut Self {
        let at = breakpoint.time.get();
        match self
            .breakpoints
            .binary_search_by(|p| p.time.get().total_cmp(&at))
        {
            Ok(i) => self.breakpoints[i] = breakpoint,
            Err(i) => self.breakpoints.insert(i, breakpoint),
        }
        self
    }

    /// The value at `beat`, or `None` for an empty trajectory. A NaN beat reads the first
    /// breakpoint's value; an infinite one reads the first or the last. Allocation-free:
    /// a real-time callback can read it.
    #[must_use]
    #[inline]
    pub fn value_at(&self, beat: Beat) -> Option<U> {
        let (first, last) = (self.breakpoints.first()?, self.breakpoints.last()?);
        let time = beat.get();
        // A NaN beat compares with nothing: it reads the first breakpoint's value.
        if time.is_nan() || time <= first.time.get() {
            return Some(self.clamped(first.value.get()));
        }
        if time >= last.time.get() {
            return Some(self.clamped(last.value.get()));
        }
        // `first.time < time < last.time`: the piece is the one before the
        // first breakpoint after `time`; a breakpoint exactly at `time` starts its own.
        let next = self.breakpoints.partition_point(|p| p.time.get() <= time);
        let (p, q) = (self.breakpoints[next - 1], self.breakpoints[next]);
        let t = Normalized::clamped((beat - p.time) / (q.time - p.time));
        let piece = Piece::new(p.value.get(), q.value.get()).with_law(p.law);
        Some(self.clamped(piece.value(U::CIRCULAR, t)))
    }

    fn clamped(&self, value: f64) -> U {
        U::from_raw(match self.range {
            Some(range) => value.max(range.start().get()).min(range.end().get()),
            None => value,
        })
    }
}

#[cfg(test)]
mod tests;
