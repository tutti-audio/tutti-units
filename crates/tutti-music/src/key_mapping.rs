//! Which key of a keyboard plays which step of a tuning, and at what frequency.

use crate::{Note, Temperament};
use alloc::vec::Vec;
use tutti_units::{Cents, FrequencyRatio, PositiveHz, Semitones};

/// The highest MIDI note number.
const LAST_KEY: u8 = 127;

/// [`Note::A4_HZ`] as the reference of the default mapping.
const A440: PositiveHz = PositiveHz::new(Note::A4_HZ.get()).unwrap();

/// The reason a [`KeyMapping`] was refused.
#[derive(Clone, Copy, Debug, PartialEq, thiserror::Error)]
#[non_exhaustive]
pub enum KeyMappingError {
    /// A key is not a MIDI note number, 0 to 127.
    #[error("{key} is not a key: keys are 0 to 127")]
    Key {
        /// The number given.
        key: u8,
    },
    /// The first tuned key is above the last.
    #[error("the first tuned key {first} is above the last {last}")]
    Range {
        /// The first key.
        first: u8,
        /// The last key.
        last: u8,
    },
    /// The reference frequency is so far from 440 Hz that the interval is not an `f64`.
    #[error("the reference frequency {} Hz has no interval from 440 Hz", .reference.get())]
    Reference {
        /// The frequency given.
        reference: PositiveHz,
    },
    /// A pattern of zero keys. For one step on each key, use [`KeyMapping::linear`].
    #[error("a key pattern needs at least one key")]
    EmptyPattern,
    /// A pattern lists more steps than it has keys.
    #[error("{count} degrees do not fit a pattern of {size} keys")]
    TooManyDegrees {
        /// The number of keys in the pattern.
        size: u32,
        /// The number of steps given.
        count: usize,
    },
    /// The reference key plays no step, so the reference frequency tunes nothing.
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

/// Which step of a [`Temperament`] each key of a keyboard plays.
///
/// A MIDI keyboard numbers its keys from 0 to 127, and middle C is 60. A mapping also gives one
/// key its frequency. It holds what a Scala keyboard mapping file (`.kbm`) says.
///
/// Two keys and a frequency set it up:
///
/// - the *middle key*, which plays the first entry of the mapping;
/// - the *reference key*, which sounds at the *reference frequency*. Every other key sounds at its
///   interval from that.
///
/// A [`linear`](Self::linear) mapping gives each key the next step. One made
/// [`with_pattern`](Self::with_pattern) repeats a list of steps every few keys.
///
/// # Examples
///
/// The default puts step 0 on middle C and A4 (key 69) at 440 Hz. With twelve equal steps each key
/// is its own number of semitones:
///
/// ```
/// use tutti_music::{KeyMapping, Temperament};
/// use tutti_units::{Cents, Semitones};
///
/// let equal = Temperament::equal(12, Cents::new(1200.0)).unwrap();
/// let a440 = KeyMapping::default();
/// assert_eq!(a440.pitch(&equal, 69), Some(Semitones::new(69.0)));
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
    /// Returns the linear mapping with step 0 on middle C (note 60) and A4 (note 69) at 440 Hz.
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
    /// Creates a mapping that gives each key the next step, with step 0 on `middle`.
    ///
    /// `reference_key` sounds at `reference`, and all 128 keys are tuned.
    ///
    /// # Errors
    ///
    /// - [`KeyMappingError::Key`] if a key is above 127.
    /// - [`KeyMappingError::Reference`] if `reference` has no interval from 440 Hz that is an
    ///   `f64`.
    ///
    /// # Examples
    ///
    /// Tuning A4 to 432 Hz lowers it by about a third of a semitone. Key 128 does not exist:
    ///
    /// ```
    /// use tutti_music::{KeyMapping, KeyMappingError, Temperament};
    /// use tutti_units::{Cents, PositiveHz};
    ///
    /// let equal = Temperament::equal(12, Cents::new(1200.0)).unwrap();
    /// let hz = PositiveHz::new(432.0).unwrap();
    /// let a432 = KeyMapping::linear(60, 69, hz).unwrap();
    /// assert!((a432.pitch(&equal, 69).unwrap().get() - 68.682).abs() < 1e-3);
    ///
    /// assert_eq!(KeyMapping::linear(128, 69, hz), Err(KeyMappingError::Key { key: 128 }));
    /// ```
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

    /// Returns this mapping with a pattern of `size` keys that repeats.
    ///
    /// `degrees` gives the step of each key from the middle key up. `None` leaves a key silent, and
    /// so do keys past the end of the list. A step may be any number, and several keys may play it.
    ///
    /// The pattern repeats every `size` keys, also below the middle key. Each repeat is higher by
    /// the pitch of step `formal_octave`, the step that counts as an octave.
    ///
    /// # Errors
    ///
    /// - [`KeyMappingError::EmptyPattern`] if `size` is 0.
    /// - [`KeyMappingError::TooManyDegrees`] if the list is longer than `size`.
    /// - [`KeyMappingError::ReferenceUnmapped`] if the reference key plays no step.
    ///
    /// # Examples
    ///
    /// A seven-step scale on the white keys leaves the black keys silent:
    ///
    /// ```
    /// use tutti_music::{KeyMapping, Temperament};
    /// use tutti_units::Cents;
    ///
    /// let white = [Some(0), None, Some(1), None, Some(2), Some(3), None,
    ///              Some(4), None, Some(5), None, Some(6)];
    /// let seven = Temperament::equal(7, Cents::new(1200.0)).unwrap();
    /// let mapping = KeyMapping::default().with_pattern(12, white, 7).unwrap();
    /// assert_eq!(mapping.pitch(&seven, 61), None);
    /// assert!(mapping.pitch(&seven, 62).is_some());
    /// ```
    ///
    /// The reference key, A, must be among those that play:
    ///
    /// ```
    /// use tutti_music::{KeyMapping, KeyMappingError};
    ///
    /// assert_eq!(
    ///     KeyMapping::default().with_pattern(12, [Some(0)], 7),
    ///     Err(KeyMappingError::ReferenceUnmapped { key: 69 }),
    /// );
    /// ```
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

    /// Returns this mapping with only the keys `first` to `last` tuned, both included.
    ///
    /// The middle and reference keys may lie outside them.
    ///
    /// # Errors
    ///
    /// - [`KeyMappingError::Key`] if a key is above 127.
    /// - [`KeyMappingError::Range`] if `first` is above `last`.
    ///
    /// # Examples
    ///
    /// Tuning only the 88 keys of a piano, 21 to 108:
    ///
    /// ```
    /// use tutti_music::{KeyMapping, KeyMappingError, Temperament};
    ///
    /// let piano = KeyMapping::default().with_range(21, 108).unwrap();
    /// assert!(piano.pitch(&Temperament::just(), 20).is_none());
    /// assert!(piano.pitch(&Temperament::just(), 21).is_some());
    ///
    /// assert_eq!(
    ///     KeyMapping::default().with_range(108, 21),
    ///     Err(KeyMappingError::Range { first: 108, last: 21 }),
    /// );
    /// ```
    pub fn with_range(mut self, first: u8, last: u8) -> Result<Self, KeyMappingError> {
        (self.first, self.last) = (checked(first)?, checked(last)?);
        if first > last {
            return Err(KeyMappingError::Range { first, last });
        }
        Ok(self)
    }

    /// Returns the pitch `key` plays in `temperament`, in semitones.
    ///
    /// The count starts at MIDI note 0, so A4 (note 69) at 440 Hz is 69. The MIDI Tuning Standard
    /// names pitches the same way.
    ///
    /// Returns `None` for a key outside the tuned range, a silent key, or a number above 127. The
    /// result can lie far off the keyboard, and is not finite if it is too large for an `f64`.
    ///
    /// # Examples
    ///
    /// In just intonation, the E above middle C (key 64) is flatter than on a piano:
    ///
    /// ```
    /// use tutti_music::{KeyMapping, Temperament};
    ///
    /// let mapping = KeyMapping::linear(60, 60, tutti_units::PositiveHz::new(440.0).unwrap()).unwrap();
    /// let just = Temperament::just();
    /// let third = mapping.pitch(&just, 64).unwrap().get() - mapping.pitch(&just, 60).unwrap().get();
    /// assert!((third - 3.863_14).abs() < 1e-4);
    /// assert_eq!(mapping.pitch(&just, 200), None);
    /// ```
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
