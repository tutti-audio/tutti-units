//! The scale file, `.scl`.

use crate::text::{self, Line};
use alloc::vec::Vec;
use tutti_music::{Temperament, TemperamentError};
use tutti_units::{Cents, FrequencyRatio};

/// The reason bytes are not a scale file.
///
/// A line number counts from 1, comments included.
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
    /// The file ends before the number of pitches it states.
    #[error("{expected} pitches were announced and {found} are there")]
    MissingPitch {
        /// The number the file states.
        expected: usize,
        /// The number of pitch lines there are.
        found: usize,
    },
    /// A pitch line starts with neither cents nor a ratio.
    #[error("line {line} is not a pitch")]
    BadPitch {
        /// The line.
        line: usize,
    },
    /// A ratio is below zero.
    #[error("line {line} has a negative ratio")]
    NegativeRatio {
        /// The line.
        line: usize,
    },
    /// A ratio has a 0 above or below the line, so it is no pitch.
    #[error("line {line} has a ratio with a zero, which is no pitch")]
    ZeroRatio {
        /// The line.
        line: usize,
    },
    /// A line follows the last pitch the file states.
    #[error("line {line} comes after the last pitch the file counts")]
    ExtraLine {
        /// The line.
        line: usize,
    },
}

/// The contents of a scale file: its description and its pitches.
///
/// [`parse_scl`] returns it.
#[derive(Clone, Debug, PartialEq)]
pub struct Scl {
    description: Vec<u8>,
    pitches: Vec<Cents>,
}

impl Scl {
    /// Returns the description line, as bytes.
    ///
    /// The format does not fix the character set. Files of the Scala archive use ISO 8859-1, where
    /// each byte is one character.
    ///
    /// # Examples
    ///
    /// The byte `0xE9` is an é:
    ///
    /// ```
    /// use tutti_scala::parse_scl;
    ///
    /// let scale = parse_scl(b"Caf\xE9\n0\n")?;
    /// let text: String = scale.description().iter().map(|&byte| char::from(byte)).collect();
    /// assert_eq!(text, "Café");
    /// # Ok::<(), tutti_scala::SclError>(())
    /// ```
    #[must_use]
    pub fn description(&self) -> &[u8] {
        &self.description
    }

    /// Returns the pitches in the order of the file, in cents above the first note.
    ///
    /// The first note, written 1/1, is implied and not in the list. The last pitch is the *period*,
    /// after which the scale repeats. [`parse_scl`] shows it.
    #[must_use]
    pub fn pitches(&self) -> &[Cents] {
        &self.pitches
    }

    /// Returns the scale as a [`Temperament`], with the last pitch as its period.
    ///
    /// # Errors
    ///
    /// - [`TemperamentError::Empty`] if the file has no pitches.
    /// - [`TemperamentError::Period`] if the last pitch is not above the first note.
    ///
    /// # Examples
    ///
    /// A fifth and an octave, and a file with no pitches:
    ///
    /// ```
    /// use tutti_scala::parse_scl;
    /// use tutti_scala::tutti_music::TemperamentError;
    ///
    /// let fifths = parse_scl(b"Fifths\n 2\n 3/2\n 2/1\n")?;
    /// assert!((fifths.temperament()?.cents(1).get() - 701.955).abs() < 1e-3);
    ///
    /// let empty = parse_scl(b"Nothing\n 0\n")?;
    /// assert_eq!(empty.temperament(), Err(TemperamentError::Empty));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn temperament(&self) -> Result<Temperament, TemperamentError> {
        Temperament::from_cents(self.pitches.iter().copied())
    }
}

/// Reads a scale file from its bytes.
///
/// The first line that is not a comment describes the scale and may be empty. The second is the
/// number of pitches. One pitch per line follows.
///
/// # Errors
///
/// Returns an [`SclError`] for bytes that are not a scale file.
///
/// A file that states more pitches than it has is one:
///
/// ```
/// use tutti_scala::{SclError, parse_scl};
///
/// assert_eq!(
///     parse_scl(b"Short\n 3\n 100.0\n"),
///     Err(SclError::MissingPitch { expected: 3, found: 1 }),
/// );
/// ```
///
/// # Examples
///
/// A pitch with a period in it is in cents. Without one it is a ratio of frequencies, so `2` means
/// 2/1, an octave:
///
/// ```
/// use tutti_scala::parse_scl;
/// use tutti_scala::tutti_units::Cents;
///
/// let cents = parse_scl(b"\n 2\n 2.0\n 1200.0\n")?;
/// assert_eq!(cents.pitches(), [Cents::new(2.0), Cents::new(1200.0)]);
///
/// let ratio = parse_scl(b"\n 1\n 2\n")?;
/// assert_eq!(ratio.pitches(), [Cents::new(1200.0)]);
/// # Ok::<(), tutti_scala::SclError>(())
/// ```
///
/// # What is accepted
///
/// The rules of the [format page], and where it says nothing:
///
/// - Pitches need not rise. A pitch's step number is its place in the file.
/// - Text after a pitch is ignored, if a space or tab separates it. `5/4E` and `100.0cents` are
///   refused, and so is `5 /4`.
/// - Numbers are digits, with one `-` for negative cents. `+5.0` and `1.0e3` are refused.
/// - A negative ratio is an error, and so is a ratio with a 0.
/// - Ratio terms go up to 2⁶⁴ - 1. The page asks for at least 2³¹ - 1.
/// - The count stands alone on its line. A further line that is neither blank nor a comment is
///   refused.
///
/// A count of 0 reads, as a scale of the first note alone, and so does a last pitch that is not
/// above zero. [`Scl::temperament`] refuses both.
///
/// The page does not say that the last pitch is the period. The [Scala help] does, under "Scales":
/// "The last note (with the highest degree number) of a scale serves as the formal octave".
///
/// [format page]: https://www.huygens-fokker.org/scala/scl_format.html
/// [Scala help]: https://www.huygens-fokker.org/scala/help.htm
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
