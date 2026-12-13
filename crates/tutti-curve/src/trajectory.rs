use alloc::vec::Vec;
use tutti_units::{Beat, LineRange, Normalized, Unit};

use crate::{Law, Piece};

/// A point on a [`Trajectory`]: a value at a beat, and the [`Law`] used to move to the next
/// breakpoint.
///
/// The beat is always a finite number. A breakpoint starts as [`Law::Linear`]; change that with
/// [`with_law`](Self::with_law).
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

// A breakpoint as it is written; its time is checked to be finite when it is read back.
#[cfg(feature = "serde")]
#[derive(serde::Deserialize)]
#[serde(bound(deserialize = "U: Unit + serde::Deserialize<'de>"))]
struct BreakpointParts<U: Unit> {
    time: Beat,
    value: U,
    law: Law,
}

// The error when a breakpoint that is read has a time that is not finite.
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
    /// Creates a breakpoint with `value` at `time`, moving to the next breakpoint along
    /// [`Law::Linear`]. Returns `None` if `time` is NaN or infinite.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_curve::Breakpoint;
    /// use tutti_units::{Beat, Hz};
    ///
    /// assert!(Breakpoint::new(Beat::new(4.0), Hz::new(440.0)).is_some());
    /// assert!(Breakpoint::new(Beat::new(f64::NAN), Hz::new(440.0)).is_none());
    /// ```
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

    /// Returns the beat of the breakpoint, always finite.
    #[must_use]
    pub const fn time(self) -> Beat {
        self.time
    }

    /// Returns the value at the breakpoint.
    #[must_use]
    pub const fn value(self) -> U {
        self.value
    }

    /// Returns the [`Law`] by which the value moves from this breakpoint to the next.
    #[must_use]
    pub const fn law(self) -> Law {
        self.law
    }

    /// Returns this breakpoint with `law` as the way to the next one.
    #[must_use]
    pub const fn with_law(mut self, law: Law) -> Self {
        self.law = law;
        self
    }
}

/// A parameter's value over time: a list of [`Breakpoint`]s on a beat timeline, from which
/// [`value_at`](Self::value_at) reads the value at any beat.
///
/// Before the first breakpoint and after the last, the value is constant. Between two
/// breakpoints it moves from the first's value to the second's along the first's [`Law`]; for a
/// unit that is an angle, it takes the short way round. A trajectory can carry a range that the
/// values it reads are clamped to ([`with_range`](Self::with_range)). It has no value (`None`)
/// while it has no breakpoint.
///
/// A trajectory is typed over the unit `U` of the quantity it automates, so its breakpoints,
/// its range and the values it reads are all in that unit.
///
/// # Examples
///
/// ```
/// use tutti_curve::{Breakpoint, Exponent, Law, Trajectory};
/// use tutti_units::{Beat, Hz};
///
/// let mut lane = Trajectory::new();
/// lane.add_breakpoint(
///     Breakpoint::new(Beat::ZERO, Hz::ZERO).unwrap().with_law(Law::PowerIn(Exponent::new(2.0).unwrap())),
/// );
/// lane.add_breakpoint(Breakpoint::new(Beat::new(4.0), Hz::new(1.0)).unwrap());
/// // A quadratic ease-in: a quarter of the way up at the halfway beat.
/// assert_eq!(lane.value_at(Beat::new(2.0)), Some(Hz::new(0.25)));
/// ```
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

// A trajectory as it is written: the breakpoints in any order, put in order by
// `Trajectory::add_breakpoint` when read back.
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
    /// Creates an empty trajectory with no range.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns this trajectory with every value it reads clamped to `range`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_curve::{Breakpoint, Trajectory};
    /// use tutti_units::{Beat, Hz, LineRange};
    ///
    /// let mut lane = Trajectory::new().with_range(LineRange::new(Hz::new(0.0), Hz::new(10.0)).unwrap());
    /// lane.add_breakpoint(Breakpoint::new(Beat::ZERO, Hz::new(50.0)).unwrap());
    /// assert_eq!(lane.value_at(Beat::ZERO), Some(Hz::new(10.0)));
    /// ```
    #[must_use]
    pub fn with_range(mut self, range: LineRange<U>) -> Self {
        self.range = Some(range);
        self
    }

    /// Returns the range that values are clamped to, if there is one.
    #[must_use]
    pub fn range(&self) -> Option<LineRange<U>> {
        self.range
    }

    /// Returns the breakpoints, in order of beat.
    #[must_use]
    pub fn breakpoints(&self) -> &[Breakpoint<U>] {
        &self.breakpoints
    }

    /// Returns the number of breakpoints.
    #[must_use]
    pub fn len(&self) -> usize {
        self.breakpoints.len()
    }

    /// Returns whether there are no breakpoints.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.breakpoints.is_empty()
    }

    /// Adds `breakpoint` in its place in beat order, replacing any breakpoint at the same beat.
    /// Returns the trajectory, so calls can be chained.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_curve::{Breakpoint, Trajectory};
    /// use tutti_units::{Beat, Hz};
    ///
    /// let mut lane = Trajectory::new();
    /// lane.add_breakpoint(Breakpoint::new(Beat::new(4.0), Hz::new(2.0)).unwrap())
    ///     .add_breakpoint(Breakpoint::new(Beat::ZERO, Hz::new(1.0)).unwrap());
    /// assert_eq!(lane.len(), 2);
    /// assert_eq!(lane.breakpoints()[0].time(), Beat::ZERO);
    /// ```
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

    /// Returns the value at `beat`, or `None` if there are no breakpoints. A NaN beat gives the
    /// first breakpoint's value; an infinite one gives the first or the last. Does not
    /// allocate.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_curve::{Breakpoint, Trajectory};
    /// use tutti_units::{Beat, Hz};
    ///
    /// let mut lane = Trajectory::new();
    /// assert_eq!(lane.value_at(Beat::ZERO), None);
    /// lane.add_breakpoint(Breakpoint::new(Beat::ZERO, Hz::new(0.0)).unwrap());
    /// lane.add_breakpoint(Breakpoint::new(Beat::new(4.0), Hz::new(8.0)).unwrap());
    /// assert_eq!(lane.value_at(Beat::new(1.0)), Some(Hz::new(2.0)));
    /// // After the last breakpoint, the value stays.
    /// assert_eq!(lane.value_at(Beat::new(9.0)), Some(Hz::new(8.0)));
    /// ```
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
        let value = if U::CIRCULAR {
            piece.value_circular(t)
        } else {
            piece.value(t)
        };
        Some(self.clamped(value))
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
