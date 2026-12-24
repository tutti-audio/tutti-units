//! Types for audio quantities such as hertz, decibels, seconds, beats and numbers of frames, so
//! that a frequency cannot be passed where a duration is expected, and decibels cannot be
//! multiplied as if they were a linear amplitude.
//!
//! # Examples
//!
//! A level in decibels converts to a linear amplitude with a named method, and gain stages in
//! series add in decibels:
//!
//! ```rust
//! use tutti_units::Db;
//!
//! let trim = Db::new(-6.0);
//! assert!((trim.to_amplitude().get() - 0.501_187).abs() < 1e-5);
//! assert_eq!(trim + trim, Db::new(-12.0));
//! ```
//!
//! A time in seconds converts to a number of frames with the rounding in the name:
//!
//! ```rust
//! use tutti_units::{SampleRate, Samples, Seconds};
//!
//! let block = Seconds::new(0.010_51); // 504.48 frames at 48 kHz
//! assert_eq!(block.to_samples_ceil(SampleRate::HZ_48000), Samples::new(505));
//! ```
//!
//! A [`SampleRate`] cannot be zero or negative: `new` returns `None`. A frequency is not a
//! duration, so `Hz::new(440.0) + Seconds::new(1.0)` does not compile; [`Hz::period`] converts
//! one to the other.
//!
//! ```rust
//! use tutti_units::{Hz, SampleRate, Seconds};
//!
//! assert_eq!(SampleRate::new(0.0), None);
//! assert_eq!(Hz::new(440.0).period().map(Seconds::get), Some(1.0 / 440.0));
//! ```
//!
//! # What is in the crate
//!
//! The types that audio code uses for measurements: frequencies ([`Hz`], [`SampleRate`]),
//! levels ([`Db`], [`Amplitude`]), time ([`Seconds`], [`Beat`], [`Bpm`]), counts of frames
//! ([`Samples`], [`Frame`], [`FrameOffset`]), the delay ([`Latency`]) and
//! decay ([`Tail`]) of an audio effect, and counts of lost events ([`Losses`]).
//!
//! This crate holds value types: quantities, their ranges and checks, the conversions between
//! them, the plain maths of a quantity ([`Phase::sin`], [`Azimuth::shortest_arc_to`]) and
//! constants named with DSP terms ([`PhaseIncrement::NYQUIST`]). It holds no DSP or playback
//! logic: applying a value to a signal, interpolation and stepping policies, loop playback and
//! design margins belong in the crate that runs them.
//!
//! Every item is at the crate root, so `tutti_units::Bpm` and `tutti_units::Samples` resolve
//! directly; the modules are private. To define a unit of your own, use `#[derive(Unit)]`: see
//! [`Unit`](derive@Unit). The crate that uses the derive needs only `tutti-units`.
//!
//! # Which trait to use
//!
//! - [`Unit`] is implemented by the types that wrap an `f64` and can be created from one, such
//!   as [`Hz`] or [`Db`]. Use it to write code that is generic over them.
//! - [`Quantity`] is implemented by every type that can give its value as an `f64`. Use
//!   `Quantity::get` in generic code; it is the bound of [`Real::from_unit`].
//! - [`Real`] is implemented by `f32` and `f64`, so that DSP code can be generic over the float
//!   width: `R::from_unit(hz)`, `R::lit(0.5)`, `R::from_design(g)` and `R::from_count(n)`.
//! - [`RoundFrom`] and [`TryRoundFrom`] are the conversions between two representations of one
//!   quantity that may round, such as a pan on -1..=1 and the 0..=1 scale of a plugin format:
//!   std's `From` and `TryFrom` are for exact conversions. Use [`RoundInto`] and
//!   [`TryRoundInto`] as bounds, as with `Into`.
//!
//! # What the crate needs
//!
//! The crate has no unsafe code, needs no allocator and works with `no_std`. It depends on
//! `libm` for maths (and on `serde` behind its feature), on `thiserror` for the error types,
//! on `tutti-units-derive` for `#[derive(Unit)]`, on `bytemuck` for `#[derive(NoUninit)]` on
//! the float types and `#[derive(Zeroable)]` on [`Samples`] and [`Frame`], and, behind the
//! `metrics` feature, on `tutti-rt-metrics`, whose trait `Count` the counts implement, so that
//! a count can be kept in that crate's counter. That crate is re-exported as
//! `tutti_rt_metrics`, so a user of the counter or gauge needs only `tutti-units`. The float
//! types meet the gauge's bound, `NoUninit`, with the feature on or off. A crate that only
//! needs [`Beat`] gets [`Beat`] and nothing else.
//!
//! # Checked types
//!
//! A type whose documentation states a domain holds only values in it, in every constructor and
//! every operator. A plain quantity with an open algebra, such as [`Hz`] or [`Db`], has a total
//! `new` that accepts any `f64`, since its arithmetic can make a NaN anyway, and states no
//! domain. NaN and infinity are refused where a value enters from outside (serde, parsing, a
//! foreign or app-supplied value) through its `finite` constructor, which returns `None` for
//! them, and the serde form reads back through it. Types such as [`SampleRate`], [`Pan`] and [`Velocity`] only hold
//! values in a range: their `new` returns `None` for a
//! value outside it (and for NaN), and never changes the value. These types are the ones whose
//! docs say that `new` returns `None`. Many of them also have a `clamped` function that limits
//! the value to the range instead, and [`Unit::from_raw`] does the same for them, with NaN
//! becoming the type's neutral value. `clamped` is the escape for a hot path: a value the code
//! computes itself and cannot refuse (a sample rate on the audio thread) where a wrong value is
//! better than none. A value that crosses an API goes through `new`, which never hides a bad one.
//!
//! # Missing operators
//!
//! A type implements only the arithmetic that has a meaning for it. Multiplying decibels by a
//! number would square the amplitude, adding two beat positions has no meaning, and a bearing
//! on a circle has no order, so `Db * 2.0`, `Beat + Beat` and `Azimuth < Azimuth` do not
//! compile. Where a type leaves out an operator and offers a method for the operation that is
//! meant, its docs say so in an `# Arithmetic` section, for example [`Db::from_amplitude`] or
//! [`Azimuth::shortest_arc_to`].
//!
//! # Features
//!
//! `metrics` is on by default; `serde` is not.
//!
//! - `metrics`: implements `tutti-rt-metrics`' `Count` for [`Losses`] and the count types, and
//!   re-exports that crate. Without it the crate depends on nothing that uses atomics. Deriving
//!   [`Unit`](derive@Unit) with `Atomic` on a count type needs it.
//! - `serde`: implements `Serialize` and `Deserialize` for the types in this crate, except
//!   [`RunningPhase`] and [`PhaseStep`], whose docs say why. A type that
//!   holds a range refuses a value outside it when deserializing; a float type refuses NaN and
//!   infinity.
#![forbid(unsafe_code)]
#![cfg_attr(not(test), no_std)]
#![deny(missing_docs)]
#![cfg_attr(docsrs, feature(doc_cfg))]

// The derive writes `::tutti_units::Quantity`; this crate's own types derive it too.
extern crate self as tutti_units;

mod clock;
mod control;
mod convert;
mod counts;
mod effects;
mod frequency;
mod latency;
mod level;
mod maths;
mod phase;
mod pitch;
mod position;
mod range;
mod real;
mod space;
mod stereo;
mod tempo;
mod time;
mod units;

/// The bound of a gauge's value, for the check `#[derive(Unit)]` with `Atomic` writes on a
/// float unit, with or without the `metrics` feature.
#[doc(hidden)]
pub use bytemuck::NoUninit as __NoUninit;
pub use clock::{Frame, FrameOffset, FrameTooLate, NegativeOffset, Samples};
pub use control::{Bipolar, Normalized, Velocity};
pub use convert::{RoundFrom, RoundInto, TryRoundFrom, TryRoundInto};
pub use counts::Losses;
pub use effects::{
    AllPassCoefficient, BitDepth, CompressionRatio, Drive, Feedback, HoldFactor, ModulationIndex,
    PerTripDecay, Q, Resonance,
};
pub use frequency::{Hz, NonNegativeHz, PositiveHz, SampleRate};
pub use latency::{Latency, Tail};
pub use level::{Amplitude, Ballistics, Db, FiniteDb, Gain, TryFromBallisticsError};
pub use phase::{Phase, PhaseIncrement, PhaseStep, Radians, RunningPhase};
pub use pitch::{Cents, FrequencyRatio, Octaves, Semitones};
pub use position::{ReadPosition, SampleSpan};
pub use range::{OutOfRange, RangeChecked};
pub use real::Real;
pub use space::{ArcDegrees, Azimuth, Direction, Elevation, Metres, Speed};
pub use stereo::{Mix, Pan, StereoWidth};
pub use tempo::{
    Beat, BeatDuration, Bpm, FramesPerBeat, LoopRange, PlaybackRate, StretchFactor,
    TryFromLoopRangeError,
};
pub use time::{Seconds, TimecodeFrames};
/// The crate that defines `Count`, which the counts of this crate implement, and re-exports
/// `NoUninit`. `#[derive(Unit)]` with `Atomic` on a count names it through this path.
#[cfg(feature = "metrics")]
#[cfg_attr(docsrs, doc(cfg(feature = "metrics")))]
pub use tutti_rt_metrics;
pub use tutti_units_derive::Unit;
pub use units::{Quantity, Unit};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
