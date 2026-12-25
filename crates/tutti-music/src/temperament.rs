//! [`Temperament`]: the degrees of a scale in cents above its first note, and the period it
//! repeats at.

use alloc::vec::Vec;
use tutti_units::{Cents, FrequencyRatio, Unit};

/// Why a list of degrees is not a [`Temperament`].
#[derive(Clone, Copy, Debug, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum TemperamentError {
    /// There are no degrees, so there is no period.
    #[error("a temperament needs at least its period")]
    Empty,
    /// A degree is NaN or infinite.
    #[error("degree {degree} is not finite")]
    NotFinite {
        /// The degree, counted from 1: the first note above the first one.
        degree: usize,
    },
    /// The last degree, which is the period, is not above zero.
    #[error("the period is {} cents, which is not above zero", .period.get())]
    Period {
        /// The period given.
        period: Cents,
    },
}

/// A tuning of a scale: the pitch of each degree in cents above degree 0, up to the period,
/// after which the degrees repeat one period higher.
///
/// Degree 0 is the first note (1/1) and is not stored. The last degree of the list is the
/// period, the interval of equivalence: 1200 cents for a scale that repeats at the octave, though
/// any interval above zero can be one. The degrees between are kept in the order given and need
/// not rise.
///
/// A temperament has no key and no frequency. A [`KeyMapping`](crate::KeyMapping) says which key
/// plays which degree and at what frequency, so a different reference pitch (A at 432 Hz) is a
/// different mapping of the same temperament. [`Scale`](crate::Scale) is another thing: a set of
/// the twelve pitch classes, with no tuning.
///
/// # Examples
///
/// ```
/// use tutti_music::Temperament;
///
/// let just = Temperament::just();
/// // The fifth is degree 7, 3/2 above the first note.
/// assert!((just.cents(7).get() - 701.955).abs() < 1e-3);
/// // Degree 19 is a fifth above the period.
/// assert!((just.cents(19).get() - 1901.955).abs() < 1e-3);
/// assert_eq!(just.period().get(), 1200.0);
/// ```
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "Vec<Cents>", into = "Vec<Cents>"))]
pub struct Temperament {
    /// Degrees 1 and up, in cents above degree 0. Never empty; the last is the period.
    degrees: Vec<Cents>,
}

impl Temperament {
    /// Returns `divisions` equal steps of `period`: `equal(12, Cents::new(1200.0))` is
    /// twelve-tone equal temperament.
    ///
    /// # Errors
    ///
    /// [`TemperamentError::Empty`] for no divisions, and as [`from_cents`](Self::from_cents)
    /// for a period that is not finite or not above zero.
    pub fn equal(divisions: u16, period: Cents) -> Result<Self, TemperamentError> {
        Self::from_cents((1..=divisions).map(|degree| {
            if degree == divisions {
                period
            } else {
                Cents::new(period.get() * f64::from(degree) / f64::from(divisions))
            }
        }))
    }

    /// Returns the temperament with these degrees above degree 0, the period last.
    ///
    /// # Errors
    ///
    /// [`TemperamentError`] for an empty list, a degree that is not finite, or a last degree
    /// that is not above zero.
    pub fn from_cents(degrees: impl IntoIterator<Item = Cents>) -> Result<Self, TemperamentError> {
        let degrees: Vec<Cents> = degrees.into_iter().collect();
        if let Some(index) = degrees.iter().position(|cents| !cents.get().is_finite()) {
            return Err(TemperamentError::NotFinite { degree: index + 1 });
        }
        match degrees.last() {
            None => Err(TemperamentError::Empty),
            Some(&period) if period.get() <= 0.0 => Err(TemperamentError::Period { period }),
            Some(_) => Ok(Self { degrees }),
        }
    }

    /// Returns the temperament whose degrees are these frequency ratios to degree 0, the
    /// period last.
    ///
    /// # Errors
    ///
    /// As [`from_cents`](Self::from_cents): an empty list, or a last ratio that is not above 1.
    pub fn from_ratios(
        ratios: impl IntoIterator<Item = FrequencyRatio>,
    ) -> Result<Self, TemperamentError> {
        Self::from_cents(ratios.into_iter().map(Cents::from_pitch_ratio))
    }

    /// Returns 5-limit just intonation in twelve degrees: 16/15, 9/8, 6/5, 5/4, 4/3, 45/32,
    /// 3/2, 8/5, 5/3, 9/5, 15/8 and 2/1.
    ///
    /// Its intervals are pure above degree 0 and not between every pair of degrees, so the key
    /// it is rooted on matters.
    #[must_use]
    pub fn just() -> Self {
        Self::twelve([
            (16, 15),
            (9, 8),
            (6, 5),
            (5, 4),
            (4, 3),
            (45, 32),
            (3, 2),
            (8, 5),
            (5, 3),
            (9, 5),
            (15, 8),
            (2, 1),
        ])
    }

    /// Returns Pythagorean tuning in twelve degrees, a chain of pure fifths (3/2) from five
    /// below degree 0 to six above it: 256/243, 9/8, 32/27, 81/64, 4/3, 729/512, 3/2, 128/81,
    /// 27/16, 16/9, 243/128 and 2/1.
    ///
    /// Rooted on C, degree 6 is F sharp (729/512, not the G flat 1024/729). The fifth that
    /// closes the circle, from F sharp up to the D flat of the next period, is the wolf: it is
    /// narrower than a pure fifth by the Pythagorean comma, about 23.46 cents (678.49 cents).
    #[must_use]
    pub fn pythagorean() -> Self {
        Self::twelve([
            (256, 243),
            (9, 8),
            (32, 27),
            (81, 64),
            (4, 3),
            (729, 512),
            (3, 2),
            (128, 81),
            (27, 16),
            (16, 9),
            (243, 128),
            (2, 1),
        ])
    }

    /// Twelve ratios, each of positive whole numbers and the last 2/1.
    fn twelve(ratios: [(u16, u16); 12]) -> Self {
        let degrees = ratios
            .map(|(over, under)| {
                let ratio = FrequencyRatio::from_raw(f64::from(over) / f64::from(under));
                Cents::from_pitch_ratio(ratio)
            })
            .to_vec();
        Self { degrees }
    }

    /// Returns degrees 1 and up in cents above degree 0, the period last. Its length is the
    /// number of degrees in a period, and it is never empty.
    #[must_use]
    pub fn degrees(&self) -> &[Cents] {
        &self.degrees
    }

    /// Returns the period, the interval at which the degrees repeat.
    #[must_use]
    pub fn period(&self) -> Cents {
        self.degrees.last().copied().unwrap_or_default()
    }

    /// Returns the pitch of `degree` in cents above degree 0, for any degree: one outside a
    /// period is its place in the period, that many periods up or down.
    ///
    /// The result is not finite where that many periods are too large for an `f64`.
    #[must_use]
    pub fn cents(&self, degree: i32) -> Cents {
        // A `Vec`'s length is at most `isize::MAX`, so it fits an `i64`.
        let length = self.degrees.len() as i64;
        let degree = i64::from(degree);
        let periods = degree.div_euclid(length);
        let within = degree.rem_euclid(length);
        let above = match within {
            0 => 0.0,
            // `within` is in 1..length, an index of `degrees`.
            _ => self.degrees[within as usize - 1].get(),
        };
        Cents::new(self.period().get() * periods as f64 + above)
    }
}

impl TryFrom<Vec<Cents>> for Temperament {
    type Error = TemperamentError;

    fn try_from(degrees: Vec<Cents>) -> Result<Self, Self::Error> {
        Self::from_cents(degrees)
    }
}

impl From<Temperament> for Vec<Cents> {
    fn from(temperament: Temperament) -> Self {
        temperament.degrees
    }
}

#[cfg(test)]
mod tests;
