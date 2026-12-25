//! Parses the two files of the Scala tuning program: a scale (`.scl`) with [`parse_scl`] and a
//! keyboard mapping (`.kbm`) with [`parse_kbm`].
//!
//! A scale file holds the pitches of one scale, which [`Scl::temperament`] turns into a
//! [`Temperament`](tutti_music::Temperament). A mapping file says which MIDI key plays which
//! degree of a scale and at what reference frequency, and is read into a
//! [`KeyMapping`](tutti_music::KeyMapping). Neither function takes a path or opens a file.
//!
//! ```
//! use tutti_scala::{parse_kbm, parse_scl};
//!
//! let scale = parse_scl(b"Quarter tones\n 2\n 50.0\n 100.0\n")?;
//! let mapping = parse_kbm(b"0\n0\n127\n60\n69\n440.0\n2\n")?;
//! let pitch = mapping.pitch(&scale.temperament()?, 70).unwrap();
//! // One key above A4 is half a semitone above it.
//! assert!((pitch.get() - 69.5).abs() < 1e-9);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! # What both files share
//!
//! A file is lines of text, ended by a line feed or a carriage return and line feed. A line
//! whose first character is `!` is a comment. Space and horizontal tab are the only white space.
//! Blank lines after the last value are ignored.
//!
//! The format page allows "ASCII or 8-bit character text-files", in whatever character set the
//! author chose. Every value is ASCII, so the parser reads bytes and never decodes them: only the
//! description and the comments can hold other bytes. A file that starts with a UTF-8 byte order
//! mark, which neither page mentions, is refused.
//!
//! # The scale file
//!
//! As the [format page] has it: the first line that is not a comment describes the scale and can
//! be empty, the second is the number of pitches, and one pitch a line follows. Degree 0, 1/1,
//! is implied. A pitch with a period in it is in cents, and can be negative; one without is a
//! ratio, `3/2`, or a whole number, `2` for `2/1`. A negative ratio is an error. Text after a
//! pitch is ignored. The count can be 0. The last pitch is the period: the page does not say so,
//! and the Scala help does, under "Scales": "The last note (with the highest degree number) of a
//! scale serves as the formal octave".
//!
//! Where the pages say nothing, this crate reads as follows.
//!
//! - **Order**: pitches need not rise. The degree of a pitch is its place in the file.
//! - **Text after a pitch** is what follows the value and a space or tab. A value with text
//!   against it (`5/4E`, `100.0cents`) is refused, and so is one followed by `/` or `.`
//!   (`5 /4`), which is a value broken by a space rather than a value and a remark.
//! - **Numbers** are digits, with one `-` for negative cents. `+5.0` and `1.0e3` are refused.
//! - **A ratio with a 0** above or below the line has no pitch and is refused.
//! - **Ratio terms** go up to 2⁶⁴ - 1 (the page asks for at least 2³¹ - 1).
//! - **The count** stands alone on its line, and a line that is neither blank nor a comment
//!   after the counted pitches is refused.
//! - **A count of 0** reads as a scale of 1/1 alone. It has no period, so
//!   [`Scl::temperament`] refuses it.
//! - **A period that is not above zero** reads, and [`Scl::temperament`] refuses it.
//!
//! # The mapping file
//!
//! As "Mappings" in the [Scala help] has it, one value a line: the size of the map (the pattern
//! repeats every so many keys), the first and last key to retune, the middle key, where the
//! first entry of the map goes, the reference key, its frequency, the degree taken as the formal
//! octave, then the map: a degree or `x` (unmapped) for each key from the middle one up.
//!
//! - **A size of 0** is a linear mapping, one degree a key. The formal-octave line is still
//!   there, and means nothing. (The help: "or zero for a linear mapping".)
//! - **A map shorter than its size** leaves the rest unmapped: "At the end, unmapped keys may
//!   be left out."
//! - **The formal-octave degree** and the degrees in the map "can be any number, also negative,
//!   also lie outside the scale range". Each repeat of the pattern is higher by the pitch of
//!   the formal-octave degree, which "determines difference in pitch between adjacent mapping
//!   patterns".
//! - **An unmapped reference key** is refused: the help calls it an error.
//!
//! Where the help says nothing, this crate refuses: a map longer than its size, text after a
//! value, a blank line between values, `X` for `x`, a sign other than `-` on a degree, a key
//! outside 0 to 127, a first key above the last, a frequency that is not digits with at most one
//! period, or is zero. The help does not say what a comment is in this file; `!` at the start of
//! a line is taken as in the scale file, as in its example. The reference key can lie outside
//! the keys to retune.
//!
//! [format page]: https://www.huygens-fokker.org/scala/scl_format.html
//! [Scala help]: https://www.huygens-fokker.org/scala/help.htm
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
