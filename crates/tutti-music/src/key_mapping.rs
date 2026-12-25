//! [`KeyMapping`]: which key plays which degree of a [`Temperament`], and at what frequency.

use crate::{Note, Temperament};
use alloc::vec::Vec;
use tutti_units::{Cents, FrequencyRatio, PositiveHz, Semitones};

/// The highest MIDI note number.
const LAST_KEY: u8 = 127;

/// [`Note::A4_HZ`] as the reference of the default mapping.
const A440: PositiveHz = PositiveHz::new(Note::A4_HZ.get()).unwrap();

/// Why a [`KeyMapping`] was refused.
#[derive(Clone, Copy, Debug, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum KeyMappingError {
    /// A key is not a MIDI note number, 0 to 127.
    #[error("{key} is not a key: keys are 0 to 127")]
    Key {
        /// The number given.
        key: u8,
    },
    /// The first key of the tuned range is above the last.
    #[error("the first tuned key {first} is above the last {last}")]
    Range {
        /// The first key.
        first: u8,
        /// The last key.
        last: u8,
    },
    /// The reference frequency is too far from 440 Hz for its interval from it to be an `f64`.
    #[error("the reference frequency {} Hz has no interval from 440 Hz", .reference.get())]
    Reference {
        /// The frequency given.
        reference: PositiveHz,
    },
    /// A pattern repeats every zero keys. A mapping of one degree a key is
    /// [`KeyMapping::linear`].
    #[error("a key pattern needs at least one key")]
    EmptyPattern,
    /// A pattern lists more degrees than it has keys.
    #[error("{count} degrees do not fit a pattern of {size} keys")]
    TooManyDegrees {
        /// How many keys the pattern has.
        size: u32,
        /// How many degrees were given.
        count: usize,
    },
    /// The reference key plays no degree, so the reference frequency tunes nothing.
    #[error("the reference key {key} is unmapped")]
    ReferenceUnmapped {
        /// The reference key.
        key: u8,
    },
}

/// The degrees of a group of keys that repeats along the keyboard.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
struct Pattern {
    /// How many keys the pattern repeats after. Never zero.
    size: u32,
    /// The degree of each key from the middle key up, `None` for an unmapped one. At most
    /// `size` long; the keys past its end are unmapped.
    degrees: Vec<Option<i32>>,
    /// The degree whose pitch above degree 0 is what one repeat of the pattern adds.
    formal_octave: i32,
}

/// Which degree of a [`Temperament`] each MIDI key plays, and the frequency of one of them: what
/// a Scala keyboard mapping (`.kbm`) says.
///
/// The **middle key** plays the first entry of the mapping. The **reference key** sounds at the
/// **reference frequency**, and every other key at its interval from it. Keys outside the tuned
/// range, and keys a pattern leaves unmapped, have no pitch.
///
/// A [`linear`](Self::linear) mapping gives each key the next degree. A mapping
/// [`with_pattern`](Self::with_pattern) repeats a list of degrees every so many keys, each
/// repeat higher by the pitch of the formal-octave degree.
///
/// # Pitch
///
/// [`pitch`](Self::pitch) is in semitones above MIDI note 0, with A4 (note 69) at 440 Hz
/// equal to 69: the pitch a MIDI Tuning Standard frequency word names.
///
/// # Examples
///
/// ```
/// use tutti_music::{KeyMapping, Temperament};
/// use tutti_units::{Cents, PositiveHz, Semitones};
///
/// let equal = Temperament::equal(12, Cents::new(1200.0)).unwrap();
/// // Middle C plays degree 0, A4 at 440 Hz: the default.
/// let a440 = KeyMapping::default();
/// assert_eq!(a440.pitch(&equal, 69), Some(Semitones::new(69.0)));
///
/// // The same scale on A4 = 432 Hz.
/// let a432 = KeyMapping::linear(60, 69, PositiveHz::new(432.0).unwrap()).unwrap();
/// let pitch = a432.pitch(&equal, 69).unwrap();
/// assert!((pitch.get() - 68.682).abs() < 1e-3);
///
/// // Seven white keys of each octave play a seven-note scale; the black keys are silent.
/// let white = [Some(0), None, Some(1), None, Some(2), Some(3), None,
///              Some(4), None, Some(5), None, Some(6)];
/// let seven = Temperament::equal(7, Cents::new(1200.0)).unwrap();
/// let mapping = KeyMapping::default().with_pattern(12, white, 7).unwrap();
/// assert_eq!(mapping.pitch(&seven, 61), None);
/// assert!(mapping.pitch(&seven, 62).is_some());
/// ```
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "Stored", into = "Stored"))]
pub struct KeyMapping {
    first: u8,
    last: u8,
    middle: u8,
    reference_key: u8,
    reference: PositiveHz,
    pattern: Option<Pattern>,
}

impl Default for KeyMapping {
    /// The linear mapping with degree 0 on middle C (note 60) and A4 (note 69) at 440 Hz.
    fn default() -> Self {
        Self {
            first: 0,
            last: LAST_KEY,
            middle: 60,
            reference_key: 69,
            reference: A440,
            pattern: None,
        }
    }
}

/// `key`, if it is a MIDI note number.
fn checked(key: u8) -> Result<u8, KeyMappingError> {
    if key <= LAST_KEY {
        Ok(key)
    } else {
        Err(KeyMappingError::Key { key })
    }
}

/// The interval from A440 up to `reference`, or `None` where the quotient is no ratio.
fn from_a440(reference: PositiveHz) -> Option<Semitones> {
    FrequencyRatio::new(reference.get() / Note::A4_HZ.get()).map(Semitones::from_pitch_ratio)
}

impl KeyMapping {
    /// Returns the mapping that gives each key the next degree, degree 0 on `middle`, with
    /// `reference_key` sounding at `reference` and all 128 keys tuned.
    ///
    /// # Errors
    ///
    /// [`KeyMappingError::Key`] for a key above 127, [`KeyMappingError::Reference`] for a
    /// frequency with no interval from 440 Hz.
    pub fn linear(
        middle: u8,
        reference_key: u8,
        reference: PositiveHz,
    ) -> Result<Self, KeyMappingError> {
        if from_a440(reference).is_none() {
            return Err(KeyMappingError::Reference { reference });
        }
        Ok(Self {
            middle: checked(middle)?,
            reference_key: checked(reference_key)?,
            reference,
            ..Self::default()
        })
    }

    /// Returns this mapping with a pattern of `size` keys in place of one degree a key.
    ///
    /// `degrees` gives the degree of each key from the middle key up, `None` for an unmapped
    /// key; keys past the end of the list, up to `size`, are unmapped. A degree can be any
    /// number, outside the temperament's period too, and more than one key can play it. The
    /// pattern repeats every `size` keys, below the middle key too, and each repeat is higher by
    /// the pitch of degree `formal_octave` above degree 0.
    ///
    /// # Errors
    ///
    /// [`KeyMappingError::EmptyPattern`] for a size of 0,
    /// [`KeyMappingError::TooManyDegrees`] for a list longer than `size`, and
    /// [`KeyMappingError::ReferenceUnmapped`] where the reference key plays no degree.
    pub fn with_pattern(
        mut self,
        size: u32,
        degrees: impl IntoIterator<Item = Option<i32>>,
        formal_octave: i32,
    ) -> Result<Self, KeyMappingError> {
        if size == 0 {
            return Err(KeyMappingError::EmptyPattern);
        }
        let degrees: Vec<Option<i32>> = degrees.into_iter().collect();
        let count = degrees.len();
        if u64::try_from(count).map_or(true, |count| count > u64::from(size)) {
            return Err(KeyMappingError::TooManyDegrees { size, count });
        }
        self.pattern = Some(Pattern {
            size,
            degrees,
            formal_octave,
        });
        if self.place(self.reference_key).is_none() {
            return Err(KeyMappingError::ReferenceUnmapped {
                key: self.reference_key,
            });
        }
        Ok(self)
    }

    /// Returns this mapping tuning only the keys `first` to `last`, both included. The middle
    /// and reference keys can lie outside them.
    ///
    /// # Errors
    ///
    /// [`KeyMappingError::Key`] for a key above 127, [`KeyMappingError::Range`] where `first`
    /// is above `last`.
    pub fn with_range(mut self, first: u8, last: u8) -> Result<Self, KeyMappingError> {
        (self.first, self.last) = (checked(first)?, checked(last)?);
        if first > last {
            return Err(KeyMappingError::Range { first, last });
        }
        Ok(self)
    }

    /// Returns the pitch `key` plays in `temperament`, in semitones above MIDI note 0 (see
    /// [the pitch](Self#pitch)), or `None` for a key outside the tuned range, an unmapped key
    /// and a number above 127.
    ///
    /// The result can lie far outside the keyboard, and is not finite where the pitch is too
    /// large for an `f64`.
    #[must_use]
    pub fn pitch(&self, temperament: &Temperament, key: u8) -> Option<Semitones> {
        if key > LAST_KEY || key < self.first || key > self.last {
            return None;
        }
        let interval = self.above_middle(temperament, key)?
            - self.above_middle(temperament, self.reference_key)?;
        // `from_a440` is `Some`: every constructor checks the reference.
        let reference = Semitones::new(69.0) + from_a440(self.reference)?;
        Some(reference + interval.to_semitones())
    }

    /// The degree `key` plays and how many repeats of the pattern it is from the middle key.
    fn place(&self, key: u8) -> Option<(i32, i32)> {
        let offset = i32::from(key) - i32::from(self.middle);
        let Some(pattern) = &self.pattern else {
            return Some((offset, 0));
        };
        let size = i64::from(pattern.size);
        let index = usize::try_from(i64::from(offset).rem_euclid(size)).ok()?;
        let degree = pattern.degrees.get(index).copied().flatten()?;
        // At most `|offset|`, which is at most 127.
        let repeats = i64::from(offset).div_euclid(size) as i32;
        Some((degree, repeats))
    }

    /// The pitch of `key` in cents above degree 0 at the middle key.
    fn above_middle(&self, temperament: &Temperament, key: u8) -> Option<Cents> {
        let (degree, repeats) = self.place(key)?;
        let octave = self
            .pattern
            .as_ref()
            .map_or(0, |pattern| pattern.formal_octave);
        Some(temperament.cents(degree) + temperament.cents(octave) * f64::from(repeats))
    }
}

/// A [`KeyMapping`] as a document holds it: read back through the constructors.
#[cfg(feature = "serde")]
#[derive(serde::Serialize, serde::Deserialize)]
struct Stored {
    first: u8,
    last: u8,
    middle: u8,
    reference_key: u8,
    reference: PositiveHz,
    pattern: Option<Pattern>,
}

#[cfg(feature = "serde")]
impl TryFrom<Stored> for KeyMapping {
    type Error = KeyMappingError;

    fn try_from(stored: Stored) -> Result<Self, Self::Error> {
        let mapping = Self::linear(stored.middle, stored.reference_key, stored.reference)?
            .with_range(stored.first, stored.last)?;
        match stored.pattern {
            None => Ok(mapping),
            Some(pattern) => {
                mapping.with_pattern(pattern.size, pattern.degrees, pattern.formal_octave)
            }
        }
    }
}

#[cfg(feature = "serde")]
impl From<KeyMapping> for Stored {
    fn from(mapping: KeyMapping) -> Self {
        Self {
            first: mapping.first,
            last: mapping.last,
            middle: mapping.middle,
            reference_key: mapping.reference_key,
            reference: mapping.reference,
            pattern: mapping.pattern,
        }
    }
}

#[cfg(test)]
mod tests;
