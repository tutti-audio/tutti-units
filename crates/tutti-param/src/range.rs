//! `ParamRange`: the range of one parameter, known at run time.

use core::num::NonZeroU32;
use core::ops::RangeInclusive;

use tutti_units::{Interval, Normalized};

use crate::Stepped;

/// Why a [`ParamRange`] could not be made.
#[derive(Clone, Copy, Debug, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum RangeError {
    /// An end is NaN or an infinity, or the two ends are so far apart that their distance is
    /// not finite.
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
    /// Steps were asked of a range whose ends are equal: it holds one value.
    #[error("a range of the one value {value} has no steps")]
    NoRoomForSteps {
        /// The only value of the range.
        value: f64,
    },
    /// The distance between the ends divided by the steps is not exact: the steps would not land
    /// on the ends.
    #[error("a distance of {span} is not a whole number of {steps} equal steps")]
    InexactSteps {
        /// The distance between the ends.
        span: f64,
        /// The steps asked.
        steps: NonZeroU32,
    },
}

/// The error of [`ParamRange::normalize`]: the value is NaN or outside the range.
#[derive(Clone, Copy, Debug, PartialEq, thiserror::Error)]
#[error("{0} is not in the range of the parameter")]
pub struct OutOfRange(pub f64);

/// The range of one parameter, held at run time: where the values of a plugin parameter, in the
/// plugin's own unit (dB, Hz, an index), start and end, and how many equal steps it has if it is
/// stepped.
///
/// [`normalize`](Self::normalize) maps a plain value to a [`Normalized`] one and
/// [`unnormalize`](Self::unnormalize) maps back, linearly. The default value of a parameter is not
/// part of its range: it belongs to the parameter's description.
///
/// The type of a unit with an interval range has its range as the constant
/// [`ParamRanged::RANGE`], and a [`Stepped`] value as [`Stepped::RANGE`].
///
/// # Examples
///
/// ```
/// use tutti_param::ParamRange;
/// use tutti_units::Normalized;
///
/// let gain = ParamRange::new(-12.0..=0.0).unwrap();
/// assert_eq!(gain.unnormalize(Normalized::new(0.25).unwrap()), -9.0);
/// assert_eq!(gain.normalize(-9.0).unwrap(), Normalized::new(0.25).unwrap());
/// assert!(gain.normalize(1.0).is_err());
///
/// let mode = ParamRange::new(0.0..=3.0).unwrap().with_steps(3.try_into().unwrap()).unwrap();
/// assert_eq!(mode.normalize(2.0).unwrap(), Normalized::new(2.0 / 3.0).unwrap());
/// ```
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
    /// Creates the continuous range `range`, both ends included.
    ///
    /// The ends may be equal: the range then holds one value.
    ///
    /// # Errors
    ///
    /// Returns [`RangeError::NotFinite`] if an end is NaN or an infinity, or the distance
    /// between them overflows, and [`RangeError::Inverted`] if the first end is above the last.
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

    /// Returns this range divided into `steps` equal steps: a value is one of `steps + 1` points,
    /// the first at the start and the last at the end.
    ///
    /// # Errors
    ///
    /// Returns [`RangeError::NoRoomForSteps`] if the ends are equal, and
    /// [`RangeError::InexactSteps`] if the distance between the ends is not `steps` times a step
    /// exactly (as a whole number of steps over a whole number of units is).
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

    /// Returns the range as a [`RangeInclusive`].
    #[must_use]
    pub const fn range(&self) -> RangeInclusive<f64> {
        RangeInclusive::new(self.start, self.end)
    }

    /// Returns the number of steps, or `None` for a continuous range.
    #[must_use]
    pub const fn steps(&self) -> Option<NonZeroU32> {
        self.steps
    }

    /// Returns whether `plain` lies between the ends, both included. It is `false` for NaN.
    #[must_use]
    pub fn contains(&self, plain: f64) -> bool {
        plain >= self.start && plain <= self.end
    }

    /// Returns the [`Normalized`] value of the plain value `plain`: 0 at the start and 1 at the
    /// end, linear between.
    ///
    /// A stepped range gives the value of the nearest step, rounding halves away from zero (the
    /// step of a value halfway between two is the later one). A range whose ends are equal gives
    /// 0 without a division.
    ///
    /// # Errors
    ///
    /// Returns [`OutOfRange`] for NaN and for a value outside the range. It never clamps.
    pub fn normalize(&self, plain: f64) -> Result<Normalized, OutOfRange> {
        if !self.contains(plain) {
            return Err(OutOfRange(plain));
        }
        let span = self.end - self.start;
        if span == 0.0 {
            return Ok(Normalized::clamped(0.0));
        }
        let position = (plain - self.start) / span;
        let position = match self.steps {
            Some(steps) => {
                let count = f64::from(steps.get());
                libm::round(position * count) / count
            }
            None => position,
        };
        Ok(Normalized::clamped(position))
    }

    /// Returns the plain value of `normalized`: the start at 0 and the end at 1, linear between.
    ///
    /// A stepped range gives the value of the nearest step, rounding halves away from zero. A
    /// range whose ends are equal gives that value. The result is always in the range.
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

/// A type that has a [`ParamRange`] as a constant, like `u8::MAX`: every unit with an interval
/// range (`Pan`, `Phase`, `SampleRate`, ...).
///
/// A unit without one (`Hz`, `Seconds`, ...) is unbounded and has none. A [`Stepped`] value has
/// its range as [`Stepped::RANGE`].
///
/// ```
/// use tutti_param::{ParamRange, ParamRanged};
/// use tutti_units::Pan;
///
/// assert_eq!(<Pan as ParamRanged>::RANGE, ParamRange::new(-1.0..=1.0).unwrap());
/// ```
pub trait ParamRanged {
    /// The range of the type.
    const RANGE: ParamRange;
}

impl<U: Interval> ParamRanged for U {
    const RANGE: ParamRange = match ParamRange::new(U::START..=U::END) {
        Ok(range) => range,
        Err(_) => panic!("the ends of an interval type form a parameter range"),
    };
}

impl ParamRange {
    /// The range of a [`Stepped`] value of type `S`: its steps numbered from 0, `COUNT - 1` of
    /// them apart, so a step number is its own plain value. A type of one state has a continuous
    /// range of the one value 0.
    #[must_use]
    pub(crate) const fn stepped<S: Stepped>() -> Self {
        let last = S::COUNT - 1;
        let range = Self {
            start: 0.0,
            end: last as f64,
            steps: None,
        };
        match NonZeroU32::new(last) {
            Some(steps) => Self {
                steps: Some(steps),
                ..range
            },
            None => range,
        }
    }
}
