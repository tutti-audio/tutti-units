//! [`Latency`] — **processing** latency, as a type distinct from a frame count.
//!
//! # Why a newtype over `Samples`
//!
//! A processor's *musical* delay (an echo's delay time, a chorus's modulation delay)
//! and its *processing* latency are both a number of frames, and mixing them up
//! is costly: report a 500 ms echo's delay time as its latency and delay
//! compensation drags every parallel path 500 ms late.
//!
//! With `Latency` the two are different types. A delay time stays `Seconds` or
//! `Samples`; a processor's declared latency is a `Latency`, built only by
//! [`Latency::new`] — a named, greppable act. Passing a delay time where a
//! latency is expected is a compile error:
//!
//! ```compile_fail
//! use tutti_units::{Latency, Samples};
//! fn declare(_: Latency) {}
//! let echo_time = Samples::new(24_000);
//! declare(echo_time); // a delay time is not a latency
//! ```
//!
//! A processor declares its latency as a `Latency`; a structure that only stores the
//! figure may hold it as a plain [`Samples`].
//!
//! # Algebra
//!
//! Latencies **cascade**: a signal through two latent processors is late by the sum
//! (`Add`). Merging paths takes the worst (`Ord`, so `max`). There is no `Sub`:
//! the difference of two latencies is not a latency, it is the *compensation
//! delay* one path needs — a frame count, returned by
//! [`gap_to`](Latency::gap_to) as `Samples`.
//!
//! [`Tail`] — how long a processor keeps producing after its input stops.

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::{SampleRate, Samples, Seconds};

/// The frames a processor buffers as a side effect of processing: lookahead, an FFT
/// block, a processor's internal pipeline. Never a musical delay.
///
/// See the module docs for why this is not a bare
/// [`Samples`].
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
    /// No latency.
    pub const ZERO: Latency = Latency(Samples::ZERO);

    /// Declares `frames` of processing latency.
    ///
    /// Deliberately the only constructor, and deliberately not a `From`: the
    /// point of the type is that becoming a latency is a visible decision.
    #[inline]
    #[must_use]
    pub const fn new(frames: Samples) -> Self {
        Self(frames)
    }

    /// Returns the latency as a frame count.
    #[inline]
    #[must_use]
    pub const fn samples(self) -> Samples {
        self.0
    }

    /// Returns whether there is no latency.
    #[inline]
    #[must_use]
    pub const fn is_zero(self) -> bool {
        self.0.is_zero()
    }

    /// Returns the compensation delay a path arriving `self` late needs to
    /// line up with one arriving `later` late.
    ///
    /// Zero when `self` is already the later.
    #[inline]
    #[must_use]
    pub const fn gap_to(self, later: Latency) -> Samples {
        self.0.align_to(later.0)
    }
}

/// Latency through a cascade is the sum. Saturating, as `Samples` is.
impl core::ops::Add for Latency {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self(self.0 + rhs.0)
    }
}

impl core::ops::AddAssign for Latency {
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        self.0 += rhs.0;
    }
}

/// The latency of a cascade, from zero.
impl core::iter::Sum for Latency {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Latency::ZERO, |a, b| a + b)
    }
}

/// The frame count, as `Samples` prints it.
impl core::fmt::Display for Latency {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Display::fmt(&self.0, f)
    }
}

/// How long a processor keeps producing audio after its input goes silent.
///
/// **A tail excludes latency**: it is how long the processor keeps sounding after
/// its latency is compensated. A lookahead that only delays has no tail; a
/// convolver with an `L`-tap response has `L - 1` whatever its block latency.
/// A bounce trims the latency and extends the render by the tail, and a silence skip
/// waits for latency plus tail.
///
/// A reverb with a 4-second decay rings for 4 seconds past its last input; a
/// gain stage stops immediately. A bounce that stops rendering when the last
/// clip ends truncates the first mid-decay, so the render has to keep pulling
/// for the tail.
///
/// # Ring-out, not response length
///
/// The figure is the frames produced **after** the input stops, which for an
/// impulse response of length `L` is `L - 1`, not `L`. The distinction is not
/// pedantry — it is what makes the quantity composable. Cascading two processors
/// convolves their responses, so their *lengths* combine as `La + Lb - 1`,
/// while their ring-outs combine as plain `(La - 1) + (Lb - 1)`. Defined this
/// way a chain is a sum and a merge is a max, with no correction term, which is
/// why a chain's tail can be added with [`Samples`]' own operator.
///
/// It is also the question a render actually asks — "how much longer must I
/// pull?" — so a processor that passes its input through unchanged answers zero
/// rather than one.
///
/// # A sum type rather than a number
///
/// A source of tail figures may answer in seconds or in samples, with its own sentinel for
/// "infinite", or not answer at all. [`Unbounded`](Self::Unbounded) exists because such a
/// source can say it and a number cannot carry it: a source may answer `f64::INFINITY`, and
/// [`Seconds::to_samples`](crate::Seconds::to_samples) maps every non-finite
/// input to `Samples::ZERO` — deliberately, since that is the right answer for
/// NaN and negatives. The consequence is that an *infinite* tail arrives
/// bit-identical to a *no* tail, and a bounce sizing its render from that number
/// truncates the reverb completely. The two want opposite handling: unbounded
/// wants a caller-chosen fade, none wants nothing. A caller decodes its own source's
/// figure into a `Tail`; [`from_seconds`](Self::from_seconds) does it for a span in seconds.
///
/// [`Unknown`](Self::Unknown) is not [`None`](Self::None). A processor that was never
/// asked, or whose format has no tail query, has said nothing about its tail —
/// reporting that as "no tail" would invent an answer it never gave. It is
/// also the default for every
/// processor that has not been taught to answer, which is why a composed figure
/// carries an unknown *count* rather than collapsing to one word.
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
// `Hash` and not `Ord`: hashing needs only that equal values hash equally, which
// the derive gives, whereas an ordering would have to rank `Unknown` against
// `Unbounded` — two answers that are not points on a line. a structure
// that carries a `Tail` can be `Eq + Hash` so two of them can be compared; it is
// deliberately not `Ord` for the same reason.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum Tail {
    /// Nothing has said: the source has no tail query, or it was not asked.
    #[default]
    Unknown,
    /// The processor declared it produces nothing after its input stops.
    None,
    /// A bounded tail, in samples at the rate the processor was configured with.
    Finite(Samples),
    /// The processor declared an unbounded tail — it never decays to silence on its
    /// own. A bounce must choose where to stop; it cannot ask the processor.
    Unbounded,
}

impl Tail {
    /// Returns the tail as a sample count a render can add, or `None` when
    /// there is no finite answer.
    ///
    /// [`Unknown`](Self::Unknown) and [`Unbounded`](Self::Unbounded) both yield
    /// `None`, for opposite reasons — one has no information, the other has
    /// information that is not a number. A caller that wants to treat either as
    /// zero says so with `unwrap_or(Samples::ZERO)` and is seen to have decided.
    #[must_use]
    pub const fn samples(self) -> Option<Samples> {
        match self {
            Self::None => Some(Samples::ZERO),
            Self::Finite(s) => Some(s),
            Self::Unknown | Self::Unbounded => None,
        }
    }

    /// Decodes a tail given in seconds at `sample_rate`, rounding up so a render does not clip its last
    /// partial frame.
    ///
    /// `+∞` is [`Unbounded`](Self::Unbounded) (a processor may report it); a
    /// span that rounds to zero frames is [`None`](Self::None). NaN, a
    /// negative span and `-∞` are not a tail at all, so they are
    /// [`Unknown`](Self::Unknown): read as "unbounded" (the `!is_finite`
    /// test alone) a bounce would ring out forever, and read as zero it would
    /// truncate.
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

    /// Returns the tail of `self` feeding into `next`: a cascade, so the two
    /// add.
    ///
    /// Cascading convolves the two responses, and ring-out is defined so that
    /// supports add with no correction term. `Unbounded` wins over everything —
    /// a chain containing something that never decays never decays — and
    /// `Unknown` wins over the rest, since a processor that did not report is not
    /// evidence of a short tail.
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

    /// Returns the tail of two processors running side by side: the longer of the
    /// two.
    ///
    /// Summing two paths leaves the longer one's support untouched, so a merge
    /// takes the max rather than the sum: the question is when the signal last
    /// leaves.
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
