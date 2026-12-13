//! [`Latency`] and [`Tail`].

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::{SampleRate, Samples, Seconds};

/// The delay that an audio effect adds to the signal as a side effect of how it works, such as
/// lookahead or an FFT block, counted in frames.
///
/// It does not include a delay the user asks for, such as an echo's delay time: a 500 ms echo has
/// no latency. The two are different types so that they cannot be mixed up, and delay
/// compensation does not hold every parallel path back by 500 ms; a delay time given where a
/// `Latency` is expected does not compile, as the first example shows.
///
/// # Arithmetic
///
/// Latencies add when effects are chained (`+`), and can be compared, so `max` gives the worst
/// of several paths. There is no `-`, because the difference of two latencies is not a latency
/// but the delay one path needs to line up with the other: [`gap_to`](Latency::gap_to) returns
/// that as a [`Samples`].
///
/// ```compile_fail
/// use tutti_units::{Latency, Samples};
/// fn declare(_: Latency) {}
/// let echo_time = Samples::new(24_000);
/// declare(echo_time); // a delay time is not a latency
/// ```
///
/// # Examples
///
/// ```
/// use tutti_units::{Latency, Samples};
///
/// let lookahead = Latency::new(Samples::new(128));
/// let fft = Latency::new(Samples::new(64));
/// assert_eq!(lookahead + fft, Latency::new(Samples::new(192))); // cascade
/// assert_eq!(fft.gap_to(lookahead), Samples::new(64)); // compensation delay
/// ```
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct Latency(Samples);

impl Latency {
    /// A latency of zero frames.
    pub const ZERO: Latency = Latency(Samples::ZERO);

    /// Creates a latency of `frames` frames.
    #[inline]
    #[must_use]
    pub const fn new(frames: Samples) -> Self {
        Self(frames)
    }

    /// Returns the latency as a number of frames.
    #[inline]
    #[must_use]
    pub const fn samples(self) -> Samples {
        self.0
    }

    /// Returns `true` if the latency is zero frames.
    #[inline]
    #[must_use]
    pub const fn is_zero(self) -> bool {
        self.0.is_zero()
    }

    /// Returns the number of frames of delay that a path with latency `self` needs to line up
    /// with a path with latency `later`, or zero if `self` is already the larger.
    #[inline]
    #[must_use]
    pub const fn gap_to(self, later: Latency) -> Samples {
        self.0.align_to(later.0)
    }
}

/// Adds the latencies of two effects in series, stopping at the largest `usize` instead of
/// overflowing.
impl core::ops::Add for Latency {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self(self.0 + rhs.0)
    }
}

/// Adds the latency of another effect in series.
impl core::ops::AddAssign for Latency {
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        self.0 += rhs.0;
    }
}

/// Sums latencies, starting from zero.
impl core::iter::Sum for Latency {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Latency::ZERO, |a, b| a + b)
    }
}

/// Formats the number of frames.
impl core::fmt::Display for Latency {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Display::fmt(&self.0, f)
    }
}

/// How long an audio effect keeps producing sound after its input stops, such as the decay of a
/// reverb.
///
/// A tail does not include latency. A gain stage has [`Tail::None`]; a reverb with a 4 second
/// decay has a finite tail of 4 seconds; an effect that never fades, such as a feedback loop that
/// loses nothing, is [`Unbounded`](Tail::Unbounded). [`Unknown`](Tail::Unknown) means that the
/// effect has not said, which is not the same as no tail: reporting it as none would invent an
/// answer, and a render that stops when the last clip ends would cut off a reverb. A convolution
/// with an `L`-frame response has a tail of `L - 1` frames: the frames produced after the input
/// stops.
///
/// Tails of effects in series add ([`then`](Tail::then)), and tails of effects in parallel take
/// the longer ([`max`](Tail::max)). `Tail` is not ordered, because `Unknown` and `Unbounded` are
/// not points on a line.
///
/// # Examples
///
/// ```
/// use tutti_units::{Samples, Tail};
///
/// let delay = Tail::Finite(Samples::new(24_000));
/// let reverb = Tail::Finite(Samples::new(96_000));
/// assert_eq!(delay.then(reverb), Tail::Finite(Samples::new(120_000))); // cascade
/// assert_eq!(delay.max(reverb), reverb); // parallel
/// assert_eq!(Tail::Unbounded.then(delay), Tail::Unbounded);
/// assert_eq!(Tail::Unknown.samples(), None);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum Tail {
    /// The length of the tail is not known.
    #[default]
    Unknown,
    /// The effect stops at once when its input stops.
    None,
    /// The tail lasts this many frames.
    Finite(Samples),
    /// The tail never fades to silence on its own.
    Unbounded,
}

impl Tail {
    /// Returns the number of frames in a finite tail, or `None` if the tail is
    /// [`Unknown`](Self::Unknown) or [`Unbounded`](Self::Unbounded).
    ///
    /// [`Tail::None`] gives `Some(Samples::ZERO)`.
    #[must_use]
    pub const fn samples(self) -> Option<Samples> {
        match self {
            Self::None => Some(Samples::ZERO),
            Self::Finite(s) => Some(s),
            Self::Unknown | Self::Unbounded => None,
        }
    }

    /// Creates a tail from a length in seconds at `sample_rate`, rounding up to a whole frame.
    ///
    /// Positive infinity gives [`Unbounded`](Self::Unbounded), and a length that rounds to zero
    /// frames gives [`Tail::None`]. NaN and negative values, including negative infinity, are not
    /// a tail and give [`Unknown`](Self::Unknown).
    ///
    /// ```
    /// use tutti_units::{SampleRate, Samples, Seconds, Tail};
    ///
    /// let rate = SampleRate::HZ_48000;
    /// assert_eq!(Tail::from_seconds(Seconds::new(0.5), rate), Tail::Finite(Samples::new(24_000)));
    /// assert_eq!(Tail::from_seconds(Seconds::new(f64::INFINITY), rate), Tail::Unbounded);
    /// assert_eq!(Tail::from_seconds(Seconds::new(-1.0), rate), Tail::Unknown);
    /// ```
    pub fn from_seconds(seconds: Seconds, sample_rate: SampleRate) -> Self {
        let s = seconds.get();
        if s.is_nan() || s < 0.0 {
            return Self::Unknown;
        }
        if s.is_infinite() {
            return Self::Unbounded;
        }
        match seconds.to_samples_ceil(sample_rate) {
            n if n.is_zero() => Self::None,
            n => Self::Finite(n),
        }
    }

    /// Returns the tail of two effects in series: the tails add.
    ///
    /// If either is [`Unbounded`](Self::Unbounded) the result is `Unbounded`; otherwise, if either
    /// is [`Unknown`](Self::Unknown) the result is `Unknown`, because an effect that did not
    /// report is no evidence of a short tail.
    #[must_use]
    pub fn then(self, next: Self) -> Self {
        match (self, next) {
            (Self::Unbounded, _) | (_, Self::Unbounded) => Self::Unbounded,
            (Self::Unknown, _) | (_, Self::Unknown) => Self::Unknown,
            (a, b) => {
                // Both are `None` or `Finite`, so both have a count.
                let total =
                    a.samples().unwrap_or(Samples::ZERO) + b.samples().unwrap_or(Samples::ZERO);
                if total.is_zero() {
                    Self::None
                } else {
                    Self::Finite(total)
                }
            }
        }
    }

    /// Returns the tail of two effects in parallel: the longer one.
    ///
    /// `Unbounded` and `Unknown` win over a finite tail, in that order.
    #[must_use]
    pub fn max(self, other: Self) -> Self {
        match (self, other) {
            (Self::Unbounded, _) | (_, Self::Unbounded) => Self::Unbounded,
            (Self::Unknown, _) | (_, Self::Unknown) => Self::Unknown,
            (a, b) => {
                let longest = a
                    .samples()
                    .unwrap_or(Samples::ZERO)
                    .max(b.samples().unwrap_or(Samples::ZERO));
                if longest.is_zero() {
                    Self::None
                } else {
                    Self::Finite(longest)
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
