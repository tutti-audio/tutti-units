//! Musical vocabulary for audio code: notes, note values, time signatures and meter maps, bar
//! numbers, harmony and SMPTE timecode, so a note, a bar, a chord and a timecode are each their
//! own type.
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
//!     MeterChange::new(Beat::new(0.0), four_four),
//!     MeterChange::new(Beat::new(8.0), seven_eight),
//! ])
//! .unwrap();
//! let position = meter.bar_at(Beat::new(9.0));
//! assert_eq!(position.bar, BarNumber::new(3));
//! assert_eq!(position.beat_in_bar, BeatsPerBar::new(3).unwrap());
//! ```
//!
//! A chord is a root and a pitch-class set relative to it:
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
//! ## What this is
//!
//! The vocabulary of written music, over the unit newtypes of `tutti-units`: a
//! note, a duration, a time signature and the bar a beat falls in, a chord, a timecode.
//! It holds no audio and no clock, so a score editor or a sequencer that never
//! renders can use it alone. What is in it:
//!
//! - **Notes**: `Note` and `PitchClass`, twelve-tone equal temperament in
//!   scientific pitch notation, ordered by pitch. A MIDI note number is a
//!   conversion a MIDI crate writes, not this crate's.
//! - **Harmony**: `PitchClassSet`, twelve bits read from a root, and the `Chord`,
//!   `Scale` and `Key` (with its `Mode`) built on it. A root is a `PitchClass`, not a
//!   `Note`: no octave is stored.
//! - **Durations**: `NoteDuration`, a note value with a plain, dotted or triplet
//!   `NoteModifier`, converted to beats.
//! - **Meter**: `TimeSignature` and the `MeterMap` of changes keyed by beat, each
//!   turning a `Beat` into a bar and a beat within it, with `BarNumber` and
//!   `BarCount` for the bars. Pure musical math, so it layers *over* a playhead
//!   rather than living inside one.
//! - **Timecode**: `SmpteFrameRate`, every rate VST3 and VST2 name, and the
//!   `SmpteTimecode` position it counts, drop-frame labels included.
//!
//! **The root is the API.** Every name is re-exported there, so
//! `tutti_music::Note` resolves directly: import from the root, the modules are
//! private.
//!
//! ## What this crate does not own
//!
//! Where a beat falls in time. A tempo map, a frame clock and a loop range are
//! `tutti-tempo`'s, and the two crates do not name each other. Nor does it
//! render, decode, share state between threads or open a device. It names only
//! `tutti-units` among the workspace crates (its outside dependencies are `libm`
//! and `thiserror`, plus `serde` behind its feature), is `no_std` with `alloc`,
//! and is `#![forbid(unsafe_code)]`.
//!
//! ## Features
//!
//! Off by default (`default = []`).
//!
//! - `serde`: `Serialize`/`Deserialize` on the document- and wire-carried types:
//!   `Note`, `NoteDuration`, the meter vocabulary, the timecode types and the harmony
//!   types (`PitchClassSet`, `Chord`, `Scale`, `Key`, `Mode`), and
//!   `tutti-units`' `serde` with them.
#![forbid(unsafe_code)]
#![cfg_attr(not(test), no_std)]
#![deny(missing_docs)]
#![cfg_attr(docsrs, feature(doc_cfg))]

extern crate alloc;

// Private: everything public in these is re-exported at the root below, so the
// module path would be a second name for a type that already has one.
mod bars;
mod harmony;
mod meter;
mod pitch;
mod pitch_set;
mod rhythm;
mod timecode;

pub use bars::{BarCount, BarNumber};
pub use harmony::{Chord, Key, Mode, Scale};
pub use meter::{BarPosition, MeterChange, MeterMap, TimeSignature, TryFromMeterMapError};
pub use pitch::{Note, PitchClass};
pub use pitch_set::{PitchClassSet, PitchClassSetIter, TryFromPitchClassSetError};
pub use rhythm::{
    BeatsPerBar, NoteDuration, NoteModifier, NoteValue, TryFromBeatsPerBarError,
    TryFromNoteValueError,
};
#[cfg(feature = "serde")]
pub use timecode::TryFromSmpteTimecodeError;
pub use timecode::{
    SmpteFrameRate, SmpteTimecode, TimecodeHours, TimecodeMinutes, TimecodeSeconds,
    TryFromTimecodeHoursError, TryFromTimecodeMinutesError, TryFromTimecodeSecondsError,
};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
