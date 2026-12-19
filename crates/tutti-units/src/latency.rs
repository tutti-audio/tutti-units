//! [`Latency`] and [`Tail`].

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::{OutOfRange, RangeChecked, SampleRate, Samples, Seconds};

/// The delay that an audio effect adds to the signal as a side effect of how it works, such as
/// lookahead or an FFT block, counted in frames.
///
/// It does not include a delay the user asks for, such as an echo's delay time: a 500 ms echo has
/// no latency. The two are different types so that they cannot be mixed up, and delay
/// compensation does not hold every parallel path back by 500 ms; a delay time given where a
/// `Latency` is expected does not compile, as the first example shows.
///
/// # Range
///
/// A latency is at most [`Latency::MAX`], `2^32 - 1` frames: about 27 hours at 44.1 kHz and about
/// 1.5 hours at 768 kHz, far past any real processing latency. The bound keeps the sum of up to
/// `2^32` latencies inside a `u64`, so a graph of fewer than `2^32` nodes adds the latencies along
/// a path in that wider type without overflow. [`new`](Latency::new) returns `None` above the
/// bound and never clamps; `TryFrom<Samples>` refuses with an
/// [`OutOfRange`](crate::OutOfRange), and a value above the bound does not deserialize.
///
/// # Arithmetic
///
/// Latencies compare, so `max` gives the worst of several paths. There is no `+`: the sum of two
/// latencies can pass the bound, and a sum along a path of many effects belongs in a wider type
/// that the caller chooses (add the [`get`](Latency::get) values as `u64`).
/// [`checked_add`](Latency::checked_add) gives `None` past the bound and
/// [`saturating_add`](Latency::saturating_add) stops at it. There is no `-`, because the
/// difference of two latencies is not a latency but the delay one path needs to line up with the
/// other: subtract the two [`get`](Latency::get) values with [`Samples::saturating_sub`], which
/// is a [`Samples`].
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
/// let lookahead = Latency::new(Samples::new(128)).unwrap();
/// let fft = Latency::new(Samples::new(64)).unwrap();
/// assert_eq!(lookahead.checked_add(fft), Latency::new(Samples::new(192))); // cascade
/// assert_eq!(lookahead.get().saturating_sub(fft.get()), Samples::new(64)); // compensation delay
/// assert_eq!(Latency::new(Samples::new(1 << 32)), None); // past the bound
/// assert_eq!(Latency::MAX.checked_add(fft), None);
/// assert_eq!(Latency::MAX.saturating_add(fft), Latency::MAX);
/// ```
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(try_from = "Samples", into = "Samples")
)]
pub struct Latency(Samples);

impl Latency {
    /// A latency of zero frames.
    pub const ZERO: Latency = Latency(Samples::ZERO);

    /// The largest latency, `2^32 - 1` frames.
    pub const MAX: Latency = Latency(Samples::new(u32::MAX as usize));

    /// Returns `Some` if `frames` is at most [`Latency::MAX`], and `None` otherwise.
    ///
    /// The value is never changed to fit.
    #[inline]
    #[must_use]
    pub const fn new(frames: Samples) -> Option<Self> {
        if frames.get() as u64 <= u32::MAX as u64 {
            Some(Self(frames))
        } else {
            None
        }
    }

    /// Returns the latency as a number of frames.
    #[inline]
    #[must_use]
    pub const fn get(self) -> Samples {
        self.0
    }

    /// Returns `true` if the latency is zero frames.
    #[inline]
    #[must_use]
    pub const fn is_zero(self) -> bool {
        self.0.is_zero()
    }

    /// Returns the sum of two latencies in series, or `None` if it is past [`Latency::MAX`].
    #[inline]
    #[must_use]
    pub const fn checked_add(self, rhs: Self) -> Option<Self> {
        // Both are at most `u32::MAX`, so the sum fits a `u64`.
        Self::new_wide(self.0.get() as u64 + rhs.0.get() as u64)
    }

    /// Returns the sum of two latencies in series, stopping at [`Latency::MAX`].
    #[inline]
    #[must_use]
    pub const fn saturating_add(self, rhs: Self) -> Self {
        match self.checked_add(rhs) {
            Some(sum) => sum,
            None => Self::MAX,
        }
    }

    /// Returns `Some` for a frame count of at most [`Latency::MAX`], from a wide count.
    const fn new_wide(frames: u64) -> Option<Self> {
        if frames <= u32::MAX as u64 {
            Some(Self(Samples::new(frames as usize)))
        } else {
            None
        }
    }
}

impl RangeChecked for Latency {
    type Raw = Samples;
    const NAME: &'static str = "Latency";
    const RANGE: &'static str = "within 0..=4294967295";
}

/// Converts the frame count to a latency.
///
/// # Errors
///
/// Returns an `OutOfRange` holding the count if it is above [`Latency::MAX`].
impl TryFrom<Samples> for Latency {
    type Error = OutOfRange<Self>;

    #[inline]
    fn try_from(frames: Samples) -> Result<Self, Self::Error> {
        Self::new(frames).ok_or(OutOfRange(frames))
    }
}

/// Returns the frame count.
impl From<Latency> for Samples {
    #[inline]
    fn from(latency: Latency) -> Samples {
        latency.0
    }
}

/// A latency of `frames` frames: every `u32` is one, as plugin formats report it (CLAP's and
/// VST3's latency is a `u32` frame count).
///
/// ```
/// use tutti_units::{Latency, Samples};
///
/// assert_eq!(Latency::from(512u32).get(), Samples::new(512));
/// assert_eq!(Latency::from(u32::MAX), Latency::MAX);
/// ```
impl From<u32> for Latency {
    #[inline]
    fn from(frames: u32) -> Latency {
        Latency(Samples::from(frames))
    }
}

/// The frame count as a `u32`, exact: a latency is at most [`Latency::MAX`], `u32::MAX`.
///
/// ```
/// use tutti_units::{Latency, Samples};
///
/// assert_eq!(u32::from(Latency::MAX), u32::MAX);
/// assert_eq!(u32::from(Latency::new(Samples::new(64)).unwrap()), 64);
/// ```
impl From<Latency> for u32 {
    #[inline]
    fn from(latency: Latency) -> u32 {
        // At most `u32::MAX` by construction.
        latency.0.get() as u32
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
