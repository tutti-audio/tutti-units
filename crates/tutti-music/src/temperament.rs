//! A tuning of a scale, as the distance of each step from the first.

use alloc::vec::Vec;
use tutti_units::{Cents, FrequencyRatio, Unit};

/// The reason a list of steps is not a [`Temperament`].
#[derive(Clone, Copy, Debug, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum TemperamentError {
    /// There are no steps, so there is no period.
    #[error("a temperament needs at least its period")]
    Empty,
    /// A step is NaN or infinite.
    #[error("degree {degree} is not finite")]
    NotFinite {
        /// The step, counted from 1, which is the first step above the first note.
        degree: usize,
    },
    /// The last step, the period, is not above zero.
    #[error("the period is {} cents, which is not above zero", .period.get())]
    Period {
        /// The period given.
        period: Cents,
    },
}

/// A tuning of a scale: how far each of its steps is above the first note.
///
/// The distances are in *cents*: 100 cents are one piano key, and 1200 an *octave*. The last step
/// is the *period*, after which the steps repeat one period higher. It is usually an octave, and
/// may be any distance above zero.
///
/// The first note, step 0, is not stored. The other steps keep the order you give and need not
/// rise.
///
/// A temperament has no key and no frequency; a [`KeyMapping`](crate::KeyMapping) adds those. So
/// tuning A to 432 Hz is another mapping of the same temperament.
///
/// # Examples
///
/// *Just intonation* uses simple ratios. Its fifth, step 7, is 3/2 the frequency of the first
/// note:
///
/// ```
/// use tutti_music::Temperament;
///
/// let just = Temperament::just();
/// assert!((just.cents(7).get() - 701.955).abs() < 1e-3);
/// // Step 19 is one period (12 steps) above step 7.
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
    /// Returns `divisions` equal steps of `period`.
    ///
    /// # Errors
    ///
    /// - [`TemperamentError::Empty`] if `divisions` is 0.
    /// - The errors of [`from_cents`](Self::from_cents) if `period` is not finite or not above
    ///   zero.
    ///
    /// # Examples
    ///
    /// Twelve steps to an octave is the tuning of a piano:
    ///
    /// ```
    /// use tutti_music::{Temperament, TemperamentError};
    /// use tutti_units::Cents;
    ///
    /// let piano = Temperament::equal(12, Cents::new(1200.0)).unwrap();
    /// assert_eq!(piano.cents(1), Cents::new(100.0));
    /// assert_eq!(piano.degrees().len(), 12);
    ///
    /// assert_eq!(Temperament::equal(0, Cents::new(1200.0)), Err(TemperamentError::Empty));
    /// ```
    pub fn equal(divisions: u16, period: Cents) -> Result<Self, TemperamentError> {
        Self::from_cents((1..=divisions).map(|degree| {
            if degree == divisions {
                period
            } else {
                Cents::new(period.get() * f64::from(degree) / f64::from(divisions))
            }
        }))
    }

    /// Returns the temperament with these steps in cents, the period last.
    ///
    /// # Errors
    ///
    /// Returns a [`TemperamentError`] if the list is empty, a step is not finite, or the last step
    /// is not above zero.
    ///
    /// # Examples
    ///
    /// A two-step scale, and a list whose period is 0:
    ///
    /// ```
    /// use tutti_music::{Temperament, TemperamentError};
    /// use tutti_units::Cents;
    ///
    /// let halves = Temperament::from_cents([Cents::new(600.0), Cents::new(1200.0)]).unwrap();
    /// assert_eq!(halves.period(), Cents::new(1200.0));
    ///
    /// assert_eq!(
    ///     Temperament::from_cents([Cents::new(0.0)]),
    ///     Err(TemperamentError::Period { period: Cents::new(0.0) }),
    /// );
    /// ```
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

    /// Returns the temperament with these frequency ratios to the first note, the period last.
    ///
    /// # Errors
    ///
    /// Returns [`TemperamentError::Empty`] if the list is empty, and [`TemperamentError::Period`]
    /// if the last ratio is not above 1.
    ///
    /// # Examples
    ///
    /// A ratio of 2 is an octave, 1200 cents:
    ///
    /// ```
    /// use tutti_music::Temperament;
    /// use tutti_units::{Cents, FrequencyRatio};
    ///
    /// let fifth = FrequencyRatio::new(1.5).unwrap();
    /// let octave = FrequencyRatio::new(2.0).unwrap();
    /// let scale = Temperament::from_ratios([fifth, octave]).unwrap();
    /// assert!((scale.cents(1).get() - 701.955).abs() < 1e-3);
    /// assert_eq!(scale.period(), Cents::new(1200.0));
    /// ```
    pub fn from_ratios(
        ratios: impl IntoIterator<Item = FrequencyRatio>,
    ) -> Result<Self, TemperamentError> {
        Self::from_cents(ratios.into_iter().map(Cents::from_pitch_ratio))
    }

    /// Returns twelve-step just intonation, built from ratios of 2, 3 and 5.
    ///
    /// This is called *5-limit*. The intervals are pure from the first note but not between every
    /// pair of notes, so the note you start from matters.
    ///
    /// # Examples
    ///
    /// The ratios are 16/15, 9/8, 6/5, 5/4, 4/3, 45/32, 3/2, 8/5, 5/3, 9/5, 15/8 and 2/1. Step 4 is
    /// 5/4, about 14 cents lower than the same step on a piano:
    ///
    /// ```
    /// use tutti_music::Temperament;
    ///
    /// assert!((Temperament::just().cents(4).get() - 386.314).abs() < 1e-3);
    /// ```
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

    /// Returns Pythagorean tuning in twelve steps: a chain of pure fifths.
    ///
    /// A *fifth* is the ratio 3/2. The chain runs five fifths down from the first note and six up:
    /// 256/243, 9/8, 32/27, 81/64, 4/3, 729/512, 3/2, 128/81, 27/16, 16/9, 243/128 and 2/1.
    ///
    /// # Examples
    ///
    /// Rooted on C, step 6 is F sharp (729/512, not the G flat 1024/729). One fifth does not close
    /// the circle, the one from F sharp up to the next D flat. It is called the *wolf*:
    ///
    /// ```
    /// use tutti_music::Temperament;
    ///
    /// let tuning = Temperament::pythagorean();
    /// let pure = tuning.cents(7).get();
    /// assert!((pure - 701.955).abs() < 1e-3);
    /// // Narrower by the Pythagorean comma, about 23.46 cents.
    /// let wolf = tuning.cents(13).get() - tuning.cents(6).get();
    /// assert!((wolf - 678.495).abs() < 1e-3);
    /// ```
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

    /// Returns the steps above the first note in cents, the period last.
    ///
    /// Its length is the number of steps in a period. It is never empty.
    #[must_use]
    pub fn degrees(&self) -> &[Cents] {
        &self.degrees
    }

    /// Returns the period, the distance at which the steps repeat.
    #[must_use]
    pub fn period(&self) -> Cents {
        self.degrees.last().copied().unwrap_or_default()
    }

    /// Returns how far above the first note step `degree` is, in cents.
    ///
    /// Any number works. A step outside one period is found by going whole periods up or down. The
    /// result is not finite if that is too many periods for an `f64`.
    ///
    /// # Examples
    ///
    /// Steps below 0 and above the period:
    ///
    /// ```
    /// use tutti_music::Temperament;
    /// use tutti_units::Cents;
    ///
    /// let piano = Temperament::equal(12, Cents::new(1200.0)).unwrap();
    /// assert_eq!(piano.cents(0), Cents::new(0.0));
    /// assert_eq!(piano.cents(-1), Cents::new(-100.0));
    /// assert_eq!(piano.cents(25), Cents::new(2500.0));
    /// ```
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
