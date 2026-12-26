//! `Beat`, `BeatDuration`, `Bpm`, `FramesPerBeat`, `PlaybackRate`, `StretchFactor` and `LoopRange`.

use crate::{SampleRate, Seconds, Unit};

/// A position in a piece of music, in beats from its start: beat 4.0 begins the fifth beat.
///
/// A beat here is a quarter note, whatever the time signature. Create one with [`Beat::new`]. The
/// distance between two is a [`BeatDuration`] and the speed a [`Bpm`].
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
///
/// # Why a quarter note
///
/// In 7/8 a bar is 3.5 beats long. That is how `tutti-music` measures positions and how plugin
/// formats count them (VST3's `TQuarterNotes`, VST2's `ppqPos`), and it keeps tempo and time
/// signature independent.
///
/// The value is an `f64`, because an `f32` cannot resolve detail within a beat past about beat
/// 16384.
///
/// # Arithmetic
///
/// A `Beat` can be compared, moved by a [`BeatDuration`] and subtracted from another `Beat`.
///
/// It has no `Beat + Beat`, because two positions do not add, and no `*`, because scaling a
/// position depends on where zero is. It has no `%`: `beat % len` assumes the cycle starts at beat
/// 0, so write `(beat - start) % len + start`.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(Default, Ordered, Bounded, Affine(BeatDuration), Atomic)]
pub struct Beat(f64);

impl Beat {
    /// Returns this position rounded down to a whole beat.
    ///
    /// # Examples
    ///
    /// `floor` and [`fract`](Self::fract) split a position in two, also before the start:
    ///
    /// ```
    /// use tutti_units::{Beat, BeatDuration};
    ///
    /// assert_eq!(Beat::new(2.75).floor(), Beat::new(2.0));
    /// assert_eq!(Beat::new(2.75).fract(), BeatDuration::new(0.75));
    /// assert_eq!(Beat::new(-0.25).floor(), Beat::new(-1.0));
    /// assert_eq!(Beat::new(-0.25).fract(), BeatDuration::new(0.75));
    /// ```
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
    ///
    /// See the [example of `floor`](Self::floor).
    #[inline]
    #[must_use]
    pub fn fract(self) -> BeatDuration {
        let f = self.0 - libm::floor(self.0);
        BeatDuration(if f >= 1.0 { 1.0_f64.next_down() } else { f })
    }
}

/// A tempo in beats per minute, a beat being a quarter note ([`Beat`]).
///
/// Create one with [`Bpm::new`], which returns `None` unless the value is finite and above zero.
/// The default is 120.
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
///
/// # Range
///
/// The smallest tempo is `f64::MIN_POSITIVE`. There is no limit to a musical range, so an
/// application that wants 20 to 999 checks that itself.
///
/// # Arithmetic
///
/// `Bpm` can be compared. It has no `-`, because the difference of two tempos is not a tempo: use
/// [`abs_diff`](Bpm::abs_diff).
///
/// It has no `*`, negation or `From<f64>`, because each could build a tempo that is zero, negative
/// or infinite. Scale the number from `get` and call `new`.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(min = f64::MIN_POSITIVE, max = f64::MAX, neutral = 120.0), Atomic)]
pub struct Bpm(f64);

impl Bpm {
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

/// A length of music in beats, such as the distance between two [`Beat`]s. It can be negative.
///
/// Create one with [`BeatDuration::new`].
///
/// # Examples
///
/// Four beats at 120 BPM last two seconds:
///
/// ```
/// use tutti_units::{BeatDuration, Bpm, Seconds};
///
/// let bar = BeatDuration::new(4.0);
/// assert_eq!(bar.to_seconds(Bpm::new(120.0).unwrap()), Seconds::new(2.0));
/// ```
///
/// # Arithmetic
///
/// Durations can be compared, added, subtracted, negated, scaled by an `f64` and divided by each
/// other to give an `f64`.
///
/// `%` gives a remainder with the sign of the left side. Use
/// [`rem_euclid`](BeatDuration::rem_euclid) to wrap a negative duration into a span.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(
    Default, Ordered, Bounded, Additive, Signed, Scalable, Ratio, Modular, Atomic
)]
pub struct BeatDuration(f64);
impl BeatDuration {
    /// Returns how long this many beats last at `tempo`.
    ///
    /// A tempo so slow that one beat has no finite length in seconds gives zero.
    ///
    /// Use this for a display, such as the length of a clip. To convert beats to frames, use
    /// [`FramesPerBeat`], which rounds the same way everywhere.
    ///
    /// See the [type's example](BeatDuration#examples).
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
    ///
    /// # Examples
    ///
    /// The length without its direction:
    ///
    /// ```
    /// use tutti_units::BeatDuration;
    ///
    /// assert_eq!(BeatDuration::new(-1.5).abs(), BeatDuration::new(1.5));
    /// ```
    #[inline]
    #[must_use]
    pub fn abs(self) -> BeatDuration {
        BeatDuration(self.0.abs())
    }

    /// Returns the remainder of dividing by `rhs`, in `[0, |rhs|)`.
    ///
    /// A zero `rhs` or a NaN gives NaN, and the result for an infinite `rhs` is not specified. A
    /// `self` just below a whole span gives the largest value below the span, not the span itself.
    ///
    /// # Examples
    ///
    /// One beat before the start of a four-beat bar is its fourth beat:
    ///
    /// ```
    /// use tutti_units::BeatDuration;
    ///
    /// let bar = BeatDuration::new(4.0);
    /// assert_eq!(BeatDuration::new(-1.0).rem_euclid(bar), BeatDuration::new(3.0));
    /// ```
    #[inline]
    #[must_use]
    pub fn rem_euclid(self, rhs: BeatDuration) -> BeatDuration {
        let r = crate::maths::rem_euclid_f64(self.0, rhs.0);
        let span = rhs.0.abs();
        BeatDuration(if r >= span { span.next_down() } else { r })
    }
}

/// The number of audio frames in one beat, at a given tempo and sample rate.
///
/// It is `rate * 60 / bpm`. Get one from [`Bpm::to_frames_per_beat`], or
/// [`FramesPerBeat::new`], which returns `None` unless the value is finite and above zero.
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
///
/// # Why use it
///
/// Convert between [`BeatDuration`] and frames with [`to_frames`](FramesPerBeat::to_frames) and
/// [`to_beats`](FramesPerBeat::to_beats). Then every part of a program groups the arithmetic the
/// same way and puts a beat on the same frame.
///
/// # Arithmetic
///
/// `FramesPerBeat` can be compared. It has no `+` or `*`, and `BeatDuration * FramesPerBeat` does
/// not compile. A scaled rate is a different tempo, made with [`Bpm::to_frames_per_beat`].
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(min = f64::MIN_POSITIVE, max = f64::MAX), Atomic)]
pub struct FramesPerBeat(f64);

impl FramesPerBeat {
    /// Returns the number of frames in `span`, which may be fractional or negative.
    ///
    /// See the [type's example](FramesPerBeat#examples).
    #[inline]
    #[must_use]
    pub fn to_frames(self, span: BeatDuration) -> f64 {
        span.get() * self.0
    }

    /// Returns the length in beats of `frames` frames. It is the inverse of
    /// [`to_frames`](Self::to_frames).
    ///
    /// See the [type's example](FramesPerBeat#examples).
    #[inline]
    #[must_use]
    pub fn to_beats(self, frames: f64) -> BeatDuration {
        BeatDuration::new(frames / self.0)
    }
}

/// How fast a recording plays compared with its original speed: 2.0 is twice as fast.
///
/// The pitch changes with it, as on a turntable: 2.0 plays an octave higher. To change the length
/// without the pitch, see [`StretchFactor`].
///
/// Create one with [`PlaybackRate::new`], which returns `None` outside 0.25 to 4.0 and for NaN.
/// [`clamped`](PlaybackRate::clamped) moves a value into the range. The default is 1.0.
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
///
/// # Arithmetic
///
/// `PlaybackRate` can be compared. It has no `+` or `*`, so that different kinds of rate are not
/// multiplied together unnoticed.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(min = 0.25, max = 4.0, neutral = 1.0), Atomic)]
pub struct PlaybackRate(f64);

impl PlaybackRate {
    /// The rate 1.0, the original speed.
    pub const UNITY: Self = Self::NEUTRAL;
}

/// How much longer a clip becomes when stretched without changing its pitch, from 0.25 to 4.0.
///
/// It is the output length over the input length: 1.0 leaves the length, 2.0 plays at half speed
/// and 0.5 at double speed. This is called *time-scale modification*.
///
/// Create one with [`StretchFactor::new`], which returns `None` outside the range and for NaN.
/// [`clamped`](StretchFactor::clamped) moves a value into the range. The default is 1.0.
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
///
/// # Background
///
/// In Julius O. Smith, *Spectral Audio Signal Processing*, "Time Scale Modification", it is the
/// ratio `Rs / Ra` of the synthesis hop to the analysis hop.
///
/// It is separate from [`PlaybackRate`], which moves the pitch with the speed, and from a pitch
/// shift, which moves the pitch alone. The three compose by multiplication.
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
/// - `Bpm * f64`, `-Bpm`, `Bpm::from(f64)`: each can build a zero, negative or non-finite tempo,
///   which a `Bpm` never is. The named replacement is the checked constructor: scale the raw number
///   (`get`) and call `Bpm::new`, which returns `None` when the result is not a tempo.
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
///
/// - `From<raw> for Unit`, `From<Unit> for raw`, so `.into()` between a unit and its bare number: a
///   bare float must not become a unit unnamed at the call site, and a unit must not leave as a
///   float by an `.into()` that hides which quantity it was. Build with `new`, read with `get`
///   (generic code: the `Unit` trait's `from_raw` / `Quantity::get`).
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
/// - `BeatDuration * FramesPerBeat`, `FramesPerBeat * f64`, `FramesPerBeat + FramesPerBeat`: a beat
///   span becomes frames only through `FramesPerBeat::to_frames` and frames become beats only
///   through `FramesPerBeat::to_beats`, so every reader groups the product the same way; a scaled
///   or summed rate is a different tempo, made with `Bpm::to_frames_per_beat`.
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
#[cfg(doctest)]
struct OmittedTempoOperators;

/// A section of a piece that repeats, from `start` up to but not including `end`, in beats.
///
/// It is always finite and longer than zero. Create one with [`LoopRange::new`], or with
/// `TryFrom<Range<Beat>>`, which says why a range was refused.
///
/// # Examples
///
/// ```
/// use tutti_units::{Beat, LoopRange};
///
/// let region = LoopRange::new(Beat::new(4.0), Beat::new(8.0)).unwrap();
/// assert!(region.contains(Beat::new(7.5)));
/// assert!(!region.contains(Beat::new(8.0)));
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
    ///
    /// See the [type's example](LoopRange#examples).
    pub fn new(start: Beat, end: Beat) -> Option<Self> {
        Self::try_from(start..end).ok()
    }

    /// Returns the first beat of the region, inclusive.
    ///
    /// # Examples
    ///
    /// The bounds and the length of a two-bar loop in 4/4:
    ///
    /// ```
    /// use tutti_units::{Beat, BeatDuration, LoopRange};
    ///
    /// let region = LoopRange::new(Beat::new(8.0), Beat::new(16.0)).unwrap();
    /// assert_eq!((region.start(), region.end()), (Beat::new(8.0), Beat::new(16.0)));
    /// assert_eq!(region.length(), BeatDuration::new(8.0));
    /// ```
    #[inline]
    pub fn start(self) -> Beat {
        self.start
    }

    /// Returns the end of the region, exclusive.
    ///
    /// See the [example of `start`](Self::start).
    #[inline]
    pub fn end(self) -> Beat {
        self.end
    }

    /// Returns the length in beats; always positive, by construction.
    ///
    /// See the [example of `start`](Self::start).
    #[inline]
    #[must_use]
    pub fn length(self) -> BeatDuration {
        self.end - self.start
    }

    /// Returns `true` if `start <= beat < end`.
    ///
    /// See the [type's example](LoopRange#examples), which shows that the end is outside.
    #[inline]
    #[must_use]
    pub fn contains(self, beat: Beat) -> bool {
        beat >= self.start && beat < self.end
    }
}

#[cfg(test)]
mod tests;
