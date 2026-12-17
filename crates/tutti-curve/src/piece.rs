use tutti_units::{Azimuth, Normalized};

use crate::Law;

/// A move from one value to another along a [`Law`].
///
/// Read it with [`value`](Self::value) at a progress from 0 to 1. A [`Trajectory`](crate::Trajectory)
/// is made of pieces between its breakpoints.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Piece {
    /// The value at progress 0.
    pub from: f64,
    /// The value at progress 1.
    pub to: f64,
    /// How the value moves between them.
    pub law: Law,
}

impl Piece {
    /// Creates a piece from `from` to `to` along [`Law::Linear`].
    #[must_use]
    pub const fn new(from: f64, to: f64) -> Self {
        Self {
            from,
            to,
            law: Law::Linear,
        }
    }

    /// Returns this piece along `law` instead.
    #[must_use]
    pub const fn with_law(mut self, law: Law) -> Self {
        self.law = law;
        self
    }

    /// Returns the value at progress `t`: `from` at 0 and `to` at 1, which is
    /// `from + (to - from) * g(t)` where `g` is the piece's [`Law`].
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_curve::Piece;
    /// use tutti_units::Normalized;
    ///
    /// let piece = Piece::new(170.0, -170.0);
    /// let quarter = Normalized::new(0.25).unwrap();
    /// // It goes the long way, through 0.
    /// assert!((piece.value(quarter) - 85.0).abs() < 1e-9);
    /// ```
    #[inline]
    #[must_use]
    pub fn value(self, t: Normalized) -> f64 {
        let g = self.law.eval(t).get();
        self.from + (self.to - self.from) * g
    }

    /// Returns the value at progress `t` for angles in degrees (such as a compass bearing,
    /// [`Unit::CIRCULAR`](tutti_units::Unit::CIRCULAR)): `from` at 0 and `to` at 1, going the
    /// short way round, so from 170 to -170 it passes through 180, not 0.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_curve::Piece;
    /// use tutti_units::Normalized;
    ///
    /// let piece = Piece::new(170.0, -170.0);
    /// let quarter = Normalized::new(0.25).unwrap();
    /// assert!((piece.value_circular(quarter) - 175.0).abs() < 1e-9);
    /// ```
    #[inline]
    #[must_use]
    pub fn value_circular(self, t: Normalized) -> f64 {
        let g = self.law.eval(t).get();
        let from = Azimuth::new(self.from);
        from.rotate_by(from.shortest_arc_to(Azimuth::new(self.to)) * g)
            .get()
    }
}

#[cfg(test)]
mod tests;
