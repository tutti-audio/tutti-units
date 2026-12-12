use alloc::vec::Vec;
use tutti_units::{Beat, LineRange, Normalized, Unit};

use crate::{Law, Piece};

/// A breakpoint of a [`Trajectory`]: a value in the trajectory's unit at a beat,
/// and the [`Law`] of the piece that starts there and runs to the next
/// breakpoint.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Breakpoint<U: Unit> {
    /// Where the breakpoint is.
    pub time: Beat,
    /// The value there.
    pub value: U,
    /// How the value moves from here to the next breakpoint.
    pub law: Law,
}

impl<U: Unit> Breakpoint<U> {
    /// A breakpoint whose piece is [`Law::Linear`].
    #[must_use]
    pub const fn new(time: Beat, value: U) -> Self {
        Self {
            time,
            value,
            law: Law::Linear,
        }
    }

    /// The breakpoint whose piece follows `law`.
    #[must_use]
    pub const fn law(mut self, law: Law) -> Self {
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

    /// The value at `beat`, or `None` for an empty trajectory. Allocation-free:
    /// a real-time callback can read it.
    #[must_use]
    #[inline]
    pub fn value_at(&self, beat: Beat) -> Option<U> {
        let (first, last) = (self.breakpoints.first()?, self.breakpoints.last()?);
        let time = beat.get();
        if time <= first.time.get() {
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
        let piece = Piece::new(p.value.get(), q.value.get()).law(p.law);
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
