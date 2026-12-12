//! Unit newtypes for DSP and transport parameters.
//!
//! Each newtype is `#[repr(transparent)]` around its raw number (a float for a
//! continuous quantity, an integer for a count) — zero-cost at runtime, but
//! distinct at compile time so `Hz` and `Seconds` cannot be swapped by
//! accident. The [`Unit`] marker trait carries the raw type as an
//! associated type so a cell or a parameter can be generic over the unit.
//!
//! [`SampleRate`] is defined here too, the one type a rate is spelled with.
//!
//! # Some units are labels, some are checked
//!
//! A float unit is a name on a float, not a validated value: `Velocity::new(-3.0)`
//! builds. The range such a type documents is what its named constructors and
//! methods produce (`clamped`, `wrapped`, `wrap`), not what a value built
//! with `new` holds. The range-checked units (`new` returns an `Option`) are
//! [`Bpm`], [`Bipolar`], [`Pan`], [`Balance`], [`Spread`], [`Feedback`], [`Mix`], [`BitDepth`] and
//! [`HoldFactor`], which no hand-built value leaves. Those with a declared
//! neutral also saturate through [`Unit::from_raw`], a NaN reading the neutral
//! and an infinity the nearer bound.
//!
//! # Non-finite input
//!
//! One rule for every `clamped` (`Velocity`, `CompressionRatio` and `Q`, the units
//! `#[derive(Unit)]` writes over an `f64`): a NaN comes out as
//! NaN, and an infinity saturates at the bound on its side (an unbounded side stays
//! infinite). A constructor never invents a finite value for a NaN, so a caller that guards
//! non-finite values downstream, by holding the last good one, still sees the
//! NaN and can do so. Where no finite value must reach a cell, the caller
//! guards before the constructor.
//!
//! The wraps ([`Phase::wrapped`], [`Azimuth::wrap`], [`Beat::fract`],
//! [`SamplePosition::fract`], [`BeatDuration::rem_euclid`]) give their
//! half-open range for every finite input, and NaN for NaN or an infinite
//! input, where the range cannot hold. [`Radians::wrapped_signed`] is one of
//! them, with `pi` the `f64` constant.
//!
//! # Operators are opt-in, and every omission is deliberate
//!
//! A unit gets exactly the algebra it has. `Db * 2.0` squares the amplitude
//! rather than doubling the gain; `Beat + Beat` adds two timeline positions and
//! has no origin to add them about; [`Azimuth`] has no ordering because a circle
//! has no ends. Each type's own docs name the omission and the method that
//! replaces it, and the ledger is enumerated in each family's tests.
//!
//! **An omission must ship with its replacement.** Naming a substitute method
//! and not writing it is worse than the operator: call sites escape to raw
//! floats, and the type stops being consulted at all.
//!
//! # Defining a unit
//!
//! Every unit is a struct with `#[derive(Unit)]`: the struct lists its own derives, and
//! the `#[unit(..)]` ability list decides the algebra, with one ability per name in the
//! derive's documentation.
//!
//! # Controls and readings are different types
//!
//! [`Bipolar`], [`Pan`], [`Balance`] and [`Mix`] are values a user *sets*. A value a meter
//! *measures* is a different quantity even when the ranges coincide, and swapping a reading
//! for a control is otherwise silent. [`Q`] and [`Resonance`] split on the same line.

mod amounts;
mod angles;
mod ballistics;
mod distance;
mod frames;
mod level;
mod measures;
mod modulation;
mod ratios;
mod time;
mod transport;

// The frame-count vocabulary is integer-backed and lives next door in
// `samples.rs`; the families name it through this import.
use crate::samples::Samples;

pub use amounts::{
    Balance, Bipolar, BitDepth, Drive, Feedback, Mix, Pan, Spread, StereoWidth,
    TryFromBalanceError, TryFromBipolarError, TryFromBitDepthError, TryFromFeedbackError,
    TryFromMixError, TryFromPanError, TryFromSpreadError, TryFromStereoWidthError,
};
pub use angles::{
    ArcDegrees, Azimuth, Direction, Elevation, Phase, PhaseIncrement, PhaseStep, Radians,
    RunningPhase, TryFromElevationError,
};
pub use ballistics::{Ballistics, TryFromBallisticsError};
pub use distance::{Metres, Speed, TryFromMetresError, TryFromSpeedError};
pub use frames::{ReadPosition, SampleSpan, TryFromSampleSpanError};
pub use level::{Amplitude, Db, Gain};
pub use measures::Velocity;
pub use modulation::{
    FrequencyRatio, ModulationIndex, TryFromFrequencyRatioError, TryFromModulationIndexError,
};
pub use ratios::{
    Cents, CentsSpan, CompressionRatio, HoldFactor, Q, Resonance, Semitones, TryFromCentsSpanError,
    TryFromHoldFactorError, TryFromResonanceError,
};
pub use time::{Hz, SampleRate, Seconds, TimecodeFrames, TryFromSampleRateError};
pub use transport::{
    Beat, BeatDuration, BeatsPerCycle, Bpm, FramesPerBeat, PlaybackRate, SamplePosition,
    TryFromBeatsPerCycleError, TryFromBpmError, TryFromFramesPerBeatError,
    TryFromPlaybackRateError,
};

/// Marker trait implemented by every unit newtype over an `f64`.
///
/// Counts and positions over an integer are not units; they are never a [`Quantity`].
pub trait Unit: Quantity + Clone + core::fmt::Debug + PartialEq {
    /// Wraps a raw number, asserting it is already in this unit's denomination.
    ///
    /// No conversion, and for a plain unit no validation either: a caller passing seconds
    /// to `Hz::from_raw` gets a wrong-but-well-typed value, and a NaN or an infinity is
    /// wrapped as it is. A range-checked unit with a declared neutral saturates instead, so
    /// every raw gives a value in its range: a raw outside the range reads the nearer end,
    /// an infinity the end on its side and a NaN the neutral (`Pan::from_raw(f64::NAN)` is
    /// centre, `Pan::from_raw(9.0)` is hard right). Use that type's `new` to refuse such a
    /// raw instead. Prefer a named converter where one exists.
    fn from_raw(v: f64) -> Self;
}

/// A value read as an `f64`: what crosses into data with
/// [`Real::from_unit`](crate::Real::from_unit). Every [`Unit`] is one, and so is a range-checked
/// type over `f64`. Counts and positions (integer raws) are not.
///
/// A concrete type's inherent `get` is the same function; this method is for generic code.
pub trait Quantity: Copy {
    /// The value as an `f64`.
    fn get(self) -> f64;
}

// One way per conversion. Between a unit and its own bare number there is no `From`: a bare
// float becomes a unit with `new` and leaves with `get` (`Unit::from_raw` and `Quantity::get`
// in generic code), so the quantity is named where the number is written. Between two units
// there is one named method, on the unit the value comes from (`Cents::to_semitones`,
// `Phase::to_radians`) or the one it lands on (`Db::from_amplitude`), and no `From` beside it.
// A conversion that needs a second input (`Seconds::to_samples` takes a `SampleRate`) or lands on
// a bare scalar (`to_pitch_ratio`) is a named method too. The omission ledgers in the family
// tests record each omitted conversion.

/// `Default` is listed only where zero is the type's obvious resting value (`Db` 0 dB,
/// `Seconds::ZERO`, the angles' and offsets' 0). A unit whose zero is outside its range or a
/// trap has none, and each omission is a `compile_fail` example.
///
/// - `Q`, `CompressionRatio`: zero is outside the documented range.
///
/// ```compile_fail,E0277
/// use tutti_units::Q;
/// let _ = Q::default();
/// ```
///
/// ```compile_fail,E0277
/// use tutti_units::CompressionRatio;
/// let _ = CompressionRatio::default();
/// ```
///
/// - `Amplitude`, `Gain`: zero is silence, where the identity is `UNITY`.
///
/// ```compile_fail,E0277
/// use tutti_units::Amplitude;
/// let _ = Amplitude::default();
/// ```
///
/// ```compile_fail,E0277
/// use tutti_units::Gain;
/// let _ = Gain::default();
/// ```
///
/// - `Hz`, `Velocity`, `Drive`: no frequency, velocity or drive is the one to rest at.
///
/// ```compile_fail,E0277
/// use tutti_units::Hz;
/// let _ = Hz::default();
/// ```
#[cfg(doctest)]
struct OmittedDefaults;

#[cfg(test)]
mod tests;
