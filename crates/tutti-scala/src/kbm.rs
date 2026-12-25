//! The keyboard mapping file, `.kbm`.

use crate::text::{self, Line};
use alloc::vec::Vec;
use core::fmt;
use tutti_music::{KeyMapping, KeyMappingError};
use tutti_units::PositiveHz;

/// A value of a mapping file before its map, in the order they come.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum KbmField {
    /// The size of the map.
    Size,
    /// The first key to retune.
    FirstKey,
    /// The last key to retune.
    LastKey,
    /// The key the first entry of the map goes to.
    MiddleKey,
    /// The key whose frequency is given.
    ReferenceKey,
    /// The frequency of the reference key, in hertz.
    ReferenceFrequency,
    /// The degree taken as the formal octave.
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

/// Why bytes are not a keyboard mapping file. A line number counts from 1 and counts comments.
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
    /// A line of the map is neither a degree nor `x`.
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
    /// The values read make no mapping: a key above 127, a first key above the last, or an
    /// unmapped reference key.
    #[error(transparent)]
    Mapping(#[from] KeyMappingError),
}

/// Reads a keyboard mapping file from its bytes. The crate docs say what is accepted.
///
/// What is allocated grows with the entries read, not with the size the file states.
///
/// # Errors
///
/// [`KbmError`], with the line, for bytes that are not a mapping file, and for values that make
/// no [`KeyMapping`].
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
