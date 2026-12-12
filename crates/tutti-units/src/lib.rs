//! Numbers with units for audio code: hertz, decibels, seconds, beats, tempo and sample
//! counts, each its own type.
//!
//! ```rust
//! use tutti_units::{Db, Hz, SampleRate, Samples, Seconds};
//!
//! // A decibel gain converts to a linear amplitude by a named method, and stages add in dB.
//! let trim = Db::new(-6.0);
//! assert!((trim.to_amplitude().get() - 0.501_187).abs() < 1e-5);
//! assert_eq!(trim + trim, Db::new(-12.0));
//!
//! // Seconds convert to frames with the rounding in the name.
//! let block = Seconds::new(0.010_51); // 504.48 frames at 48 kHz
//! assert_eq!(block.to_samples_ceil(SampleRate::HZ_48000), Samples::new(505));
//!
//! // A checked quantity refuses what it cannot hold instead of clamping.
//! assert_eq!(SampleRate::new(0.0), None);
//! // A frequency is not a duration: `Hz::new(440.0) + Seconds::new(1.0)` does not compile.
//! assert_eq!(Hz::new(440.0).period().map(Seconds::get), Some(1.0 / 440.0));
//! ```
//!
//! ## What this is
//!
//! The measurement vocabulary an audio program shares rather than duplicating: the [`Unit`]
//! trait, the quantities themselves ([`Hz`], [`Seconds`], [`Db`], [`Beat`], [`Bpm`],
//! [`SampleRate`], ...), the integer frame count [`Samples`] and its partners [`Frame`] and
//! [`At`], the [`Latency`] and [`Tail`] a processor reports, the counts of things
//! ([`Blocks`], [`Calls`], [`Losses`], ...), and [`ParamId`], an opaque parameter id.
//!
//! **The root is the API.** Every name is exported there, so `tutti_units::Bpm` and
//! `tutti_units::Samples` resolve directly; the modules are private.
//! [`Unit`] is also the derive any crate writes a unit or a range-checked type of its own with;
//! the deriving crate needs only `tutti-units`.
//!
//! ## Which trait do I use
//!
//! | Trait | What it is for | What you call |
//! | --- | --- | --- |
//! | [`Unit`] | Marks a unit newtype over an `f64`, so a cell or a table can be generic over units. | `from_raw` in generic code; `new` and `get` on a concrete type. |
//! | [`Quantity`] | A value readable as an `f64`: every [`Unit`] and every range-checked `f64` type. Counts and positions are not. | `get` in generic code; it is the bound of [`Real::from_unit`]. |
//! | [`Real`] | `f32` and `f64` as one generic type, with `libm` math, for DSP written over either width. | `R::from_unit(hz)`, `R::lit(0.5)`, `R::from_design(g)`, `R::from_count(n)`, and its math methods. |
//!
//! ## What this crate does not own
//!
//! Anything that allocates, shares state between threads, renders, decodes or opens a
//! device. It is `no_std` with no `alloc`, and `#![forbid(unsafe_code)]`. Its dependencies
//! are `libm` (plus `serde` behind its feature), the derive crate
//! `tutti-units-derive` and `tutti-rt-atomic-cell`, whose encoding traits `Count` and
//! `AtomicWord` the counts and the float quantities implement; it holds no atomics itself.
//! A crate that only needs [`Beat`] gets [`Beat`] and nothing else.
//!
//! ## Some units are labels, some are checked
//!
//! A label unit is a name on a float, not a validated value: `Velocity::new(-3.0)` builds,
//! and the range such a type documents is only what its other constructors produce.
//! Its `clamped` holds the documented range, saturating an infinity at the bound on its
//! side, but passes a NaN through as NaN, so a caller that guards non-finite values
//! downstream still sees one. The checked types refuse a raw they cannot hold:
//! [`SampleRate`], [`Bpm`], [`Bipolar`], [`Pan`], [`Balance`], [`Spread`], [`Feedback`], [`AllPassCoefficient`], [`PerTripDecay`],
//! [`Mix`], [`BitDepth`], [`HoldFactor`], [`Metres`], [`Speed`], [`FrequencyRatio`] and
//! [`ModulationIndex`]. [`SampleRate::new`] (finite and above zero) and [`Pan::new`] (finite,
//! `-1..=1`) return `None` for one, and never clamp. A checked unit with a declared neutral
//! also saturates through [`Unit::from_raw`], a NaN reading the neutral.
//!
//! ## Operators are opt-in, and every omission is deliberate
//!
//! A unit gets exactly the algebra it has. `Db * 2.0`, `Beat + Beat` and
//! `Azimuth: Ord` do not exist, because each would compile and mean the wrong
//! thing (a squared amplitude, two positions added with no origin, an ordering
//! on a circle). Each type's docs name what it omits and the named method that
//! replaces it, so the answer to a missing operator is always a method, never an
//! escape to raw `f64`.
//!
//! ## Features
//!
//! Off by default (`default = []`).
//!
//! - `serde`: `Serialize`/`Deserialize` on the unit newtypes (the range-checked ones read
//!   back through their own check), [`Samples`], [`Resyncs`] and the other counts, [`Frame`],
//!   [`Latency`], [`Tail`], [`Ballistics`], [`Normalized`], [`ParamId`], [`Moment`], [`Direction`],
//!   [`ReadPosition`] and [`LineRange`] (which reads back through [`LineRange::new`]). [`At`],
//!   [`Losses`], [`RunningPhase`] and [`PhaseStep`] are not serialized: their docs say why.
//!   A float unit serializes and deserializes refusing NaN and keeping an infinity.
#![forbid(unsafe_code)]
#![cfg_attr(not(test), no_std)]
#![deny(missing_docs)]
#![cfg_attr(docsrs, feature(doc_cfg))]

// The derive writes `::tutti_units::Quantity`; this crate's own types derive it too.
extern crate self as tutti_units;

mod clock;
mod control;
mod counts;
mod effects;
mod frequency;
mod latency;
mod level;
mod maths;
mod phase;
mod pitch;
mod position;
mod real;
mod space;
mod stereo;
mod tempo;
mod time;
mod units;

pub use clock::{At, Frame, Moment, Samples};
pub use control::{
    Bipolar, LineRange, Normalized, ParamId, TryFromBipolarError, TryFromNormalizedError, Velocity,
};
pub use counts::{Blocks, Calls, Chunks, ClippedSamples, Losses, Messages, Recoveries, Resyncs};
pub use effects::{
    AllPassCoefficient, BitDepth, CompressionRatio, Drive, Feedback, HoldFactor, ModulationIndex,
    PerTripDecay, Q, Resonance, TryFromAllPassCoefficientError, TryFromBitDepthError,
    TryFromFeedbackError, TryFromHoldFactorError, TryFromModulationIndexError,
    TryFromPerTripDecayError, TryFromResonanceError,
};
pub use frequency::{Hz, SampleRate, TryFromSampleRateError};
pub use latency::{Latency, Tail};
pub use level::{Amplitude, Ballistics, Db, Gain, TryFromBallisticsError};
pub use phase::{Phase, PhaseIncrement, PhaseStep, Radians, RunningPhase};
pub use pitch::{
    Cents, CentsSpan, FrequencyRatio, Semitones, TryFromCentsSpanError, TryFromFrequencyRatioError,
};
pub use position::{ReadPosition, SamplePosition, SampleSpan, TryFromSampleSpanError};
pub use real::Real;
pub use space::{
    ArcDegrees, Azimuth, Direction, Elevation, Metres, Speed, TryFromElevationError,
    TryFromMetresError, TryFromSpeedError,
};
pub use stereo::{
    Balance, Mix, Pan, Spread, StereoWidth, TryFromBalanceError, TryFromMixError, TryFromPanError,
    TryFromSpreadError, TryFromStereoWidthError,
};
pub use tempo::{
    Beat, BeatDuration, BeatsPerCycle, Bpm, FramesPerBeat, LoopRange, PlaybackRate,
    TryFromBeatsPerCycleError, TryFromBpmError, TryFromFramesPerBeatError, TryFromLoopRangeError,
    TryFromPlaybackRateError,
};
pub use time::{Seconds, TimecodeFrames};
pub use tutti_units_derive::Unit;
pub use units::{Quantity, Unit};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
