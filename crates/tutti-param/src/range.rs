//! The range of one parameter, known at run time.

use core::num::NonZeroU32;
use core::ops::RangeInclusive;

use tutti_units::Normalized;

/// The reason a [`ParamRange`] could not be made.
#[derive(Clone, Copy, Debug, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum RangeError {
    /// An end is NaN or infinite, or the distance between the ends is.
    #[error("the ends {start} and {end} are not finite, or their distance is not")]
    NotFinite {
        /// The first end given.
        start: f64,
        /// The last end given.
        end: f64,
    },
    /// The first end is above the last.
    #[error("the first end {start} is above the last end {end}")]
    Inverted {
        /// The first end given.
        start: f64,
        /// The last end given.
        end: f64,
    },
    /// The ends are equal, so there is nothing to divide into steps.
    #[error("a range of the one value {value} has no steps")]
    NoRoomForSteps {
        /// The only value of the range.
        value: f64,
    },
    /// The range cannot be divided into that many exactly equal steps.
    #[error("a distance of {span} is not a whole number of {steps} equal steps")]
    InexactSteps {
        /// The distance between the ends.
        span: f64,
        /// The number of steps asked for.
        steps: NonZeroU32,
    },
}

/// The value is NaN or outside the range.
///
/// [`ParamRange::normalize`] returns this error.
#[derive(Clone, Copy, Debug, PartialEq, thiserror::Error)]
#[error("{0} is not in the range of the parameter")]
pub struct OutOfRange(pub f64);

/// The lowest and highest value of a parameter, and its steps if it has any.
///
/// Use it when you learn a range only while the program runs, as with a plugin's parameter. The
/// values are in the parameter's own unit, such as decibels or hertz. A *stepped* range allows
/// only evenly spaced values.
///
/// [`normalize`](Self::normalize) turns a value into a [`Normalized`] one, from 0 at the start to
/// 1 at the end. [`unnormalize`](Self::unnormalize) turns it back. The mapping is a straight line.
///
/// A range has no default value: that belongs to the description of the parameter.
///
/// # Examples
///
/// A level from -12 dB to 0 dB:
///
/// ```
/// use tutti_param::ParamRange;
/// use tutti_units::Normalized;
///
/// let gain = ParamRange::new(-12.0..=0.0).unwrap();
/// assert_eq!(gain.unnormalize(Normalized::new(0.25).unwrap()), -9.0);
/// assert_eq!(gain.normalize(-9.0).unwrap(), Normalized::new(0.25).unwrap());
/// assert!(gain.normalize(1.0).is_err());
/// ```
///
/// A switch with the four positions 0, 1, 2 and 3, which is three steps:
///
/// ```
/// use tutti_param::ParamRange;
/// use tutti_units::Normalized;
///
/// let mode = ParamRange::new(0.0..=3.0).unwrap().with_steps(3.try_into().unwrap()).unwrap();
/// assert_eq!(mode.normalize(2.0).unwrap(), Normalized::new(2.0 / 3.0).unwrap());
/// ```
///
/// For a parameter that is one of the units, take the unit's own ends, as in
/// `ParamRange::new(Pan::MIN.get()..=Pan::MAX.get())`.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(into = "Parts"))]
pub struct ParamRange {
    start: f64,
    end: f64,
    steps: Option<NonZeroU32>,
}

/// The serde form of a [`ParamRange`], read back through its checked constructors.
#[cfg(feature = "serde")]
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
struct Parts {
    start: f64,
    end: f64,
    steps: Option<NonZeroU32>,
}

#[cfg(feature = "serde")]
impl From<ParamRange> for Parts {
    fn from(r: ParamRange) -> Self {
        Parts {
            start: r.start,
            end: r.end,
            steps: r.steps,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<Parts> for ParamRange {
    type Error = RangeError;

    fn try_from(p: Parts) -> Result<Self, RangeError> {
        let range = ParamRange::new(p.start..=p.end)?;
        match p.steps {
            Some(steps) => range.with_steps(steps),
            None => Ok(range),
        }
    }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl<'de> serde::Deserialize<'de> for ParamRange {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let parts = <Parts as serde::Deserialize>::deserialize(deserializer)?;
        Self::try_from(parts).map_err(serde::de::Error::custom)
    }
}

impl ParamRange {
    /// Creates a range without steps that includes both ends.
    ///
    /// The ends may be equal, and the range then holds one value.
    ///
    /// # Errors
    ///
    /// - [`RangeError::NotFinite`] if an end is NaN or infinite, or the distance between the ends
    ///   overflows.
    /// - [`RangeError::Inverted`] if the first end is above the last.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_param::{ParamRange, RangeError};
    ///
    /// assert!(ParamRange::new(20.0..=20_000.0).is_ok());
    /// assert_eq!(
    ///     ParamRange::new(1.0..=0.0),
    ///     Err(RangeError::Inverted { start: 1.0, end: 0.0 }),
    /// );
    /// ```
    pub const fn new(range: RangeInclusive<f64>) -> Result<Self, RangeError> {
        let (start, end) = (*range.start(), *range.end());
        if !(start.is_finite() && end.is_finite()) || !(end - start).is_finite() {
            return Err(RangeError::NotFinite { start, end });
        }
        if start > end {
            return Err(RangeError::Inverted { start, end });
        }
        Ok(Self {
            start: start + 0.0,
            end,
            steps: None,
        })
    }

    /// Returns this range divided into `steps` equal steps.
    ///
    /// A value is then one of `steps + 1` points, from the start to the end.
    ///
    /// # Errors
    ///
    /// - [`RangeError::NoRoomForSteps`] if the ends are equal.
    /// - [`RangeError::InexactSteps`] if dividing the distance by `steps` and multiplying it back
    ///   does not give the same number. A whole number of steps over a whole number of units is
    ///   exact.
    ///
    /// # Examples
    ///
    /// ```
    /// use core::num::NonZeroU32;
    /// use tutti_param::{ParamRange, RangeError};
    ///
    /// let three = NonZeroU32::new(3).unwrap();
    /// let switch = ParamRange::new(0.0..=3.0).unwrap().with_steps(three).unwrap();
    /// assert_eq!(switch.steps(), Some(three));
    ///
    /// let one_value = ParamRange::new(5.0..=5.0).unwrap().with_steps(three);
    /// assert_eq!(one_value, Err(RangeError::NoRoomForSteps { value: 5.0 }));
    /// ```
    pub const fn with_steps(self, steps: NonZeroU32) -> Result<Self, RangeError> {
        let span = self.end - self.start;
        if span == 0.0 {
            return Err(RangeError::NoRoomForSteps { value: self.start });
        }
        let count = steps.get() as f64;
        if (span / count) * count != span {
            return Err(RangeError::InexactSteps { span, steps });
        }
        Ok(Self {
            steps: Some(steps),
            ..self
        })
    }

    /// Returns the first end.
    #[must_use]
    pub const fn start(&self) -> f64 {
        self.start
    }

    /// Returns the last end.
    #[must_use]
    pub const fn end(&self) -> f64 {
        self.end
    }

    /// Returns both ends as a [`RangeInclusive`].
    #[must_use]
    pub const fn range(&self) -> RangeInclusive<f64> {
        RangeInclusive::new(self.start, self.end)
    }

    /// Returns the number of steps, or `None` for a range without steps.
    #[must_use]
    pub const fn steps(&self) -> Option<NonZeroU32> {
        self.steps
    }

    /// Returns `true` if `plain` is between the ends or equal to one.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_param::ParamRange;
    ///
    /// let level = ParamRange::new(-12.0..=0.0).unwrap();
    /// assert!(level.contains(-12.0));
    /// assert!(!level.contains(0.1));
    /// assert!(!level.contains(f64::NAN));
    /// ```
    #[must_use]
    pub fn contains(&self, plain: f64) -> bool {
        plain >= self.start && plain <= self.end
    }

    /// Returns where `plain` lies in the range, from 0 at the start to 1 at the end.
    ///
    /// In a stepped range it gives the position of the nearest step, and a value halfway between
    /// two steps takes the later one. A range whose ends are equal gives 0.
    ///
    /// It never limits a value to the range; [`normalize_clamped`](Self::normalize_clamped) does.
    ///
    /// # Errors
    ///
    /// Returns [`OutOfRange`] if `plain` is NaN or outside the range.
    /// [`ParamRange`](Self#examples) shows a value inside and one outside.
    pub fn normalize(&self, plain: f64) -> Result<Normalized, OutOfRange> {
        if self.contains(plain) {
            Ok(self.position(plain))
        } else {
            Err(OutOfRange(plain))
        }
    }

    /// Like [`normalize`](Self::normalize), but moves an outside value to the nearer end.
    ///
    /// Use it for a value you cannot refuse, such as one a plugin reports about itself.
    ///
    /// # Examples
    ///
    /// The two side by side:
    ///
    /// ```
    /// use tutti_param::{OutOfRange, ParamRange};
    /// use tutti_units::Normalized;
    ///
    /// let level = ParamRange::new(-12.0..=0.0).unwrap();
    /// assert_eq!(level.normalize(6.0), Err(OutOfRange(6.0)));
    /// assert_eq!(level.normalize_clamped(6.0), Normalized::new(1.0).unwrap());
    /// assert_eq!(level.normalize_clamped(f64::NAN), Normalized::new(0.0).unwrap());
    /// ```
    #[must_use]
    pub fn normalize_clamped(&self, plain: f64) -> Normalized {
        if plain.is_nan() {
            return Normalized::clamped(0.0);
        }
        self.position(plain.clamp(self.start, self.end))
    }

    /// The normalized value of `plain`, which is in the range.
    fn position(&self, plain: f64) -> Normalized {
        let span = self.end - self.start;
        if span == 0.0 {
            return Normalized::clamped(0.0);
        }
        let position = (plain - self.start) / span;
        let position = match self.steps {
            Some(steps) => {
                let count = f64::from(steps.get());
                libm::round(position * count) / count
            }
            None => position,
        };
        Normalized::clamped(position)
    }

    /// Returns the value at position `normalized`: the start at 0 and the end at 1.
    ///
    /// A stepped range gives the nearest step, rounding halves away from zero. A range whose ends
    /// are equal gives that value. The result is always in the range. [`ParamRange`](Self#examples)
    /// shows it.
    #[must_use]
    pub fn unnormalize(&self, normalized: Normalized) -> f64 {
        let n = normalized.get();
        let plain = match self.steps {
            Some(steps) => {
                let count = f64::from(steps.get());
                let step = (self.end - self.start) / count;
                self.start + libm::round(n * count) * step
            }
            // The weights are in `0..=1`, so the result is in the range and finite whatever the
            // distance between the ends.
            None => self.start * (1.0 - n) + self.end * n,
        };
        plain.clamp(self.start, self.end)
    }
}
