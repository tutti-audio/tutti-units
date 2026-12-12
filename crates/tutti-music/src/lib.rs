#![doc = include_str!("../README.md")]
//! ## What this is
//!
//! The vocabulary of written music, over the unit newtypes of `tutti-units`: a
//! note, a duration, a time signature and the bar a beat falls in, a timecode.
//! It holds no audio and no clock, so a score editor or a sequencer that never
//! renders can use it alone. What is in it:
//!
//! - **Notes**: `Note` and `PitchClass`, twelve-tone equal temperament in
//!   scientific pitch notation, ordered by pitch. A MIDI note number is a
//!   conversion a MIDI crate writes, not this crate's. `Adsr` is the four stages
//!   of an envelope.
//! - **Durations**: `NoteDuration`, a note value with a plain, dotted or triplet
//!   `NoteModifier`, converted to beats.
//! - **Meter**: `TimeSignature` and the `MeterMap` timeline of changes, each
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
//!   `Note`, `NoteDuration`, the meter vocabulary, the timecode types and `Adsr`, and
//!   `tutti-units`' `serde` with them.
#![forbid(unsafe_code)]
#![cfg_attr(not(test), no_std)]
#![deny(missing_docs)]

extern crate alloc;

// Private: everything public in these is re-exported at the root below, so the
// module path would be a second name for a type that already has one.
mod adsr;
mod bars;
mod meter;
mod pitch;
mod rhythm;
mod timecode;

pub use adsr::Adsr;
pub use bars::{BarCount, BarNumber};
pub use meter::{BarPosition, MeterChange, MeterMap, TimeSignature};
pub use pitch::{Note, PitchClass};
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
