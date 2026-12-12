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
//! ([`Blocks`], [`Calls`], [`Losses`], ...), and [`ParamId`], the id a plugin format gives a
//! parameter.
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
//! [`SampleRate`], [`Bpm`], [`Bipolar`], [`Pan`], [`Balance`], [`Spread`], [`Feedback`],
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

mod units;

// The derive writes `::tutti_units::Quantity`; this crate's own types derive it too.
extern crate self as tutti_units;

mod line_range;
mod maths;
mod normalized;
mod real;

mod counts;
mod frame;
mod latency;
mod losses;
mod param_id;
mod samples;
mod tail;

pub use counts::{Blocks, Calls, Chunks, Messages, Recoveries, Resyncs};
pub use frame::{At, Frame, Moment};
pub use latency::Latency;
pub use line_range::LineRange;
pub use losses::Losses;
pub use normalized::{Normalized, TryFromNormalizedError};
pub use param_id::ParamId;
pub use real::Real;
pub use samples::Samples;
pub use tail::Tail;
/// Writes a unit's impls from its `#[unit(..)]` list: a quantity's `new`, `get`, [`Quantity`],
/// [`Unit`] and `Display` and the algebra it names, a count's `ZERO` and saturating sum, or, with
/// `range(..)`, a range-checked type's constructor and refused-raw error. Every type of this
/// crate is written with it.
///
/// It is written on a tuple struct `Name(Raw)` with one private field and no generics. The
/// struct lists the derives it has beside `Unit`: `Clone`, `Copy`, `Debug` and `PartialEq` (a
/// derive cannot add derives to the struct it is written on, and the list keeps the struct honest
/// about what it is), and for an integer raw also `Default`, `Eq`, `PartialOrd`, `Ord` and `Hash`
/// and, under a `serde` feature, `serde(transparent)`. A struct, a union, an enum with named
/// fields, a generic type, a public field, a repeated or unknown attribute item and an ability
/// that does not fit the raw are compile errors that name the type and the reason.
///
/// # The attribute
///
/// One attribute, `#[unit(item, ..)]`, written once. Its items are abilities and `range(..)`.
///
/// ```text
/// #[unit(Ordered, Bounded, Affine(Dur), Serde, Atomic)]          // a quantity over f64
/// #[unit(Counted, Saturating, Atomic)]                           // a count over an integer
/// #[unit(range(error = Err, what = "..", valid = |raw| expr))]   // a checked raw
/// #[unit(range(error = Err, min = a, max = b, neutral = n))]     // a checked f64 interval
/// #[unit(range(error = Err, bits = W))]                          // a checked unsigned integer
/// ```
///
/// ## A quantity over `f64`
///
/// The raw is `f64` and there is no `range(..)`. The derive writes `new`, `get`, [`Quantity`],
/// [`Unit`], `Display` and `finite_or`; there is no `From<f64>` and no `From<Self> for f64`, so a
/// bare number becomes a unit by `new` and leaves by `get`. The unit has exactly the operators
/// the abilities name:
///
/// | Ability | Writes |
/// | --- | --- |
/// | `Default` | `Default`, zero: listed only where zero is the type's obvious resting value |
/// | `Ordered` | `PartialOrd` by magnitude |
/// | `Bounded` | `min`, `max` and `clamp` in the unit's own type |
/// | `Additive` | `Add`, `Sub`, `AddAssign`, `SubAssign` and `Sum` from zero |
/// | `Signed` | `Neg` |
/// | `Scalable` | `Mul<f64>`, `Div<f64>` and their assigns; never for a logarithmic unit |
/// | `Ratio` | `Div<Self> -> f64` |
/// | `Modular` | `Rem` |
/// | `Affine(Dur)` | `pos - pos -> Dur`, `pos ± Dur` and the assigns, no `pos + pos`; `Dur`'s field must be visible where the type is written |
/// | `Serde` | `Serialize` and `Deserialize` as the raw float, refusing NaN both ways and keeping an infinity, behind the deriving crate's `serde` feature (a range-checked type's is described below) |
/// | `Atomic` | `tutti_rt_atomic_cell::AtomicWord`: the raw's bits, so a value round-trips bit for bit |
///
/// `Serde` and `Atomic` name `serde` and `tutti-rt-atomic-cell`, so only a crate that depends on
/// them lists them.
///
/// ## A count over an integer
///
/// The raw is a primitive integer and there is no `range(..)`. The derive writes `Display`, and
/// `Counted` writes `ZERO`, `new` and `get`; `Saturating` (which needs `Counted`) writes `+`,
/// `+=` and `Sum`, clamped at the raw's maximum; a count has no `-` or `*`. `Atomic` writes
/// `tutti_rt_atomic_cell::Count` for a `u64` or `usize` raw: one tally, which a `usize` reads as
/// `usize::MAX` past its width.
///
/// ```
/// use tutti_units::Unit;
///
/// /// A count of frames dropped.
/// #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Unit)]
/// #[unit(Counted, Saturating)]
/// pub struct Dropped(u32);
///
/// assert_eq!(Dropped::new(u32::MAX) + Dropped::new(1), Dropped::new(u32::MAX));
/// assert_eq!(Dropped::ZERO.to_string(), "0");
/// ```
///
/// ## A range-checked type
///
/// `range(error = Err, ..)` writes `new`, `get`, `TryFrom<Raw>`, `From<Self> for Raw` and the
/// refused-raw error (`Err(pub Raw)`, with its `Display` and `Error` impls, so the calling crate
/// needs only `tutti-units`), and [`Quantity`] over an `f64` raw. No other ability is written
/// beside it but `Atomic`, which decodes a word through `new`, so a word outside the range reads
/// `None`, and `Serde`, which writes the raw and reads it back through `TryFrom<Raw>`, behind
/// the deriving crate's `serde` feature: a document cannot hold a refused raw, and loading one
/// fails with the error's text. Test every type at its edges: a raw inside the range
/// builds, and one outside it, NaN and the infinities included, is refused.
///
/// The type derives `Clone`, `Copy`, `Debug` and `PartialEq` beside `Unit`, as the examples show:
/// `get` takes `self` by value, which needs `Copy`.
///
/// `range(error = Err, what = "..", valid = |raw| expr)` names the error struct, the
/// range's words and the predicate, a `const` expression over the raw that a NaN or an
/// infinity must fail. The error derives `Eq` exactly when the raw is a primitive integer,
/// so a float raw, or a unit raw such as `Db`, can use the derive. The raw is one name:
/// import a type before naming it here.
///
/// ```
/// use tutti_units::Unit;
///
/// /// How many voices, `1..=8`.
/// #[derive(Clone, Copy, Debug, PartialEq, Unit)]
/// #[unit(range(error = VoicesOutOfRange, what = "within 1..=8", valid = |raw| raw >= 1 && raw <= 8))]
/// pub struct Voices(u8);
///
/// fn eq<T: Eq>() {}
/// eq::<VoicesOutOfRange>();
/// assert_eq!(Voices::new(3).map(Voices::get), Some(3));
/// assert_eq!(Voices::new(0), None);
/// assert_eq!(Voices::try_from(9), Err(VoicesOutOfRange(9)));
/// ```
///
/// A unit raw keeps its own algebra, so its error is not `Eq`:
///
/// ```compile_fail
/// use tutti_units::{Db, Unit};
///
/// /// A floor of at least -60 dB.
/// #[derive(Clone, Copy, Debug, PartialEq, Unit)]
/// #[unit(range(error = NotAFloor, what = "a floor of at least -60 dB", valid = |raw| raw.get() >= -60.0))]
/// pub struct Floor(Db);
///
/// fn eq<T: Eq>() {}
/// eq::<NotAFloor>();
/// ```
///
/// `range(error = Err, bits = W)` in place of `what` and `valid` is the range `0..=(1 << W) - 1`
/// of an unsigned integer raw. It adds `pub const MAX` and `pub const fn masked(raw)`, which
/// keeps the low `W` bits of a raw the wire has just framed, and its error derives `Eq`.
///
/// ```
/// use tutti_units::Unit;
///
/// /// A 5-bit field.
/// #[derive(Clone, Copy, Debug, PartialEq, Unit)]
/// #[unit(range(error = FiveOutOfRange, bits = 5))]
/// pub struct Five(u8);
///
/// assert_eq!(Five::MAX.get(), 31);
/// assert_eq!(Five::new(32), None);
/// assert_eq!(Five::masked(33).get(), 1);
/// assert_eq!(Five::try_from(32), Err(FiveOutOfRange(32)));
/// ```
///
/// The raw is unsigned and a width as wide as the integer does not compile:
///
/// ```compile_fail
/// use tutti_units::Unit;
///
/// /// A field as wide as its integer.
/// #[derive(Clone, Copy, Debug, PartialEq, Unit)]
/// #[unit(range(error = FooOutOfRange, bits = 8))]
/// pub struct Foo(u8);
/// ```
///
/// A signed raw has no low-bits range and does not compile:
///
/// ```compile_fail
/// use tutti_units::Unit;
///
/// /// A signed field.
/// #[derive(Clone, Copy, Debug, PartialEq, Unit)]
/// #[unit(range(error = SignedOutOfRange, bits = 5))]
/// pub struct Signed(i8);
/// ```
///
/// `range(error = Err, min = -1.0, max = 1.0, neutral = 0.0)` (float literals or `f64::MAX`, an
/// `f64` raw) in place of `what` and `valid` states a closed interval once: `new` refuses outside
/// it, and the derive writes `pub const MIN` and `MAX`, a const `clamped` (a NaN is the neutral,
/// an infinity its nearer end), the [`Unit`] impl (`from_raw` is `clamped`), the const `min`, `max`
/// and `clamp`, `PartialOrd`, `Display`, `Default` at the neutral and, when `min` is `-max`, `Neg`.
/// Every `f64` raw gets its [`Quantity`]. The type derives neither `Default` nor `PartialOrd`. An
/// `f64` raw never holds negative zero: `new`, `from_raw` and `clamped` store `raw + 0.0`, so a
/// -0.0 reads as +0.0.
///
/// ```
/// use tutti_units::Unit;
///
/// /// A tilt, `-1..=1`.
/// #[derive(Clone, Copy, Debug, PartialEq, Unit)]
/// #[unit(range(error = TiltOutOfRange, min = -1.0, max = 1.0, neutral = 0.0))]
/// pub struct Tilt(f64);
///
/// assert_eq!(Tilt::new(2.0), None);
/// assert_eq!(Tilt::from_raw(f64::NAN), Tilt::default());
/// assert_eq!(Tilt::from_raw(f64::INFINITY), Tilt::MAX);
/// assert_eq!(-Tilt::MAX, Tilt::MIN);
/// assert_eq!(Tilt::new(0.5).unwrap().max(Tilt::MIN), Tilt::new(0.5).unwrap());
/// ```
pub use tutti_units_derive::Unit;
pub use units::Quantity;
pub use units::{
    Amplitude, ArcDegrees, Azimuth, Balance, Ballistics, Beat, BeatDuration, BeatsPerCycle,
    Bipolar, BitDepth, Bpm, Cents, CentsSpan, CompressionRatio, Db, Direction, Drive, Elevation,
    Feedback, FramesPerBeat, FrequencyRatio, Gain, HoldFactor, Hz, Metres, Mix, ModulationIndex,
    Pan, Phase, PhaseIncrement, PhaseStep, PlaybackRate, Q, Radians, ReadPosition, Resonance,
    RunningPhase, SamplePosition, SampleRate, SampleSpan, Seconds, Semitones, Speed, Spread,
    StereoWidth, TimecodeFrames, TryFromBalanceError, TryFromBallisticsError,
    TryFromBeatsPerCycleError, TryFromBipolarError, TryFromBitDepthError, TryFromBpmError,
    TryFromCentsSpanError, TryFromElevationError, TryFromFeedbackError, TryFromFramesPerBeatError,
    TryFromFrequencyRatioError, TryFromHoldFactorError, TryFromMetresError, TryFromMixError,
    TryFromModulationIndexError, TryFromPanError, TryFromPlaybackRateError, TryFromResonanceError,
    TryFromSampleRateError, TryFromSampleSpanError, TryFromSpeedError, TryFromSpreadError,
    TryFromStereoWidthError, Unit, Velocity,
};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
