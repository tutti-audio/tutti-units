// Tempo, timeline position, and the rates a clip is read at.

use super::*;
use crate::Unit;

/// Tempo in beats per minute: finite and at least the smallest normal `f64`.
///
/// [`new`](Self::new) refuses NaN, the infinities, zero, negative numbers and subnormals;
/// there is no musical ceiling or floor here (a UI limit such as 20 to 999 is
/// the caller's). Distinct from `Hz`: beats/minute, not cycles/second.
///
/// `f64`-backed because every real consumer widens tempo to f64 for beat math
/// (beats ↔ seconds conversions with sample-accurate precision), and f32 BPM
/// would silently round-trip through the widening conversion at every read.
///
/// There is no `Unit` impl and no `From<f64>`: both would be an unchecked
/// constructor.
///
/// [`get`](Self::get) is for a boundary the unit types do not cross (C ABI,
/// IPC, WIT) or for beat math.
///
/// ```
/// use tutti_units::Bpm;
///
/// assert_eq!(Bpm::new(120.0).map(Bpm::get), Some(120.0));
/// assert_eq!(Bpm::new(0.0), None);
/// assert_eq!(Bpm::new(f64::NAN), None);
/// ```
#[repr(transparent)]
#[derive(PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "f64", into = "f64"))]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[unit(range(error = TryFromBpmError, what = "a tempo: finite and at least the smallest normal f64", valid = |raw| raw >= f64::MIN_POSITIVE && raw < f64::INFINITY), Atomic)]
pub struct Bpm(f64);

// NOT `Additive`: the difference of two tempos is not a tempo, and
// returning `Bpm` would let it be fed to a beat-rate calculation. Use
// `is_apart_by_more_than` for the "did the tempo move?" test.
// NOT `Scalable`, and no `Neg`: a scaled or negated tempo can leave the range
// (a negative factor, an overflow). Scale the raw number and call `new`.
impl Bpm {
    /// Returns the smaller of the two, in this unit.
    #[inline]
    #[must_use]
    pub fn min(self, other: Bpm) -> Bpm {
        Bpm(self.0.min(other.0))
    }

    /// Returns the larger of the two, in this unit.
    #[inline]
    #[must_use]
    pub fn max(self, other: Bpm) -> Bpm {
        Bpm(self.0.max(other.0))
    }

    /// Clamps into `min..=max`, in this unit.
    ///
    /// # Panics
    ///
    /// Panics if `min > max`, matching `f64::clamp`.
    #[inline]
    #[must_use]
    pub fn clamp(self, min: Bpm, max: Bpm) -> Bpm {
        Bpm(self.0.clamp(min.0, max.0))
    }

    /// The tempo of a beat that lasts `period`: 60 over its seconds. `None`
    /// when `period` is zero, negative or not finite (no tempo has such a beat), or so
    /// short that 60 over it overflows `Bpm`'s range.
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

    /// How long one beat lasts at this tempo: 60 over its beats per minute,
    /// the inverse of [`from_beat_period`](Self::from_beat_period). A tempo
    /// below about `3.3e-307` has an infinite period, which
    /// `from_beat_period` answers with `None`.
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

    /// The beats that pass over `span` at this tempo: its beats per minute
    /// times `span` over 60. A negative span gives a negative duration.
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

    /// The frames one beat spans at this tempo and `rate`: `rate` times 60
    /// over the beats per minute. `None` when the count is not finite (a tempo
    /// too slow for an `f64` count of frames, such as the smallest `Bpm`).
    ///
    /// ```
    /// use tutti_units::{Bpm, SampleRate};
    /// let rate = SampleRate::new(48_000.0).unwrap();
    /// assert_eq!(Bpm::new(120.0).unwrap().to_frames_per_beat(rate).map(|f| f.get()), Some(24_000.0));
    /// assert_eq!(Bpm::new(f64::MIN_POSITIVE).unwrap().to_frames_per_beat(rate), None);
    /// ```
    #[inline]
    #[must_use]
    pub fn to_frames_per_beat(self, rate: SampleRate) -> Option<FramesPerBeat> {
        FramesPerBeat::new(rate.get() * 60.0 / self.0)
    }

    /// Whether this tempo differs from `other` by more than `epsilon`, a
    /// tolerance in beats per minute (the unit is the tolerance's, not a tempo
    /// that is played).
    ///
    /// The transport clock re-derives its per-sample beat increment only when
    /// the tempo actually moved; comparing floats for equality would re-derive
    /// on every buffer from ULP noise.
    #[inline]
    #[must_use]
    pub fn is_apart_by_more_than(self, other: Bpm, epsilon: Bpm) -> bool {
        (self.0 - other.0).abs() > epsilon.0
    }
}

/// 120 BPM, the tempo a new transport runs at.
impl Default for Bpm {
    #[inline]
    fn default() -> Bpm {
        Bpm::new(120.0).unwrap()
    }
}

impl core::fmt::Display for Bpm {
    #[inline]
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Display::fmt(&self.0, f)
    }
}

/// A position on the musical timeline, in beats.
///
/// A *position*, not a duration — beat 4.0 is where the fifth beat starts,
/// not "four beats long". Distinct from [`Bpm`], which is a rate.
///
/// `f64`-backed for the same reason as `Bpm`: an `f32` cannot resolve
/// sub-beat detail past ~beat 16384 (its ULP exceeds 0.002 beats), which is
/// audible as automation stair-stepping in a long project.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[unit(Default, Ordered, Bounded, Affine(BeatDuration), Serde, Atomic)]
pub struct Beat(f64);
// NOT `Additive`: `Beat + Beat` has no meaning without an origin.
// NOT `Scalable`: scaling a position depends on where zero is — scale the
// duration and add it.
// NOT `Modular`: `beat % len` silently assumes the cycle starts at beat 0,
// which invites an off-by-a-loop-start bug. The real operation is
// `(beat - start) % len + start`, where the origin is explicit.
impl Beat {
    /// The checked constructor for a beat entering from outside (a file, the
    /// wire, an app list): `None` for NaN and the infinities, which
    /// [`new`](Self::new) takes unchecked.
    #[inline]
    #[must_use]
    pub fn finite(raw: f64) -> Option<Beat> {
        raw.is_finite().then_some(Beat(raw))
    }

    /// The start of the beat this position falls in.
    #[inline]
    #[must_use]
    pub fn floor(self) -> Beat {
        Beat(libm::floor(self.0))
    }

    /// How far into the current beat this position is — a *displacement* from
    /// [`floor`](Self::floor), not a position. In `[0, 1)` for every finite
    /// position; NaN and the infinities give NaN.
    ///
    /// A position a hair under a whole beat (`-1e-20`) is within rounding of
    /// the next beat; it gives the largest value under 1 rather than 1.
    #[inline]
    #[must_use]
    pub fn fract(self) -> BeatDuration {
        let f = self.0 - libm::floor(self.0);
        BeatDuration(if f >= 1.0 { 1.0_f64.next_down() } else { f })
    }

    /// Returns where this beat falls on a beat-synced clock of `span`, in
    /// unwrapped cycles: the beat divided by the span, in `f64`. The one place
    /// a beat span is interpreted.
    ///
    /// The divisor is a span, not a frequency: doubling it makes the clock
    /// slower. Unwrapped, so a stepped shape reads its cycle index off the
    /// integer part.
    #[inline]
    #[must_use]
    pub fn to_cycles(self, span: BeatsPerCycle) -> f64 {
        self.0 / span.0
    }
}

// ── Playback rates ──────────────────────────────────────────────────────────

/// Varispeed: how fast a clip plays relative to its recorded rate.
///
/// **Couples pitch to speed**, exactly like changing a turntable's speed —
/// 2.0 plays twice as fast an octave up. When pitch must stay put, that is a
/// time-stretch, a different operation with different DSP.
///
/// **Range-checked**: [`new`](Self::new) refuses NaN, the infinities and
/// anything outside [`MIN`](Self::MIN)..=[`MAX`](Self::MAX) (`0.25..=4.0`, a
/// resampler limit), and so do `TryFrom<f64>` and serde, so no backend setter
/// can accept a speed another rejects.
/// [`clamped`](Self::clamped) is the one saturating constructor, for a value
/// that arrives from a knob or a document; [`Unit::from_raw`] is it too, since
/// a parameter cell holds any float. A NaN rate cannot exist.
///
/// ```
/// use tutti_units::PlaybackRate;
///
/// assert_eq!(PlaybackRate::new(0.5).map(PlaybackRate::get), Some(0.5));
/// assert_eq!(PlaybackRate::new(8.0), None);
/// assert_eq!(PlaybackRate::clamped(8.0), PlaybackRate::MAX);
/// ```
#[repr(transparent)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "f64", into = "f64"))]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[unit(range(error = TryFromPlaybackRateError, min = 0.25, max = 4.0, neutral = 1.0), Atomic)]
pub struct PlaybackRate(f64);
// NOT `Additive`: 2× plus 2× is not 4× — rates compose by multiplication.
// NOT `Scalable`: scaling by a bare `f64` is how rate kinds get multiplied
// together unnoticed; a consumer composes a playback rate with its other rates by name.
impl PlaybackRate {
    /// Normal speed.
    pub const UNITY: Self = Self::NEUTRAL;
}

/// Absolute position within a wave, measured in samples.
///
/// Fractional positions are allowed so interpolating readers can address
/// between two integer sample indices. `f64`-backed because sample offsets
/// into long buffers routinely exceed `f32`'s integer-precision range and
/// the fractional part must survive sample-accurate arithmetic.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[unit(Default, Ordered, Bounded, Additive, Scalable, Serde, Atomic)]
pub struct SamplePosition(f64);
// Self-closed rather than paired with a duration type: `Samples`
// (samples.rs) is the frame-count vocabulary but is `usize`-backed, and
// `SamplePosition` is deliberately fractional so interpolating readers can
// address between integer indices — a `Sub` returning `Samples` would silently
// truncate.
//
// The omission ships with its replacements, per the rule: `advanced_by` is
// `pos + Samples` (exact — the fraction survives), and `to_samples_floor` /
// `to_samples_ceil` are the conversions back, named for their rounding the way
// `Seconds::to_samples*` is. An operator could not carry that choice; that is
// why this is three methods rather than an `impl Add`.

impl SamplePosition {
    /// The integer sample index this position falls in.
    #[inline]
    #[must_use]
    pub fn floor(self) -> SamplePosition {
        SamplePosition(libm::floor(self.0))
    }

    /// The interpolation fraction between this index and the next, in `[0, 1)`
    /// for every finite position; NaN and the infinities give NaN.
    ///
    /// A position a hair under a whole index (`-1e-20`) gives the largest value
    /// under 1 rather than 1, as [`Beat::fract`] does.
    #[inline]
    #[must_use]
    pub fn fract(self) -> f64 {
        let f = self.0 - libm::floor(self.0);
        if f >= 1.0 { 1.0_f64.next_down() } else { f }
    }

    /// This position advanced by a frame count.
    ///
    /// The named replacement for `SamplePosition + Samples`, which the omission
    /// note above forbids: `Samples` is `usize` and this is fractional, so an
    /// affine pairing would have to round *somewhere*, and an operator has
    /// nowhere to put the choice. A method does — advancing is exact (the
    /// fractional part survives), and the caller picks the rounding only when it
    /// converts back, with [`to_samples_floor`](Self::to_samples_floor) or
    /// [`to_samples_ceil`](Self::to_samples_ceil).
    ///
    /// For example, a preload window: "keep `window` frames resident starting
    /// from `entry`" is `entry.advanced_by(window)`, keeping the fraction that
    /// rounding each side first would lose.
    #[inline]
    #[must_use]
    pub fn advanced_by(self, frames: Samples) -> SamplePosition {
        SamplePosition::new(self.0 + frames.get() as f64)
    }

    /// Whole frames fully elapsed before this position — rounds **down**.
    ///
    /// The *counting* form, mirroring [`Seconds::to_samples_floor`]. "How many
    /// complete frames are behind this cursor."
    ///
    /// Saturates at zero: a negative position has no frames behind it, and
    /// `as usize` on a negative `f64` is 0 in Rust but by saturation rather than
    /// by intent — stating it here means a caller cannot read the cast and
    /// wonder.
    #[inline]
    #[must_use]
    pub fn to_samples_floor(self) -> Samples {
        Samples::new(libm::floor(self.0).max(0.0) as usize)
    }

    /// Whole frames needed to *contain* this position — rounds **up**.
    ///
    /// The *allocation* form, mirroring [`Seconds::to_samples_ceil`]. A buffer
    /// sized to hold everything up to a fractional position must include the
    /// frame that position falls inside, so rounding down under-allocates for
    /// every non-integer input.
    ///
    /// This is the one a preload window wants: the window ends mid-frame, and
    /// that frame has to be resident or the reader interpolates against data it
    /// does not have.
    #[inline]
    #[must_use]
    pub fn to_samples_ceil(self) -> Samples {
        Samples::new(libm::ceil(self.0).max(0.0) as usize)
    }
}

/// A span on the timeline, measured in beats.
///
/// Distinct from [`Beat`]: subtracting one position from another
/// yields a duration, not a position. `f64`-backed to match beat-position
/// precision.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[unit(
    Ordered, Bounded, Additive, Signed, Scalable, Ratio, Modular, Serde, Atomic
)]
pub struct BeatDuration(f64);
// `dur / dur -> f64` answers "how many of these fit", which is how a beat span
// converts to a sample count against a per-sample span.

impl BeatDuration {
    /// This span in seconds at `tempo`.
    ///
    /// For *duration* readouts — a clip length, a UI-facing time display. It is
    /// deliberately **not** the conversion the per-sample transport path uses:
    /// the transport's `beats_per_sample` computes
    /// `(tempo / 60) / sample_rate`, the one spelling every reader placing a
    /// beat in a block divides by (the two groupings round differently, and
    /// readers must agree). Routing those sites through this method would
    /// silently re-associate the arithmetic. Two conversions, two call sites,
    /// on purpose. (No clock steps by either: a playhead is a frame count,
    /// the transport's `TimelineSegment`.)
    #[inline]
    #[must_use]
    pub fn to_seconds(self, tempo: Bpm) -> Seconds {
        // A tempo too slow for a finite seconds-per-beat reads as zero, not inf.
        if !(60.0 / tempo.0).is_finite() {
            return Seconds::new(0.0);
        }
        Seconds::new(self.0 * 60.0 / tempo.get())
    }

    /// Magnitude, discarding direction.
    #[inline]
    #[must_use]
    pub fn abs(self) -> BeatDuration {
        BeatDuration(self.0.abs())
    }

    /// The remainder in `[0, |rhs|)`, for a finite `self` and a finite non-zero
    /// `rhs`. A zero `rhs` or a NaN gives NaN. An infinite `rhs` is outside
    /// that contract: a negative `self` gives `f64::MAX` there, and a non-negative
    /// one is returned unchanged, as before.
    ///
    /// `%` on floats keeps the sign of the dividend, so a negative overshoot
    /// would wrap *outside* the span. This is the wrapping-safe form. A
    /// negative `self` a hair under a whole span rounds up to the span itself
    /// in `f64::rem_euclid`; it gives the largest value under the span instead.
    #[inline]
    #[must_use]
    pub fn rem_euclid(self, rhs: BeatDuration) -> BeatDuration {
        let r = crate::maths::rem_euclid_f64(self.0, rhs.0);
        let span = rhs.0.abs();
        BeatDuration(if r >= span { span.next_down() } else { r })
    }
}

/// How many frames one beat spans at a tempo and a rate: finite and above
/// zero, so a tempo too slow for a finite count of frames has none (the
/// clock does not move).
///
/// The one conversion between a span of beats and a count of frames: a
/// reader placing a beat in a block multiplies a [`BeatDuration`] by it
/// ([`to_frames`](Self::to_frames)), and one stepping back from frames
/// divides by it ([`to_beats`](Self::to_beats)), so every reader groups
/// the arithmetic the same way and lands a beat on the same frame.
///
/// Made from a tempo with [`Bpm::to_frames_per_beat`].
///
/// ```
/// use tutti_units::{BeatDuration, Bpm, FramesPerBeat, SampleRate};
///
/// let fpb = Bpm::new(120.0).unwrap().to_frames_per_beat(SampleRate::new(48_000.0).unwrap()).unwrap();
/// assert_eq!(fpb.get(), 24_000.0);
/// assert_eq!(fpb.to_frames(BeatDuration::new(-0.5)), -12_000.0);
/// assert_eq!(fpb.to_beats(6_000.0), BeatDuration::new(0.25));
/// assert_eq!(FramesPerBeat::new(f64::INFINITY), None);
/// ```
#[repr(transparent)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "f64", into = "f64"))]
#[derive(PartialOrd, Clone, Copy, Debug, PartialEq, Unit)]
#[unit(range(error = TryFromFramesPerBeatError, what = "finite and above zero", valid = |raw| raw > 0.0 && raw <= f64::MAX), Atomic)]
pub struct FramesPerBeat(f64);
// NOT `Additive` or `Scalable`: a rate between two measures composes only by
// converting through them, which `to_frames` and `to_beats` name.
impl FramesPerBeat {
    /// The frames `span` covers, `span` times this: fractional, and negative
    /// for a negative span. A bare `f64` because no unit holds a signed
    /// fractional count of frames; `first_frame_at_or_after` and its kin take
    /// it.
    #[inline]
    #[must_use]
    pub fn to_frames(self, span: BeatDuration) -> f64 {
        span.get() * self.0
    }

    /// The beats `frames` span, `frames` over this: the inverse of
    /// [`to_frames`](Self::to_frames), over the same bare count of frames.
    #[inline]
    #[must_use]
    pub fn to_beats(self, frames: f64) -> BeatDuration {
        BeatDuration::new(frames / self.0)
    }
}

/// A cycle's length in beats, for a clock that follows the transport: finite
/// and above zero, so a cycle position is always the beat divided by it.
///
/// A larger span is slower. `new` takes beats, and serde reads and writes
/// the bare `f64` and refuses what `new` refuses.
#[repr(transparent)]
#[derive(PartialOrd)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "f64", into = "f64"))]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[unit(range(error = TryFromBeatsPerCycleError, what = "a cycle span: finite and above zero beats", valid = |raw| raw > 0.0 && raw < f64::INFINITY), Atomic)]
pub struct BeatsPerCycle(f64);

impl BeatsPerCycle {
    /// Returns the span as a [`BeatDuration`].
    #[inline]
    #[must_use]
    pub const fn span(self) -> BeatDuration {
        BeatDuration(self.0)
    }
}

impl TryFrom<BeatDuration> for BeatsPerCycle {
    type Error = TryFromBeatsPerCycleError;

    #[inline]
    fn try_from(span: BeatDuration) -> Result<Self, TryFromBeatsPerCycleError> {
        Self::try_from(span.0)
    }
}

/// What a family deliberately lacks is as load-bearing as what it has. Each omitted
/// operator below is a `compile_fail` example, so adding the operator fails a test.
///
/// - `Beat + Beat`: adding two timeline positions has no meaning.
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
struct OmittedTransportOperators;

#[cfg(test)]
mod tests;
