//! The scale file, `.scl`.

use crate::text::{self, Line};
use alloc::vec::Vec;
use tutti_music::{Temperament, TemperamentError};
use tutti_units::{Cents, FrequencyRatio};

/// Why bytes are not a scale file. A line number counts from 1 and counts comments.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum SclError {
    /// The file starts with a UTF-8 byte order mark.
    #[error("a scale file does not start with a byte order mark")]
    ByteOrderMark,
    /// There is no line that is not a comment.
    #[error("there is no description line")]
    MissingDescription,
    /// There is no line after the description.
    #[error("there is no line with the number of pitches")]
    MissingCount,
    /// The line after the description is not a whole number alone.
    #[error("line {line} is not the number of pitches")]
    BadCount {
        /// The line.
        line: usize,
    },
    /// The file ends before the pitches it counts.
    #[error("{expected} pitches were announced and {found} are there")]
    MissingPitch {
        /// The number the file states.
        expected: usize,
        /// How many pitch lines follow.
        found: usize,
    },
    /// A pitch line starts with neither cents nor a ratio.
    #[error("line {line} is not a pitch")]
    BadPitch {
        /// The line.
        line: usize,
    },
    /// A ratio below zero.
    #[error("line {line} has a negative ratio")]
    NegativeRatio {
        /// The line.
        line: usize,
    },
    /// A ratio with 0 above or below the line.
    #[error("line {line} has a ratio with a zero, which is no pitch")]
    ZeroRatio {
        /// The line.
        line: usize,
    },
    /// A line follows the pitches the file counts.
    #[error("line {line} comes after the last pitch the file counts")]
    ExtraLine {
        /// The line.
        line: usize,
    },
}

/// A scale file as written: its description and its pitches.
#[derive(Clone, Debug, PartialEq)]
pub struct Scl {
    description: Vec<u8>,
    pitches: Vec<Cents>,
}

impl Scl {
    /// Returns the description line, in the character set of the file.
    ///
    /// The format leaves the set to the author; files of the Scala archive are ISO 8859-1,
    /// whose bytes are the first 256 characters:
    /// `description().iter().map(|&byte| char::from(byte)).collect::<String>()`.
    #[must_use]
    pub fn description(&self) -> &[u8] {
        &self.description
    }

    /// Returns the pitches in the order of the file, in cents above 1/1, which is implied and
    /// not among them. The last is the period.
    #[must_use]
    pub fn pitches(&self) -> &[Cents] {
        &self.pitches
    }

    /// Returns the scale as a temperament: the last pitch is its period.
    ///
    /// # Errors
    ///
    /// [`TemperamentError::Empty`] for a file of no pitches, and
    /// [`TemperamentError::Period`] where the last pitch is not above 1/1.
    pub fn temperament(&self) -> Result<Temperament, TemperamentError> {
        Temperament::from_cents(self.pitches.iter().copied())
    }
}

/// Reads a scale file from its bytes. The crate docs say what is accepted.
///
/// What is allocated grows with the pitch lines read, not with the number the file states.
///
/// # Errors
///
/// [`SclError`], with the line, for bytes that are not a scale file.
pub fn parse_scl(input: &[u8]) -> Result<Scl, SclError> {
    if input.starts_with(text::BYTE_ORDER_MARK) {
        return Err(SclError::ByteOrderMark);
    }
    let mut lines = text::lines(input);
    let description = lines.next().ok_or(SclError::MissingDescription)?;
    let count = lines.next().ok_or(SclError::MissingCount)?;
    let expected: usize = match text::split_word(count.bytes) {
        (word, []) if !word.is_empty() => text::whole(word),
        _ => None,
    }
    .ok_or(SclError::BadCount { line: count.number })?;

    let mut pitches = Vec::new();
    for found in 0..expected {
        let line = lines
            .next()
            .ok_or(SclError::MissingPitch { expected, found })?;
        pitches.push(pitch(line)?);
    }
    if let Some(extra) = lines.find(|line| !text::trim(line.bytes).is_empty()) {
        return Err(SclError::ExtraLine { line: extra.number });
    }
    Ok(Scl {
        description: description.bytes.to_vec(),
        pitches,
    })
}

/// The pitch at the start of `line`.
fn pitch(line: Line<'_>) -> Result<Cents, SclError> {
    let bad = SclError::BadPitch { line: line.number };
    let (word, rest) = text::split_word(line.bytes);
    // A value broken by a space, not a value and the text after it.
    if rest.starts_with(b"/") || rest.starts_with(b".") {
        return Err(bad);
    }
    if word.contains(&b'.') {
        let (sign, magnitude) = match word.strip_prefix(b"-") {
            Some(magnitude) => (-1.0, magnitude),
            None => (1.0, word),
        };
        let cents = text::decimal(magnitude).ok_or(bad)?;
        return Ok(Cents::new(sign * cents));
    }
    let mut terms = word.splitn(2, |&byte| byte == b'/');
    let over = term(terms.next().unwrap_or_default(), line.number)?;
    let under = terms
        .next()
        .map_or(Ok(1), |under| term(under, line.number))?;
    // Both terms are 1 or more and below 2^64, so the quotient is a ratio.
    let ratio = FrequencyRatio::new(over as f64 / under as f64).ok_or(bad)?;
    Ok(Cents::from_pitch_ratio(ratio))
}

/// One term of a ratio.
fn term(word: &[u8], line: usize) -> Result<u64, SclError> {
    let bad = SclError::BadPitch { line };
    let (negative, digits) = match word.strip_prefix(b"-") {
        Some(digits) => (true, digits),
        None => (false, word),
    };
    if digits.is_empty() {
        return Err(bad);
    }
    let value: u64 = text::whole(digits).ok_or(bad)?;
    match (negative, value) {
        (true, _) => Err(SclError::NegativeRatio { line }),
        (false, 0) => Err(SclError::ZeroRatio { line }),
        (false, _) => Ok(value),
    }
}
