#![doc = include_str!("../README.md")]
//! ## What this is
//!
//! The musical definitions every other tutti crate shares rather than
//! duplicating, over the unit newtypes of `tutti-units`. Use it directly when
//! you need only the vocabulary; otherwise reach it through the `tutti`
//! umbrella. What is in it:
//!
//! - **Notes**: `Note` and `PitchClass`, twelve-tone equal temperament in
//!   scientific pitch notation, and `Adsr`, the four stages of an envelope.
//!   The MIDI note number encoding of a `Note` is `tutti_ump::NoteNumber`'s
//!   conversions, not this crate's.
//! - **Durations**: `NoteDuration`, a note value with a plain, dotted or triplet
//!   `NoteModifier`, converted to beats.
//! - **Meter**: `TimeSignature` and the `MeterMap` timeline of changes, each
//!   turning a `Beat` into a bar and a beat within it. Pure musical math, so it
//!   layers *over* a transport rather than living inside one.
//! - **Timecode**: `SmpteFrameRate`, every rate VST3 and VST2 name, and the
//!   `SmpteTimecode` position it counts, drop-frame labels included.
//!
//! **The root is the API.** Every name is re-exported there, so
//! `tutti_music::Note` resolves directly: import from the root, the modules are
//! private.
//!
//! ## What this crate does not own
//!
//! Anything that renders, decodes, shares state between threads or opens a
//! device. It names only `tutti-units` among the workspace crates (its outside
//! dependencies are `libm` and `thiserror`, plus `serde` behind its feature),
//! is `no_std` with `alloc`, and is `#![forbid(unsafe_code)]`. The tempo map, the
//! transport and the engine that read these types are other crates'.
//!
//! ## Example: a bar position
//!
//! ```rust
//! use tutti_music::{BarNumber, BeatsPerBar, TimeSignature};
//! use tutti_units::Beat;
//!
//! // In 4/4, beat 8.0 of the timeline opens the third bar.
//! let pos = TimeSignature::from_numbers(4, 4).unwrap().bar_at(Beat::new(8.0));
//! assert_eq!(pos.bar, BarNumber::new(3));
//! assert_eq!(pos.beat_in_bar, BeatsPerBar::new(1).unwrap());
//! ```
//!
//! ## Features
//!
//! Off by default (`default = []`).
//!
//! - `serde`: `Serialize`/`Deserialize` on the document- and wire-carried types:
//!   `Note`, `NoteDuration`, the meter vocabulary, the timecode types and `Adsr`, and
//!   `tutti-units`' `serde` with them.
#![forbid(unsafe_code)]
#![cfg_attr(not(test), no_std)]
#![deny(missing_docs)]
#![cfg_attr(docsrs, feature(doc_cfg))]

extern crate alloc;

// Private: everything public in these is re-exported at the root below, so the
// module path would be a second name for a type that already has one.
mod adsr;
mod bars;
mod duration;
mod meter;
mod note;
#[cfg(test)]
mod range_contract;
mod smpte;

pub use adsr::Adsr;
pub use bars::{BarCount, BarNumber};
pub use duration::{NoteDuration, NoteModifier};
pub use note::{Note, PitchClass};
#[cfg(feature = "serde")]
pub use smpte::TryFromSmpteTimecodeError;
pub use smpte::{
    SmpteFrameRate, SmpteTimecode, TimecodeHours, TimecodeMinutes, TimecodeSeconds,
    TryFromTimecodeHoursError, TryFromTimecodeMinutesError, TryFromTimecodeSecondsError,
};

pub use meter::{
    BarPosition, BeatsPerBar, MeterChange, MeterMap, NoteValue, TimeSignature,
    TryFromBeatsPerBarError, TryFromNoteValueError,
};
