//! Notes, chords, scales, tunings, bar numbers and video timecode, each as its own type.
//!
//! Use it wherever a program talks about music the way a musician does: a score editor, a
//! sequencer, a tuner. It plays no sound. It works out what a note's frequency is, or which bar a
//! moment of a song is in.
//!
//! # Quick start
//!
//! A *note* is one pitch, such as the A above middle C, which tuners use as their reference:
//!
//! ```
//! use tutti_music::{Note, PitchClass};
//!
//! let a4 = Note::new(PitchClass::A, 4);
//! assert!((a4.frequency().get() - 440.0).abs() < 1e-9);
//! ```
//!
//! Songs are counted in *beats*, the pulse you tap your foot to, grouped into *bars*. The *time
//! signature* says how many beats make a bar. Here two bars of four are followed by bars of
//! seven:
//!
//! ```
//! use tutti_music::{BarNumber, BeatsPerBar, MeterChange, MeterMap, TimeSignature};
//! use tutti_units::Beat;
//!
//! let four_four = TimeSignature::from_numbers(4, 4).unwrap();
//! let seven_eight = TimeSignature::from_numbers(7, 8).unwrap();
//! let meter = MeterMap::new([
//!     MeterChange::new(Beat::ZERO, four_four),
//!     MeterChange::new(Beat::new(8.0), seven_eight),
//! ])
//! .unwrap();
//!
//! let position = meter.bar_at(Beat::new(9.0));
//! assert_eq!(position.bar, BarNumber::new(3));
//! assert_eq!(position.beat_in_bar, BeatsPerBar::new(3).unwrap());
//! ```
//!
//! # Which type should you use?
//!
//! For pitches:
//!
//! - [`Note`]: a pitch with its octave, such as C#4.
//! - [`PitchClass`]: a note name without the octave, such as C#.
//!
//! For groups of pitches:
//!
//! - [`Chord`]: notes that sound together.
//! - [`Scale`]: the notes a melody draws on.
//! - [`Key`]: the home note of a piece, and whether it is major or minor.
//! - [`PitchClassSet`]: any set of note names.
//!
//! For other tunings than a piano's:
//!
//! - [`Temperament`]: how far each step of a scale is from the first.
//! - [`KeyMapping`]: which key of a keyboard plays which step.
//!
//! For rhythm and position in a piece:
//!
//! - [`NoteDuration`]: the length of a written note, such as a dotted eighth.
//! - [`TimeSignature`]: one way of grouping beats into bars, for a whole piece.
//! - [`MeterMap`]: a piece that changes its time signature.
//! - [`BarNumber`] and [`BarCount`]: a bar, and a distance in bars.
//!
//! For film and video:
//!
//! - [`SmpteTimecode`]: a time written as hours, minutes, seconds and picture frames.
//! - [`SmpteFrameRate`]: how many picture frames there are in a second.
//!
//! # Beats and time
//!
//! A position in this crate is a [`Beat`](tutti_units::Beat) counted in quarter notes, whatever
//! the time signature. To turn beats into seconds or audio frames you need the tempo, the speed of
//! the music: use `tutti-tempo`. Its crate page shows the two together.
//!
//! # Chords and timecode
//!
//! A chord is a root note and the steps above it, counted in *semitones*, the step from one piano
//! key to the next:
//!
//! ```
//! use tutti_music::{Chord, PitchClass};
//!
//! let d_minor = Chord::minor(PitchClass::D);
//! assert_eq!(d_minor.intervals.get(), 0x89); // 0, 3 and 7 semitones up
//! assert!(d_minor.tones().contains(PitchClass::F));
//! ```
//!
//! A timecode labels a moment by its picture frame. Half a second is frame 15 of 30:
//!
//! ```
//! use tutti_music::{SmpteFrameRate, SmpteTimecode};
//! use tutti_units::Seconds;
//!
//! let at = SmpteTimecode::from_seconds(Seconds::new(3661.5), SmpteFrameRate::Fps30).unwrap();
//! assert_eq!(at.to_string(), "01:01:01:15");
//! ```
//!
//! # Unit types
//!
//! Beats, hertz and cents are types from `tutti-units`, re-exported here as [`tutti_units`]. If
//! you also add it to your `Cargo.toml`, use the same version.
//!
//! # Crate features
//!
//! - `serde` (off by default): `Serialize` and `Deserialize` for the values of this crate, such as
//!   [`Note`], [`MeterMap`] and [`KeyMapping`].
//!
//! The crate is `no_std`, needs `alloc` and has no `unsafe` code.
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
