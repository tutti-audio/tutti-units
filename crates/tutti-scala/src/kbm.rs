//! The keyboard mapping file, `.kbm`.

use crate::text::{self, Line};
use alloc::vec::Vec;
use core::fmt;
use tutti_music::{KeyMapping, KeyMappingError};
use tutti_units::PositiveHz;

/// One of the seven values at the top of a mapping file, in the order they come.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum KbmField {
    /// The size of the map.
    Size,
    /// The first key to retune.
    FirstKey,
    /// The last key to retune.
    LastKey,
    /// The key that the first entry of the map goes to.
    MiddleKey,
    /// The key whose frequency is given.
    ReferenceKey,
    /// The frequency of the reference key, in hertz.
    ReferenceFrequency,
    /// The step that counts as an octave.
    FormalOctave,
}

impl fmt::Display for KbmField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Size => "size of the map",
            Self::FirstKey => "first key to retune",
            Self::LastKey => "last key to retune",
            Self::MiddleKey => "middle key",
            Self::ReferenceKey => "reference key",
            Self::ReferenceFrequency => "reference frequency",
            Self::FormalOctave => "formal-octave degree",
        })
    }
}

/// The reason bytes are not a keyboard mapping file.
///
/// A line number counts from 1, comments included.
#[derive(Clone, Copy, Debug, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum KbmError {
    /// The file starts with a UTF-8 byte order mark.
    #[error("a mapping file does not start with a byte order mark")]
    ByteOrderMark,
    /// The file ends before this value.
    #[error("the file has no {field}")]
    Missing {
        /// The first value that is not there.
        field: KbmField,
    },
    /// A line is not the value that belongs there.
    #[error("line {line} is not the {field}")]
    Bad {
        /// The line.
        line: usize,
        /// The value the line should hold.
        field: KbmField,
    },
    /// A line of the map is neither a step number nor `x`.
    #[error("line {line} is neither a scale degree nor x")]
    BadEntry {
        /// The line.
        line: usize,
    },
    /// The map has more entries than its size.
    #[error("line {line} is an entry past the {size} the map has")]
    ExtraEntry {
        /// The line.
        line: usize,
        /// The size of the map.
        size: u32,
    },
    /// The values read do not make a mapping: a key above 127, a first key above the last, or a silent
    /// reference key.
    #[error(transparent)]
    Mapping(#[from] KeyMappingError),
}

/// Reads a keyboard mapping file from its bytes.
///
/// The file has one value per line, in this order:
///
/// 1. the size of the map, the number of keys after which it repeats;
/// 2. the first key to retune;
/// 3. the last key to retune;
/// 4. the middle key, which gets the first entry of the map;
/// 5. the reference key;
/// 6. its frequency in hertz;
/// 7. the step that counts as an octave;
/// 8. the map: a step number, or `x` for a silent key, for each key from the middle one up.
///
/// # Errors
///
/// Returns a [`KbmError`] for bytes that are not a mapping file, and for values that make no
/// [`KeyMapping`].
///
/// A short file says what is missing, and key 200 does not exist:
///
/// ```
/// use tutti_scala::{KbmError, KbmField, parse_kbm};
/// use tutti_scala::tutti_music::KeyMappingError;
///
/// assert_eq!(
///     parse_kbm(b"0\n0\n"),
///     Err(KbmError::Missing { field: KbmField::LastKey }),
/// );
/// assert_eq!(
///     parse_kbm(b"0\n0\n127\n200\n69\n440.0\n0\n"),
///     Err(KbmError::Mapping(KeyMappingError::Key { key: 200 })),
/// );
/// ```
///
/// # Examples
///
/// A map of two keys, the second one silent (`x`). It repeats an octave higher every two keys:
///
/// ```
/// use tutti_scala::{parse_kbm, parse_scl};
///
/// // Size 2, keys 0 to 127, middle and reference key 60 at 440 Hz, octave step 1.
/// let mapping = parse_kbm(b"2\n0\n127\n60\n60\n440.0\n1\n0\nx\n")?;
/// let octave = parse_scl(b"Octave\n 1\n 2/1\n")?.temperament()?;
///
/// assert_eq!(mapping.pitch(&octave, 61), None);
/// let low = mapping.pitch(&octave, 60).unwrap().get();
/// let high = mapping.pitch(&octave, 62).unwrap().get();
/// assert!((high - low - 12.0).abs() < 1e-9); // twelve semitones
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # What is accepted
///
/// The rules of "Mappings" in the [Scala help]:
///
/// - A size of 0 gives each key the next step. The octave line is still there and means nothing.
///   ("or zero for a linear mapping")
/// - A map shorter than its size leaves the other keys silent. ("At the end, unmapped keys may be
///   left out.")
/// - Step numbers "can be any number, also negative, also lie outside the scale range". Each
///   repeat of the map is higher by the pitch of the octave step, which "determines difference in
///   pitch between adjacent mapping patterns".
/// - A silent reference key is refused: the help calls it an error.
///
/// Where the help says nothing, these are refused:
///
/// - a map longer than its size, or a blank line between values;
/// - text after a value, `X` for `x`, or a sign other than `-` on a step;
/// - a key outside 0 to 127, or a first key above the last;
/// - a frequency that is not digits with at most one period, or is zero.
///
/// The help does not say what a comment is here; `!` at the start of a line is taken, as in the
/// scale file and in its example. The reference key may lie outside the keys to retune.
///
/// [Scala help]: https://www.huygens-fokker.org/scala/help.htm
pub fn parse_kbm(input: &[u8]) -> Result<KeyMapping, KbmError> {
    if input.starts_with(text::BYTE_ORDER_MARK) {
        return Err(KbmError::ByteOrderMark);
    }
    let mut lines = text::lines(input);
    let size: u32 = value(&mut lines, KbmField::Size, text::whole)?;
    let first: u8 = value(&mut lines, KbmField::FirstKey, text::whole)?;
    let last: u8 = value(&mut lines, KbmField::LastKey, text::whole)?;
    let middle: u8 = value(&mut lines, KbmField::MiddleKey, text::whole)?;
    let reference_key: u8 = value(&mut lines, KbmField::ReferenceKey, text::whole)?;
    let reference = value(&mut lines, KbmField::ReferenceFrequency, |word| {
        text::decimal(word).and_then(PositiveHz::new)
    })?;
    let formal_octave = value(&mut lines, KbmField::FormalOctave, degree)?;

    let mut entries: Vec<Option<i32>> = Vec::new();
    while let Some(line) = lines.next() {
        let word = text::trim(line.bytes);
        if word.is_empty() {
            // Blank lines end a file; between two entries one is not an entry.
            if lines.all(|rest| text::trim(rest.bytes).is_empty()) {
                break;
            }
            return Err(KbmError::BadEntry { line: line.number });
        }
        let entry = match word {
            b"x" => None,
            _ => Some(degree(word).ok_or(KbmError::BadEntry { line: line.number })?),
        };
        if u64::try_from(entries.len()).map_or(true, |count| count >= u64::from(size)) {
            return Err(KbmError::ExtraEntry {
                line: line.number,
                size,
            });
        }
        entries.push(entry);
    }

    let mapping = KeyMapping::linear(middle, reference_key, reference)?.with_range(first, last)?;
    Ok(match size {
        0 => mapping,
        _ => mapping.with_pattern(size, entries, formal_octave)?,
    })
}

/// The next line's value: the whole line, but for the spaces around it.
fn value<'a, T>(
    lines: &mut impl Iterator<Item = Line<'a>>,
    field: KbmField,
    read: impl FnOnce(&[u8]) -> Option<T>,
) -> Result<T, KbmError> {
    let line = lines.next().ok_or(KbmError::Missing { field })?;
    let word = text::trim(line.bytes);
    (!word.is_empty())
        .then(|| read(word))
        .flatten()
        .ok_or(KbmError::Bad {
            line: line.number,
            field,
        })
}

/// A scale degree: digits, with a `-` before them for one below zero.
fn degree(word: &[u8]) -> Option<i32> {
    let digits = word.strip_prefix(b"-").unwrap_or(word);
    if digits.is_empty() || !digits.iter().all(u8::is_ascii_digit) {
        return None;
    }
    core::str::from_utf8(word).ok()?.parse().ok()
}
