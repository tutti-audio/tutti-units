//! Rhythm: the halves of a time signature, [`BeatsPerBar`] and [`NoteValue`], and
//! [`NoteDuration`], how long a written note lasts as a note value with a
//! [`NoteModifier`].

use tutti_units::BeatDuration;
#[cfg(doc)]
use {
    crate::{BarPosition, TimeSignature},
    tutti_units::Beat,
};

/// How many notated beats are in a bar — the upper number of a time signature.
///
/// A separate type from [`NoteValue`] because the two are trivially transposable
/// and the compiler should catch it: `TimeSignature::from_numbers(4, 8)` and `from_numbers(8, 4)`
/// are both plausible-looking and only one is what you meant.
///
/// Also serves as the 1-based ordinal of a beat *within* a bar
/// ([`BarPosition::beat_in_bar`]) — the same `1..=MAX` domain, so comparing a position's
/// beat against its signature's count is type-checked.
///
/// The raw is the count itself: `new`, `clamped`, `TryFrom<u32>` and serde
/// all take a `u32` in `1..=`[`BeatsPerBar::MAX`].
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "u32", into = "u32"))]
pub struct BeatsPerBar(u32);

const MAX_BEATS_PER_BAR: u32 = 64;

impl BeatsPerBar {
    /// The largest numerator a signature may name: 64.
    ///
    /// Bounded because a ruler and a metronome both loop over the beats in a
    /// bar; an absurd numerator from a malformed document is refused, not looped
    /// over.
    pub const MAX: Self = Self(MAX_BEATS_PER_BAR);

    /// A numerator, if it is in `1..=`[`BeatsPerBar::MAX`].
    ///
    /// Zero would make [`TimeSignature::bar_length`] zero and every downstream
    /// `bar_at` divide by it.
    #[inline]
    #[must_use]
    pub const fn new(beats: u32) -> Option<Self> {
        if beats == 0 || beats > MAX_BEATS_PER_BAR {
            None
        } else {
            Some(Self(beats))
        }
    }

    /// The nearest legal numerator: `0` becomes 1 and anything above
    /// [`BeatsPerBar::MAX`] becomes that.
    ///
    /// For a value computed to be in range (the beat index within a bar) where
    /// a panic in real-time code is worse than a wrong beat. A document or
    /// ABI value that should be refused goes through [`new`](Self::new).
    #[inline]
    pub(crate) const fn clamped(beats: u32) -> Self {
        Self(if beats == 0 {
            1
        } else if beats > MAX_BEATS_PER_BAR {
            MAX_BEATS_PER_BAR
        } else {
            beats
        })
    }

    /// Returns the numerator, in `1..=64`.
    #[inline]
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }
}

impl TryFrom<u32> for BeatsPerBar {
    type Error = TryFromBeatsPerBarError;

    #[inline]
    fn try_from(beats: u32) -> Result<Self, TryFromBeatsPerBarError> {
        Self::new(beats).ok_or(TryFromBeatsPerBarError(beats))
    }
}

/// A numerator outside `1..=`[`BeatsPerBar::MAX`] (see [`BeatsPerBar::new`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("beats per bar must be in 1..={}, got {}", MAX_BEATS_PER_BAR, .0)]
pub struct TryFromBeatsPerBarError(pub u32);

impl Default for BeatsPerBar {
    fn default() -> Self {
        Self(4)
    }
}

impl core::fmt::Display for BeatsPerBar {
    #[inline]
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Display::fmt(&self.0, f)
    }
}

/// Which note value gets the beat, named by its denominator — the lower number of
/// a time signature. `NoteValue::EIGHTH` is 8.
///
/// Always a power of two from 1 to 64, enforced on construction: `x/5` is not a
/// time signature, and a non-power-of-two here would break the
/// [SMF exponent](Self::to_smf_exponent) round trip.
///
/// The raw is the denominator itself: `new`, `TryFrom<u32>` and
/// serde all take a `u32`. Only the [SMF exponent](Self::to_smf_exponent) is a
/// different raw, and it has its own constructor.
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "u32", into = "u32"))]
pub struct NoteValue(u32);

const MAX_NOTE_VALUE: u32 = 64;

impl NoteValue {
    /// The smallest denominator a signature may name: 1, a whole note.
    pub const MIN: Self = Self::WHOLE;
    /// The largest denominator a signature may name: 64, a sixty-fourth note.
    pub const MAX: Self = Self(MAX_NOTE_VALUE);

    /// A whole note — `x/1`.
    pub const WHOLE: Self = Self(1);
    /// A half note — `x/2`.
    pub const HALF: Self = Self(2);
    /// A quarter note — `x/4`. The unit [`Beat`] is measured in.
    pub const QUARTER: Self = Self(4);
    /// An eighth note — `x/8`.
    pub const EIGHTH: Self = Self(8);
    /// A sixteenth note — `x/16`.
    pub const SIXTEENTH: Self = Self(16);

    /// A denominator, if it is a power of two in
    /// [`NoteValue::MIN`]`..=`[`NoteValue::MAX`].
    #[inline]
    #[must_use]
    pub const fn new(value: u32) -> Option<Self> {
        if value.is_power_of_two() && value <= MAX_NOTE_VALUE {
            Some(Self(value))
        } else {
            None
        }
    }

    /// Returns the denominator as written — `8` for 7/8. Always a power of two.
    #[inline]
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }

    /// Returns this note value as a Standard MIDI File denominator exponent —
    /// SMF stores `3` to mean an eighth note, not `8`.
    #[inline]
    #[must_use]
    pub const fn to_smf_exponent(self) -> u8 {
        self.0.trailing_zeros() as u8
    }

    /// Converts a Standard MIDI File denominator exponent (`3` is an eighth),
    /// if it is at most `6`, a sixty-fourth. A corrupt file's `7` or `200` is
    /// refused.
    #[inline]
    #[must_use]
    pub const fn from_smf_exponent(exponent: u8) -> Option<Self> {
        if exponent > MAX_NOTE_VALUE.trailing_zeros() as u8 {
            None
        } else {
            Some(Self(1 << exponent))
        }
    }
}

impl TryFrom<u32> for NoteValue {
    type Error = TryFromNoteValueError;

    #[inline]
    fn try_from(value: u32) -> Result<Self, TryFromNoteValueError> {
        Self::new(value).ok_or(TryFromNoteValueError(value))
    }
}

/// A denominator that is not a power of two in `1..=`[`NoteValue::MAX`] (see
/// [`NoteValue::new`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("a note value is a power of two from 1 to {}, got {}", MAX_NOTE_VALUE, .0)]
pub struct TryFromNoteValueError(pub u32);

impl Default for NoteValue {
    fn default() -> Self {
        Self::QUARTER
    }
}

impl core::fmt::Display for NoteValue {
    #[inline]
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Display::fmt(&self.0, f)
    }
}

/// Integer conversions out of the two halves.
///
/// The formats each want a different width: CLAP takes `u16`, VST2 and
/// VST3 take `i32`. Every value is at most 64, so each width holds it, and the
/// conversion lives beside the type rather than being spelled (and mis-cast) at
/// each boundary. `u32` is the raw itself, which serde reads. There is no
/// conversion the other way: a foreign number is checked through `TryFrom<u32>`.
macro_rules! signature_conversions {
    ($($t:ty),*) => {$(
        impl From<BeatsPerBar> for $t {
            #[inline]
            fn from(b: BeatsPerBar) -> Self {
                b.0 as $t
            }
        }
        impl From<NoteValue> for $t {
            #[inline]
            fn from(v: NoteValue) -> Self {
                v.0 as $t
            }
        }
    )*};
}

signature_conversions!(u16, u32, i32);

/// What a note value is lengthened or shortened by.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum NoteModifier {
    /// The note value as written.
    #[default]
    Plain,
    /// A dot: one and a half times the note value (3/2).
    Dotted,
    /// Three in the time of two: two thirds of the note value (2/3).
    Triplet,
}

/// The duration of a written note: a [`NoteValue`] (whole to sixty-fourth) with a
/// [`NoteModifier`], as a tempo-synced delay or LFO names its time.
///
/// Every pair is a duration a score can write, so no value is refused: a third of a
/// beat is a triplet eighth, and a fraction a note cannot be (1/5 of a whole note, a
/// quintuplet) is not a `NoteDuration`. A quarter note is one beat
/// ([`QUARTER`](Self::QUARTER)); the beats of any other are
/// [`to_beat_duration`](Self::to_beat_duration).
///
/// ```
/// use tutti_music::{NoteDuration, NoteValue};
/// use tutti_units::BeatDuration;
///
/// let dotted_eighth = NoteDuration::new(NoteValue::EIGHTH).dotted();
/// assert_eq!(dotted_eighth.to_beat_duration(), BeatDuration::new(0.75));
/// ```
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct NoteDuration {
    value: NoteValue,
    modifier: NoteModifier,
}

impl NoteDuration {
    /// A quarter note, one beat.
    pub const QUARTER: Self = Self::new(NoteValue::QUARTER);

    /// The note `value` as written ([`NoteModifier::Plain`]).
    #[inline]
    #[must_use]
    pub const fn new(value: NoteValue) -> Self {
        Self {
            value,
            modifier: NoteModifier::Plain,
        }
    }

    /// This note value dotted: one and a half times as long. A note has one
    /// modifier, so this replaces a [`triplet`](Self::triplet).
    #[inline]
    #[must_use]
    pub const fn dotted(mut self) -> Self {
        self.modifier = NoteModifier::Dotted;
        self
    }

    /// This note value as a triplet: two thirds as long. A note has one
    /// modifier, so this replaces a [`dotted`](Self::dotted).
    #[inline]
    #[must_use]
    pub const fn triplet(mut self) -> Self {
        self.modifier = NoteModifier::Triplet;
        self
    }

    /// The note value as written.
    #[inline]
    #[must_use]
    pub const fn value(self) -> NoteValue {
        self.value
    }

    /// What the note value is modified by.
    #[inline]
    #[must_use]
    pub const fn modifier(self) -> NoteModifier {
        self.modifier
    }

    /// This duration in beats, a quarter note being one: `4 / value`, times 3/2 for a dot
    /// and 2/3 for a triplet. A whole note is 4 beats and a plain sixty-fourth 1/16.
    ///
    /// The beats are one division of exact integers, `4·num / (value·den)` for the
    /// modifier's ratio `num/den`, so each is the correctly rounded fraction: a quarter
    /// triplet is exactly `2.0 / 3.0` and a sixty-fourth triplet `1.0 / 24.0`.
    #[inline]
    #[must_use]
    pub fn to_beat_duration(self) -> BeatDuration {
        let (num, den) = match self.modifier {
            NoteModifier::Plain => (1, 1),
            NoteModifier::Dotted => (3, 2),
            NoteModifier::Triplet => (2, 3),
        };
        BeatDuration::new(f64::from(4 * num) / f64::from(self.value.get() * den))
    }
}

impl From<NoteDuration> for BeatDuration {
    /// The note's beats ([`NoteDuration::to_beat_duration`]).
    #[inline]
    fn from(note: NoteDuration) -> Self {
        note.to_beat_duration()
    }
}

impl From<NoteValue> for NoteDuration {
    /// The note value, unmodified.
    #[inline]
    fn from(value: NoteValue) -> Self {
        Self::new(value)
    }
}

#[cfg(test)]
mod tests;
