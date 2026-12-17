//! `Beat`, `BeatDuration`, `Bpm`, `FramesPerBeat`, `BeatsPerCycle`, `PlaybackRate`, `StretchFactor` and `LoopRange`.

use crate::{At, OutOfRange, SampleRate, Seconds, Unit};

/// A position in music, counted in beats from the start of a piece: beat 0.0 is the start and
/// beat 4.0 is where the fifth beat starts.
///
/// The distance between two beats is a [`BeatDuration`], and a tempo is a [`Bpm`]. It is stored
/// as an `f64`, because an `f32` cannot resolve sub-beat detail past about beat 16384.
///
/// # Arithmetic
///
/// A `Beat` can be compared, moved by a [`BeatDuration`] (`beat + duration`, `beat - duration`),
/// and subtracted from another `Beat` to give a `BeatDuration`. It has no `Beat + Beat`, because
/// adding two positions has no meaning without an origin; no `*`, because scaling a position
/// depends on where zero is (scale the duration and add it); and no `%`, because `beat % len`
/// assumes the cycle starts at beat 0 (write `(beat - start) % len + start`).
///
/// # Examples
///
/// ```
/// use tutti_units::{Beat, BeatDuration};
///
/// let later = Beat::new(1.0) + BeatDuration::new(2.5);
/// assert_eq!(later, Beat::new(3.5));
/// assert_eq!(later - Beat::new(1.0), BeatDuration::new(2.5));
/// assert_eq!(later.floor(), Beat::new(3.0));
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(Default, Ordered, Bounded, Affine(BeatDuration), Atomic)]
pub struct Beat(f64);

impl Beat {
    /// Creates a `Beat`, or returns `None` if `raw` is NaN or infinite. [`Beat::new`] accepts any
    /// value.
    #[inline]
    #[must_use]
    pub fn finite(raw: f64) -> Option<Beat> {
        raw.is_finite().then_some(Beat(raw))
    }

    /// Returns this position rounded down to a whole beat.
    #[inline]
    #[must_use]
    pub fn floor(self) -> Beat {
        Beat(libm::floor(self.0))
    }

    /// Returns the distance from [`floor`](Self::floor) to this position, in `[0, 1)` for every
    /// finite position. NaN and the infinities give NaN.
    ///
    /// A position just below a whole beat (`-1e-20`) gives the largest value below 1.0 and not
    /// 1.0.
    #[inline]
    #[must_use]
    pub fn fract(self) -> BeatDuration {
        let f = self.0 - libm::floor(self.0);
        BeatDuration(if f >= 1.0 { 1.0_f64.next_down() } else { f })
    }

    /// Returns `self / span`: the number of cycles of length `span` that fit in this position.
    ///
    /// A cycle is `span` beats long, so a larger `span` gives a slower clock. The result is not
    /// wrapped; its fractional part is the position within the current cycle.
    #[inline]
    #[must_use]
    pub fn to_cycles(self, span: BeatsPerCycle) -> f64 {
        self.0 / span.0
    }
}

impl From<Beat> for At {
    /// Converts a `Beat` to `At::Beat(beat)`.
    fn from(beat: Beat) -> Self {
        Self::Beat(beat)
    }
}

/// A tempo in beats per minute.
///
/// A `Bpm` is finite and greater than zero (strictly, at least `f64::MIN_POSITIVE`):
/// [`new`](Bpm::new) returns `None` otherwise. It does not limit the tempo to a musical range;
/// an application may want 20 to 999. It is stored as an `f64`, because beat arithmetic is done
/// in `f64`.
///
/// # Arithmetic
///
/// `Bpm` can be compared. It has no `-`, because the difference of two tempos is not a tempo
/// (use [`abs_diff`](Bpm::abs_diff) to measure how far a tempo moved), and
/// no `*` or negation, because the result could be zero, negative or not finite. It is not a
/// [`Unit`] and has no `From<f64>`: scale the number with `get` and call `new`, which returns
/// `None` if the result is not a tempo.
///
/// # Examples
///
/// ```
/// use tutti_units::Bpm;
///
/// assert_eq!(Bpm::new(120.0).map(Bpm::get), Some(120.0));
/// assert_eq!(Bpm::new(0.0), None);
/// assert_eq!(Bpm::new(f64::NAN), None);
/// ```
#[repr(transparent)]
#[derive(PartialOrd, Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(what = "finite and at least the smallest normal f64", valid = |raw| raw >= f64::MIN_POSITIVE && raw < f64::INFINITY), Atomic)]
pub struct Bpm(f64);

impl Bpm {
    /// Returns the smaller of `self` and `other`.
    #[inline]
    #[must_use]
    pub fn min(self, other: Bpm) -> Bpm {
        Bpm(self.0.min(other.0))
    }

    /// Returns the larger of `self` and `other`.
    #[inline]
    #[must_use]
    pub fn max(self, other: Bpm) -> Bpm {
        Bpm(self.0.max(other.0))
    }

    /// Returns `self` limited to `min..=max`.
    ///
    /// # Panics
    ///
    /// Panics if `min > max`, like `f64::clamp`.
    #[inline]
    #[must_use]
    pub fn clamp(self, min: Bpm, max: Bpm) -> Bpm {
        Bpm(self.0.clamp(min.0, max.0))
    }

    /// Returns the tempo at which one beat lasts `period`, or `None` if `period` is zero,
    /// negative or not finite, or so short that the tempo is too large to represent.
    ///
    /// ```
    /// use tutti_units::{Bpm, Seconds};
    /// assert_eq!(Bpm::from_beat_period(Seconds::new(0.5)), Some(Bpm::new(120.0).unwrap()));
    /// ```
    #[inline]
    #[must_use]
    pub fn from_beat_period(period: Seconds) -> Option<Bpm> {
        Bpm::new(60.0 / period.get())
    }

    /// Returns how long one beat lasts at this tempo, `60 / bpm`. It is the inverse of
    /// [`from_beat_period`](Self::from_beat_period).
    ///
    /// A tempo below about `3.3e-307` has an infinite period.
    ///
    /// ```
    /// use tutti_units::{Bpm, Seconds};
    /// assert_eq!(Bpm::new(120.0).unwrap().to_beat_period(), Seconds::new(0.5));
    /// ```
    #[inline]
    #[must_use]
    pub fn to_beat_period(self) -> Seconds {
        Seconds::new(60.0 / self.0)
    }

    /// Returns the number of beats in `span` at this tempo. A negative span gives a negative
    /// duration.
    ///
    /// ```
    /// use tutti_units::{BeatDuration, Bpm, Seconds};
    /// assert_eq!(Bpm::new(90.0).unwrap().to_beats(Seconds::new(2.0)), BeatDuration::new(3.0));
    /// ```
    #[inline]
    #[must_use]
    pub fn to_beats(self, span: Seconds) -> BeatDuration {
        BeatDuration::new(span.get() * self.0 / 60.0)
    }

    /// Returns the number of frames in one beat at this tempo and `rate`, or `None` if it is
    /// not finite (a tempo too slow for an `f64` count of frames, such as the smallest `Bpm`).
    ///
    /// ```
    /// use tutti_units::{Bpm, SampleRate};
    /// let rate = SampleRate::HZ_48000;
    /// assert_eq!(Bpm::new(120.0).unwrap().to_frames_per_beat(rate).map(|f| f.get()), Some(24_000.0));
    /// assert_eq!(Bpm::new(f64::MIN_POSITIVE).unwrap().to_frames_per_beat(rate), None);
    /// ```
    #[inline]
    #[must_use]
    pub fn to_frames_per_beat(self, rate: SampleRate) -> Option<FramesPerBeat> {
        FramesPerBeat::new(rate.get() * 60.0 / self.0)
    }

    /// Returns the distance between this tempo and `other` in beats per minute.
    ///
    /// Use it to decide whether a tempo has moved, instead of comparing floats for equality:
    /// compare the result with a tolerance. The result is a plain number, not a tempo.
    ///
    /// ```
    /// use tutti_units::Bpm;
    /// let a = Bpm::new(120.0).unwrap();
    /// assert_eq!(a.abs_diff(Bpm::new(140.0).unwrap()), 20.0);
    /// assert_eq!(Bpm::new(140.0).unwrap().abs_diff(a), 20.0);
    /// ```
    #[inline]
    #[must_use]
    pub fn abs_diff(self, other: Bpm) -> f64 {
        (self.0 - other.0).abs()
    }
}

/// Returns 120 beats per minute.
impl Default for Bpm {
    #[inline]
    fn default() -> Bpm {
        Bpm::new(120.0).unwrap()
    }
}

/// Formats the number of beats per minute.
impl core::fmt::Display for Bpm {
    #[inline]
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Display::fmt(&self.0, f)
    }
}

/// A length of music in beats, such as the distance between two [`Beat`]s. It can be negative.
///
/// Durations can be compared, added, subtracted, negated, scaled by an `f64`, divided by another
/// duration to give an `f64`, and `%` gives a remainder with the sign of the dividend; use
/// [`rem_euclid`](BeatDuration::rem_euclid) to wrap a negative duration into a span.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(
    Default, Ordered, Bounded, Additive, Signed, Scalable, Ratio, Modular, Atomic
)]
pub struct BeatDuration(f64);
impl BeatDuration {
    /// Returns how long this many beats last at `tempo`, in seconds.
    ///
    /// Use it for a readout such as the length of a clip. To convert beats to frames, use
    /// [`FramesPerBeat`], which rounds consistently.
    #[inline]
    #[must_use]
    pub fn to_seconds(self, tempo: Bpm) -> Seconds {
        // A tempo too slow for a finite seconds-per-beat reads as zero, not inf.
        if !(60.0 / tempo.0).is_finite() {
            return Seconds::ZERO;
        }
        Seconds::new(self.0 * 60.0 / tempo.get())
    }

    /// Returns the absolute value.
    #[inline]
    #[must_use]
    pub fn abs(self) -> BeatDuration {
        BeatDuration(self.0.abs())
    }

    /// Returns the remainder of dividing `self` by `rhs`, in `[0, |rhs|)`, so that -1 beat
    /// modulo 4 beats is 3 beats.
    ///
    /// A zero `rhs` or NaN gives NaN. For an infinite `rhs` the result is not specified. A
    /// negative `self` just below a whole span gives the largest value below the span, not the
    /// span itself.
    #[inline]
    #[must_use]
    pub fn rem_euclid(self, rhs: BeatDuration) -> BeatDuration {
        let r = crate::maths::rem_euclid_f64(self.0, rhs.0);
        let span = rhs.0.abs();
        BeatDuration(if r >= span { span.next_down() } else { r })
    }
}

/// The number of audio frames in one beat, at a given tempo and sample rate
/// (`rate * 60 / bpm`).
///
/// It is finite and greater than zero; a tempo too slow for a finite number of frames has none.
/// Create one with [`Bpm::to_frames_per_beat`], then convert between [`BeatDuration`] and frames
/// with [`to_frames`](FramesPerBeat::to_frames) and [`to_beats`](FramesPerBeat::to_beats), so that
/// every reader groups the arithmetic the same way and puts a beat on the same frame.
///
/// # Arithmetic
///
/// `FramesPerBeat` can be compared. It has no `+` or `*`, and `BeatDuration * FramesPerBeat` is
/// not implemented: a scaled or summed rate is a different tempo, made with
/// [`Bpm::to_frames_per_beat`].
///
/// # Examples
///
/// ```
/// use tutti_units::{BeatDuration, Bpm, FramesPerBeat, SampleRate};
///
/// let fpb = Bpm::new(120.0).unwrap().to_frames_per_beat(SampleRate::HZ_48000).unwrap();
/// assert_eq!(fpb.get(), 24_000.0);
/// assert_eq!(fpb.to_frames(BeatDuration::new(-0.5)), -12_000.0);
/// assert_eq!(fpb.to_beats(6_000.0), BeatDuration::new(0.25));
/// assert_eq!(FramesPerBeat::new(f64::INFINITY), None);
/// ```
#[repr(transparent)]
#[derive(PartialOrd, Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(what = "finite and above zero", valid = |raw| raw > 0.0 && raw <= f64::MAX), Atomic)]
pub struct FramesPerBeat(f64);

impl FramesPerBeat {
    /// Returns the number of frames in `span`, which may be fractional or negative.
    #[inline]
    #[must_use]
    pub fn to_frames(self, span: BeatDuration) -> f64 {
        span.get() * self.0
    }

    /// Returns the length in beats of `frames` frames. It is the inverse of
    /// [`to_frames`](Self::to_frames).
    #[inline]
    #[must_use]
    pub fn to_beats(self, frames: f64) -> BeatDuration {
        BeatDuration::new(frames / self.0)
    }
}

/// The length of one cycle of a tempo-synced effect (such as an LFO), in beats.
///
/// It is finite and greater than zero: [`new`](BeatsPerCycle::new) returns `None` otherwise. A
/// larger length gives a slower cycle. It is not an [`Hz`](crate::Hz): the two are inverse, so
/// doubling the length halves the rate. [`Beat::to_cycles`] converts a position to cycles.
#[repr(transparent)]
#[derive(PartialOrd, Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(what = "finite and above zero", valid = |raw| raw > 0.0 && raw < f64::INFINITY), Atomic)]
pub struct BeatsPerCycle(f64);

impl BeatsPerCycle {
    /// Returns the length as a [`BeatDuration`].
    #[inline]
    #[must_use]
    pub const fn span(self) -> BeatDuration {
        BeatDuration(self.0)
    }
}

/// Converts a duration to a cycle length.
///
/// # Errors
///
/// Returns an [`OutOfRange`] holding the duration's number if it is not finite and greater than
/// zero.
impl TryFrom<BeatDuration> for BeatsPerCycle {
    type Error = OutOfRange<BeatsPerCycle>;

    #[inline]
    fn try_from(span: BeatDuration) -> Result<Self, OutOfRange<BeatsPerCycle>> {
        Self::try_from(span.0)
    }
}

/// How fast a recording plays compared with its original speed: 1.0 is normal speed and 2.0 is
/// twice as fast.
///
/// Changing the rate also changes the pitch, as with a turntable (2.0 plays an octave higher); it
/// does not time-stretch. The range is 0.25 to 4.0: [`new`](PlaybackRate::new) returns `None`
/// outside it and for NaN, and so does `TryFrom<f64>`; [`clamped`](PlaybackRate::clamped) limits
/// the value instead.
///
/// # Arithmetic
///
/// `PlaybackRate` can be compared. It has no `+` or `*`: rates compose by multiplication, and
/// scaling by a bare number is how different kinds of rate get multiplied together unnoticed.
///
/// # Examples
///
/// ```
/// use tutti_units::PlaybackRate;
///
/// assert_eq!(PlaybackRate::new(0.5).map(PlaybackRate::get), Some(0.5));
/// assert_eq!(PlaybackRate::new(8.0), None);
/// assert_eq!(PlaybackRate::clamped(8.0), PlaybackRate::MAX);
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(min = 0.25, max = 4.0, neutral = 1.0), Atomic)]
pub struct PlaybackRate(f64);

impl PlaybackRate {
    /// The rate 1.0, the original speed.
    pub const UNITY: Self = Self::NEUTRAL;
}

/// How much longer time-scale modification makes a clip: output duration over input duration,
/// from 0.25 to 4.0. 1.0 leaves the length, 2.0 plays the clip at half speed and 0.5 at double
/// speed, in both cases leaving the pitch where it was.
///
/// Julius O. Smith, *Spectral Audio Signal Processing*, "Time Scale Modification": the ratio
/// `Rs / Ra` of the synthesis hop to the analysis hop. It is a fact of a clip, apart from
/// [`PlaybackRate`], which moves the pitch with the speed, and from a pitch shift, which moves the
/// pitch alone; the three compose by multiplication. The range is 0.25 to 4.0:
/// [`new`](StretchFactor::new) returns `None` outside it and for NaN, and so does
/// `TryFrom<f64>`; [`clamped`](StretchFactor::clamped) limits the value instead.
///
/// # Examples
///
/// ```
/// use tutti_units::StretchFactor;
///
/// assert_eq!(StretchFactor::new(2.0).map(StretchFactor::get), Some(2.0));
/// assert_eq!(StretchFactor::new(8.0), None);
/// assert_eq!(StretchFactor::clamped(8.0), StretchFactor::MAX);
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(min = 0.25, max = 4.0, neutral = 1.0), Atomic)]
pub struct StretchFactor(f64);

impl StretchFactor {
    /// No stretch: the output is as long as the input.
    pub const UNITY: Self = Self::NEUTRAL;
}

/// What a domain deliberately lacks is as load-bearing as what it has. Each omitted
/// operator below is a `compile_fail` example, so adding the operator fails a test.
///
/// - `Beat + Beat`: adding two beat positions has no meaning.
///
/// ```compile_fail,E0308
/// use tutti_units::Beat;
/// let _ = Beat::new(1.0) + Beat::new(2.0);
/// ```
///
/// - `Beat * f64`: scaling a position depends on where zero is.
///
/// ```compile_fail,E0369
/// use tutti_units::Beat;
/// let _ = Beat::new(1.0) * 2.0;
/// ```
///
/// - `Beat % BeatDuration`: hides the loop-start origin.
///
/// ```compile_fail,E0369
/// use tutti_units::{Beat, BeatDuration};
/// let _ = Beat::new(5.0) % BeatDuration::new(4.0);
/// ```
///
/// - `Bpm - Bpm`: a tempo difference is not a tempo.
///
/// ```compile_fail,E0369
/// use tutti_units::Bpm;
/// let _ = Bpm::new(120.0).unwrap() - Bpm::new(60.0).unwrap();
/// ```
///
/// - `Bpm * f64`, `-Bpm`, `Bpm::from(f64)`, `Unit::from_raw`: each can build a zero, negative or non-finite tempo, which a `Bpm` never is. The named replacement is the checked constructor: scale the raw number (`get`) and call `Bpm::new`, which returns `None` when the result is not a tempo.
///
/// ```compile_fail,E0369
/// use tutti_units::Bpm;
/// let _ = Bpm::new(120.0).unwrap() * 2.0;
/// ```
///
/// ```compile_fail,E0600
/// use tutti_units::Bpm;
/// let _ = -Bpm::new(120.0).unwrap();
/// ```
///
/// ```compile_fail,E0308
/// use tutti_units::Bpm;
/// let _ = Bpm::from(120.0);
/// ```
///
/// ```compile_fail,E0599
/// use tutti_units::{Bpm, Unit};
/// let _ = Bpm::from_raw(120.0);
/// ```
///
/// - `From<raw> for Unit`, `From<Unit> for raw`, so `.into()` between a unit and its bare number: a bare float must not become a unit unnamed at the call site, and a unit must not leave as a float by an `.into()` that hides which quantity it was. Build with `new`, read with `get` (generic code: the `Unit` trait's `from_raw` / `Quantity::get`).
///
/// ```compile_fail,E0277
/// use tutti_units::Beat;
/// let _: Beat = 1.0_f64.into();
/// ```
///
/// ```compile_fail,E0277
/// use tutti_units::Beat;
/// let _: f64 = Beat::new(1.0).into();
/// ```
///
/// - `BeatDuration * FramesPerBeat`, `FramesPerBeat * f64`, `FramesPerBeat + FramesPerBeat`: a beat span becomes frames only through `FramesPerBeat::to_frames` and frames become beats only through `FramesPerBeat::to_beats`, so every reader groups the product the same way; a scaled or summed rate is a different tempo, made with `Bpm::to_frames_per_beat`.
///
/// ```compile_fail,E0308
/// use tutti_units::{BeatDuration, FramesPerBeat};
/// let _ = BeatDuration::new(1.0) * FramesPerBeat::new(24_000.0).unwrap();
/// ```
///
/// ```compile_fail,E0369
/// use tutti_units::FramesPerBeat;
/// let _ = FramesPerBeat::new(24_000.0).unwrap() * 2.0;
/// ```
///
/// ```compile_fail,E0369
/// use tutti_units::FramesPerBeat;
/// let _ = FramesPerBeat::new(24_000.0).unwrap() + FramesPerBeat::new(12_000.0).unwrap();
/// ```
///
/// - A beat-synced rate is a `BeatsPerCycle` (beats per cycle), never an `Hz`: the two are inverse, since doubling the span halves the rate, so the substitution would be a silent reciprocal. `Beat::to_cycles` is the only interpreter.
///
/// ```compile_fail,E0277
/// use tutti_units::{BeatsPerCycle, Hz};
/// let _: Hz = BeatsPerCycle::new(4.0).unwrap().into();
/// ```
#[cfg(doctest)]
struct OmittedTempoOperators;

/// A section of a piece that repeats, from `start` (included) to `end` (not included) in beats.
///
/// A `LoopRange` is always finite and has a length greater than zero. Create one with
/// [`LoopRange::new`], or with `TryFrom<Range<Beat>>`, which says why a range was refused. For a
/// range of control values that may be unbounded, see [`LineRange`](crate::LineRange).
///
/// # Examples
///
/// ```
/// use tutti_units::{Beat, LoopRange};
///
/// let region = LoopRange::new(Beat::new(4.0), Beat::new(8.0)).unwrap();
/// // Past the end a beat wraps back, keeping its overshoot.
/// assert_eq!(region.wrap(Beat::new(9.5)), Beat::new(5.5));
/// // An empty or reversed region is no region.
/// assert!(LoopRange::new(Beat::new(8.0), Beat::new(8.0)).is_none());
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LoopRange {
    start: Beat,
    end: Beat,
}

/// The error returned when a range of beats cannot be a [`LoopRange`].
#[derive(Clone, Copy, Debug, PartialEq, thiserror::Error)]
pub enum TryFromLoopRangeError {
    /// A bound is NaN or infinite.
    #[error("a loop's bounds must be finite beats, not {}..{}", .start.get(), .end.get())]
    NotFinite {
        /// The start that was given.
        start: Beat,
        /// The end that was given.
        end: Beat,
    },
    /// The end is the start: a loop of no length.
    #[error("a loop cannot be empty (both bounds at beat {})", .at.get())]
    Empty {
        /// The beat both bounds are at.
        at: Beat,
    },
    /// The end is before the start.
    #[error("a loop's end ({}) must come after its start ({})", .end.get(), .start.get())]
    Reversed {
        /// The start that was given.
        start: Beat,
        /// The end that was given.
        end: Beat,
    },
}

/// Creates a loop from `start..end`.
///
/// # Errors
///
/// Returns a [`TryFromLoopRangeError`] if a bound is not finite, or if the end is not after the
/// start.
impl TryFrom<core::ops::Range<Beat>> for LoopRange {
    type Error = TryFromLoopRangeError;

    fn try_from(range: core::ops::Range<Beat>) -> Result<Self, TryFromLoopRangeError> {
        let (start, end) = (range.start, range.end);
        if !(start.get().is_finite() && end.get().is_finite()) {
            Err(TryFromLoopRangeError::NotFinite { start, end })
        } else if end == start {
            Err(TryFromLoopRangeError::Empty { at: start })
        } else if end < start {
            Err(TryFromLoopRangeError::Reversed { start, end })
        } else {
            Ok(Self { start, end })
        }
    }
}

#[cfg(feature = "serde")]
mod loop_range_serde {
    use super::{Beat, LoopRange};
    use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};

    /// Serializes as a `(start, end)` pair.
    #[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
    impl Serialize for LoopRange {
        fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
            (self.start, self.end).serialize(s)
        }
    }

    /// Deserializes a `(start, end)` pair.
    ///
    /// # Errors
    ///
    /// Returns an error if the input is not a pair of beats, or if the range is refused by
    /// `TryFrom<Range<Beat>>`.
    #[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
    impl<'de> Deserialize<'de> for LoopRange {
        fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
            let (start, end) = <(Beat, Beat)>::deserialize(d)?;
            Self::try_from(start..end).map_err(D::Error::custom)
        }
    }
}

impl LoopRange {
    /// Creates a loop from `start` to `end`, or returns `None` if it is not finite, empty or
    /// reversed. `TryFrom<Range<Beat>>` is the same check, and says why.
    pub fn new(start: Beat, end: Beat) -> Option<Self> {
        Self::try_from(start..end).ok()
    }

    /// Returns the first beat of the region, inclusive.
    #[inline]
    pub fn start(self) -> Beat {
        self.start
    }

    /// Returns the end of the region, exclusive.
    #[inline]
    pub fn end(self) -> Beat {
        self.end
    }

    /// Returns the length in beats; always positive, by construction.
    #[inline]
    #[must_use]
    pub fn length(self) -> BeatDuration {
        self.end - self.start
    }

    /// Returns `true` if `start <= beat < end`.
    #[inline]
    #[must_use]
    pub fn contains(self, beat: Beat) -> bool {
        beat >= self.start && beat < self.end
    }

    /// Returns where a playhead lands after moving from `from` to `to` while this loop is
    /// active.
    ///
    /// If the move crosses the end of the loop, the result wraps back into the loop, keeping the
    /// overshoot. If `from` is already at or past the end, the loop is not active yet and `to`
    /// is returned unchanged: turning on a loop that ends behind the playhead does not make the
    /// playhead jump.
    ///
    /// ```
    /// use tutti_units::{Beat, LoopRange};
    /// let region = LoopRange::new(Beat::new(4.0), Beat::new(8.0)).unwrap();
    /// assert_eq!(region.advance(Beat::new(7.5), Beat::new(8.5)), Beat::new(4.5));
    /// assert_eq!(region.advance(Beat::new(9.0), Beat::new(9.5)), Beat::new(9.5));
    /// ```
    #[inline]
    pub fn advance(self, from: Beat, to: Beat) -> Beat {
        if from < self.end { self.wrap(to) } else { to }
    }

    /// Returns `beat` wrapped back into the loop, keeping any overshoot past the end.
    ///
    /// A beat below the end is returned unchanged.
    #[inline]
    pub fn wrap(self, beat: Beat) -> Beat {
        if beat < self.end {
            return beat;
        }
        let wrapped = self.start + (beat - self.start).rem_euclid(self.length());
        // `start + rem` can round up to `end` when `rem` is within an ulp of
        // the length (a sub-frame loop makes that common). `end` is outside
        // the region, and a clock parked on it would read the loop as armed
        // behind and stop wrapping: clamp to the last beat inside.
        if wrapped < self.end {
            wrapped
        } else {
            Beat::new(self.end.get().next_down()).max(self.start)
        }
    }
}

#[cfg(test)]
mod tests;
