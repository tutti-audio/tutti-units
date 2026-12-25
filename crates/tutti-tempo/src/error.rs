/// Why [`TempoMap::new`](crate::TempoMap::new) refused a list of points, or
/// [`TempoMap::scaled`](crate::TempoMap::scaled) a factor. An index is the position of the
/// offending point in the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, thiserror::Error)]
pub enum TempoError {
    /// The list has no points.
    #[error("a tempo map needs at least one point")]
    Empty,
    /// The first point is not at beat 0.
    #[error("the first tempo point must be at beat 0")]
    FirstNotAtZero,
    /// A beat that is not finite, or not after the previous point's.
    #[error("tempo point {0} is not at a finite beat after the previous point")]
    BadOrder(usize),
    /// The last point is a ramp, which has no next tempo to move to.
    #[error("the last tempo point cannot ramp: it has no next tempo")]
    RampWithoutEnd,
    /// The time between this point and the next is too large or too small to be a finite `f64`.
    #[error("the time from tempo point {0} to the next point cannot be computed")]
    Unrepresentable(usize),
    /// A tempo of this point, times the factor, is not a [`Bpm`](tutti_units::Bpm).
    #[error("a scaled tempo of point {0} is out of range")]
    TempoOutOfRange(usize),
}
