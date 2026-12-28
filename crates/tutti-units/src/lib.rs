//! Types for audio quantities: hertz, decibels, seconds, beats, frames and sample rates.
//!
//! In plain Rust a cutoff frequency, a level and a delay time are all `f64`, and one can be
//! passed where another is meant. Here each is its own type, with only the arithmetic that
//! makes sense for it, so the compiler finds the mistake.
//!
//! # Examples
//!
//! Most types are made with `new` and read back with `get`:
//!
//! ```
//! use tutti_units::Hz;
//!
//! let cutoff = Hz::new(1_000.0);
//! assert_eq!(cutoff.get(), 1_000.0);
//! assert_eq!(cutoff * 2.0, Hz::new(2_000.0));
//! ```
//!
//! *Decibels* are a logarithmic measure of level. Gain stages in series add, and a named method
//! gives the factor to multiply a signal by:
//!
//! ```
//! use tutti_units::Db;
//!
//! let trim = Db::new(-6.0);
//! assert_eq!(trim + trim, Db::new(-12.0));
//! assert!((trim.to_amplitude().get() - 0.501_187).abs() < 1e-5);
//! ```
//!
//! A *frame* is one sample for each channel. A time becomes a number of frames at a sample rate,
//! and the method name says how it rounds:
//!
//! ```
//! use tutti_units::{SampleRate, Samples, Seconds};
//!
//! let block = Seconds::new(0.010_51); // 504.48 frames at 48 kHz
//! assert_eq!(block.to_samples_ceil(SampleRate::HZ_48000), Samples::new(505));
//! ```
//!
//! A type with a limited range refuses a value outside it:
//!
//! ```
//! use tutti_units::{Mix, SampleRate};
//!
//! assert_eq!(SampleRate::new(0.0), None);
//! assert_eq!(Mix::new(1.5), None);
//! ```
//!
//! Mixing up two quantities does not compile:
//!
//! ```compile_fail,E0308
//! use tutti_units::{Db, Hz};
//!
//! let _ = Hz::new(1_000.0) + Db::new(-6.0);
//! ```
//!
//! # Which type do you need?
//!
//! **Pitch and frequency.** [`Hz`] is a frequency and [`SampleRate`] is frames per second. An
//! interval is in [`Semitones`], [`Cents`] or [`Octaves`], or a [`FrequencyRatio`].
//!
//! **Level and gain.** [`Db`] is a level in decibels and [`Amplitude`] the same as a factor.
//! [`Gain`] is a factor that may be negative, which turns a signal upside down.
//!
//! **Time and counting.** [`Seconds`] is a time. [`Samples`] counts frames, [`Frame`] is a
//! position in a stream and [`FrameOffset`] a signed distance between positions.
//!
//! **Musical time.** [`Beat`] is a position, [`BeatDuration`] a length and [`Bpm`] a tempo.
//! [`LoopRange`] is a section that repeats.
//!
//! **Effect settings.** [`Mix`], [`Pan`] and [`StereoWidth`] place and blend signals. [`Q`],
//! [`Feedback`], [`CompressionRatio`] and [`Drive`] set filters, echoes and compressors.
//!
//! **What an effect costs.** [`Latency`] is the delay it adds and [`Tail`] is how long it keeps
//! sounding after its input stops. [`Losses`] counts events that did not arrive.
//!
//! **Positions in a buffer or a room.** [`ReadPosition`] and [`SampleSpan`] may fall between
//! two samples. [`Azimuth`], [`Elevation`], [`Metres`] and [`Speed`] describe space.
//!
//! **A unit of your own.** Use `#[derive(Unit)]`, described on [`Unit`](derive@Unit).
//!
//! Every item is at the root of the crate, as in `tutti_units::Bpm`.
//!
//! # Checked values
//!
//! Types with a range, such as [`SampleRate`] or [`Pan`], only ever hold values in it. Their
//! `new` returns `None` for a value outside the range or NaN, and never changes the value.
//!
//! Many also have `clamped`, which moves a value into the range, and [`Unit::from_raw`] does
//! the same. Use them where the code computes a value itself and cannot refuse it, for example
//! on the audio thread. A value from a user or a file goes through `new`.
//!
//! A plain quantity, such as [`Hz`] or [`Db`], has no range. Its `new` accepts any `f64`,
//! because arithmetic can produce NaN anyway. Its `finite` constructor returns `None` for NaN
//! and infinity, so use that where a number enters your program.
//!
//! # Missing operators
//!
//! A type has only the arithmetic that means something for it. `Db * 2.0` would square the
//! amplitude, so it does not compile, and neither does `Beat + Beat`.
//!
//! Where an operation needs a method instead, the type's `# Arithmetic` section names it, for
//! example [`Azimuth::shortest_arc_to`].
//!
//! # Writing generic code
//!
//! - [`Unit`]: the types that wrap an `f64` and can be made from one, such as [`Hz`].
//! - [`Quantity`]: every type that can give its value as an `f64`.
//! - [`Real`]: `f32` and `f64`, for signal processing at either width.
//! - [`RoundFrom`] and [`TryRoundFrom`]: conversions that may round, where std's `From` and
//!   `TryFrom` are for exact ones.
//!
//! # Crate features
//!
//! No feature is on by default.
//!
//! - `metrics`: implements `Count` from `tutti-rt-metrics` for [`Losses`] and [`Samples`], so
//!   they can be kept in that crate's atomic counter. The crate is re-exported as
//!   `tutti_rt_metrics`. Deriving [`Unit`](derive@Unit) with `Atomic` on a count needs it.
//!   Without the feature, this crate depends on nothing that uses atomics. The float types
//!   can be kept in a `tutti_rt_metrics::gauge` either way: they are `bytemuck::NoUninit`,
//!   and `bytemuck` is re-exported.
//! - `serde`: implements `Serialize` and `Deserialize` for the quantity types, except
//!   [`RunningPhase`] and [`PhaseStep`], whose pages say why. Reading refuses a value outside
//!   a type's range, and NaN or infinity for a float, except that a [`Db`] of negative
//!   infinity, which is silence, is saved.
//!
//! The crate is `no_std`, does not allocate and has no unsafe code.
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

/// Its `NoUninit` is what you derive for a float unit of your own that says `Atomic`. Without
/// `bytemuck` in your `Cargo.toml`, add `#[bytemuck(crate = "tutti_units::bytemuck")]` to the type.
pub use bytemuck;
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
