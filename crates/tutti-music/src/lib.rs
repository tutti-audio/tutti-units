//! Notes, chords, scales, time signatures, bar numbers and SMPTE timecode, each as its own Rust
//! type.
//!
//! This crate holds music-theory value types and the conversions between them, and nothing
//! else: no DSP or playback logic.
//!
//! Positions are measured in quarter-note beats ([`tutti_units::Beat`]). To turn beats into
//! seconds or frames, use `tutti-tempo`.
//!
//! ```
//! use tutti_music::{BarNumber, BeatsPerBar, MeterChange, MeterMap, Note, PitchClass, TimeSignature};
//! use tutti_units::Beat;
//!
//! // A note is a pitch class in an octave, and knows its frequency.
//! let a4 = Note::new(PitchClass::A, 4);
//! assert!((a4.frequency().get() - 440.0).abs() < 1e-9);
//!
//! // 4/4 for two bars, then 7/8: beat 9.0 is the third beat of eighths in bar 3.
//! let four_four = TimeSignature::from_numbers(4, 4).unwrap();
//! let seven_eight = TimeSignature::from_numbers(7, 8).unwrap();
//! let meter = MeterMap::new([
//!     MeterChange::new(Beat::ZERO, four_four),
//!     MeterChange::new(Beat::new(8.0), seven_eight),
//! ])
//! .unwrap();
//! let position = meter.bar_at(Beat::new(9.0));
//! assert_eq!(position.bar, BarNumber::new(3));
//! assert_eq!(position.beat_in_bar, BeatsPerBar::new(3).unwrap());
//! ```
//!
//! A chord is a root and the pitch classes above it:
//!
//! ```
//! use tutti_music::{Chord, PitchClass};
//!
//! let d_minor = Chord::minor(PitchClass::D);
//! assert_eq!(d_minor.intervals.get(), 0x89);
//! assert!(d_minor.tones().contains(PitchClass::F));
//! ```
//!
//! A timecode counts frames at a rate, drop-frame labels included:
//!
//! ```
//! use tutti_music::{SmpteFrameRate, SmpteTimecode};
//! use tutti_units::Seconds;
//!
//! let at = SmpteTimecode::from_seconds(Seconds::new(3661.5), SmpteFrameRate::Fps30).unwrap();
//! assert_eq!(at.to_string(), "01:01:01:15");
//! ```
//!
//! To place those bars in time, build a tempo map with `tutti-tempo`: its crate docs show a
//! beat of this crate's meter at a frame of a tempo map.
//!
//! # What is in it
//!
//! - **Notes**: [`Note`] and [`PitchClass`], twelve-tone equal temperament in scientific pitch
//!   notation (middle C is C4), ordered by pitch. A MIDI note number is not part of them
//!   ([`KeyMapping`] takes one).
//! - **Harmony**: [`PitchClassSet`], a set of the twelve pitch classes, and the [`Chord`],
//!   [`Scale`] and [`Key`] (with its [`Mode`]) built on it. A root is a [`PitchClass`], not a
//!   [`Note`]: no octave is stored.
//! - **Tuning**: [`Temperament`], the degrees of a scale in cents up to its period: equal steps,
//!   5-limit just intonation, Pythagorean, or any list of cents or ratios; and [`KeyMapping`],
//!   which MIDI key plays which degree and at what reference frequency.
//! - **Durations**: [`NoteDuration`], a note value with a plain, dotted or triplet
//!   [`NoteModifier`], converted to beats.
//! - **Meter**: [`TimeSignature`] and the [`MeterMap`] of changes of signature, each turning a
//!   position in beats into a bar and a beat within it, with [`BarNumber`] and [`BarCount`] for
//!   the bars. A beat is always a quarter note: in 7/8 a bar is 3.5 beats long and the notated
//!   beat is an eighth, 0.5 beats.
//! - **Timecode**: [`SmpteFrameRate`], the eleven common video and audio rates, and the
//!   [`SmpteTimecode`] position it counts, drop-frame labels included.
//!
//! Everything is re-exported at the crate root. The crate holds no audio and no clock, so a
//! score editor or a sequencer that never renders can use it alone. It is `no_std` with `alloc`
//! and has no `unsafe` code.
//!
//! The unit types in this crate's signatures come from `tutti-units`, which this crate
//! re-exports as [`tutti_units`], so you can name them without adding it to your own
//! `Cargo.toml`. Use the same version if you do add it.
//!
//! ## Features
//!
//! Off by default (`default = []`).
//!
//! - `serde`: `Serialize`/`Deserialize` on the document- and wire-carried types:
//!   `Note`, `NoteDuration`, the meter vocabulary, the timecode types and the harmony
//!   types (`PitchClassSet`, `Chord`, `Scale`, `Key`, `Mode`), `Temperament`, `KeyMapping`, and
//!   `tutti-units`' `serde` with them.
#![forbid(unsafe_code)]
#![cfg_attr(not(test), no_std)]
#![deny(missing_docs)]
#![cfg_attr(docsrs, feature(doc_cfg))]

extern crate alloc;

mod bars;
mod harmony;
mod key_mapping;
mod meter;
mod pitch;
mod pitch_set;
mod rhythm;
mod temperament;
mod timecode;

pub use tutti_units;

pub use bars::{BarCount, BarNumber};
pub use harmony::{Chord, Key, Mode, Scale};
pub use key_mapping::{KeyMapping, KeyMappingError};
pub use meter::{BarPosition, MeterChange, MeterMap, MeterMapError, TimeSignature};
pub use pitch::{Note, PitchClass};
pub use pitch_set::{PitchClassSet, PitchClassSetIter};
pub use rhythm::{BeatsPerBar, NoteDuration, NoteModifier, NoteValue};
pub use temperament::{Temperament, TemperamentError};
pub use timecode::{SmpteFrameRate, SmpteTimecode, TryFromSmpteTimecodeError};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
