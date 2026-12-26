//! Reads the tuning files of the Scala program: scales and keyboard mappings.
//!
//! A *scale file* (`.scl`) lists the pitches of a scale, so that you can tune an instrument
//! differently from a piano. A *keyboard mapping* (`.kbm`) says which key plays which of them.
//! [Scala] is the program that introduced both.
//!
//! This crate takes the bytes of a file and opens none itself.
//!
//! # Quick start
//!
//! A scale of quarter tones, half the step from one piano key to the next, on a keyboard:
//!
//! ```
//! use tutti_scala::{parse_kbm, parse_scl};
//!
//! // A description, the number of pitches, then the pitches in cents.
//! let scale = parse_scl(b"Quarter tones\n 2\n 50.0\n 100.0\n")?;
//! // Middle C is key 60, and key 69 sounds at 440 Hz.
//! let mapping = parse_kbm(b"0\n0\n127\n60\n69\n440.0\n2\n")?;
//!
//! let temperament = scale.temperament()?;
//! let pitch = mapping.pitch(&temperament, 70).unwrap();
//! // One key above A (69) is now half a key's step higher.
//! assert!((pitch.get() - 69.5).abs() < 1e-9);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! A *cent* is a hundredth of the step between two piano keys.
//!
//! # Which function should you use?
//!
//! - [`parse_scl`] reads a scale file into an [`Scl`]. [`Scl::temperament`] turns it into a
//!   [`Temperament`](tutti_music::Temperament).
//! - [`parse_kbm`] reads a mapping file into a [`KeyMapping`](tutti_music::KeyMapping).
//!
//! The page of each function says what it accepts.
//!
//! # What both files share
//!
//! A file is lines of text, ending in a line feed, or a carriage return and line feed. A line that
//! starts with `!` is a comment. Only spaces and tabs are white space, and blank lines after the
//! last value are ignored.
//!
//! The format page allows "ASCII or 8-bit character text-files", in any character set. Every value
//! is ASCII, so only the description and comments can hold other bytes. A file that starts with a
//! UTF-8 byte order mark is refused.
//!
//! # Untrusted input
//!
//! No input makes a function panic. Memory grows with the lines read, not with a count the file
//! states.
//!
//! # Re-exports
//!
//! `tutti-music` and `tutti-units` are re-exported as [`tutti_music`] and [`tutti_units`], so you
//! can name their types without adding them.
//!
//! The crate is `no_std`, needs `alloc` and has no `unsafe` code.
//!
//! [Scala]: https://www.huygens-fokker.org/scala/
#![forbid(unsafe_code)]
#![cfg_attr(not(test), no_std)]
#![deny(missing_docs)]
#![cfg_attr(docsrs, feature(doc_cfg))]

extern crate alloc;

mod kbm;
mod scl;
mod text;

pub use tutti_music;
pub use tutti_units;

pub use kbm::{KbmError, KbmField, parse_kbm};
pub use scl::{Scl, SclError, parse_scl};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
