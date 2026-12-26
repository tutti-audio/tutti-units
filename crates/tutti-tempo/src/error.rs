/// The reason a tempo map could not be built.
///
/// [`TempoMap::new`](crate::TempoMap::new) and [`TempoMap::scaled`](crate::TempoMap::scaled)
/// return it. A number in a variant is the position of the point in the list, counted from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, thiserror::Error)]
pub enum TempoError {
    /// The list has no points.
    #[error("a tempo map needs at least one point")]
    Empty,
    /// The first point is not at beat 0.
    #[error("the first tempo point must be at beat 0")]
    FirstNotAtZero,
    /// A beat is not finite, or not later than the one before.
    #[error("tempo point {0} is not at a finite beat after the previous point")]
    BadOrder(usize),
    /// The last point is a ramp, which has no tempo to glide to.
    #[error("the last tempo point cannot ramp: it has no next tempo")]
    RampWithoutEnd,
    /// An `f64` cannot hold the time between this point and the next.
    #[error("the time from tempo point {0} to the next point cannot be computed")]
    Unrepresentable(usize),
    /// A tempo of this point, times the factor, is not a [`Bpm`](tutti_units::Bpm).
    #[error("a scaled tempo of point {0} is out of range")]
    TempoOutOfRange(usize),
}
