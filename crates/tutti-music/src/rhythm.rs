use tutti_units::{BeatDuration, Unit};
#[cfg(doc)]
use {
    crate::{BarPosition, TimeSignature},
    tutti_units::Beat,
};

/// The number of notated beats in a bar: the top number of a time signature, from 1 to 64.
///
/// It is also the position of a beat within a bar, counted from 1
/// ([`BarPosition::beat_in_bar`]). [`new`](Self::new) returns `None` outside 1 to 64.
///
/// # Examples
///
/// ```
/// use tutti_music::BeatsPerBar;
///
/// assert_eq!(BeatsPerBar::new(0), None);
/// assert_eq!(BeatsPerBar::new(7).unwrap().get(), 7);
/// assert_eq!(BeatsPerBar::new(65), None);
/// ```
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Unit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(min = 1, max = 64))]
pub struct BeatsPerBar(u32);

impl BeatsPerBar {
    /// The nearest legal count: `0` becomes 1 and anything above [`BeatsPerBar::MAX`] becomes
    /// that. For a value computed to be in range, where a wrong beat is better than a panic.
    #[inline]
    pub(crate) const fn clamped(beats: u32) -> Self {
        Self(if beats == 0 {
            1
        } else if beats > Self::MAX.0 {
            Self::MAX.0
        } else {
            beats
        })
    }
}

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

/// The bottom number of a time signature: the note that counts as one beat (4 for a quarter
/// note, 8 for an eighth).
///
/// It must be a power of two from 1 to 64; [`new`](Self::new) returns `None` otherwise.
///
/// # Examples
///
/// ```
/// use tutti_music::NoteValue;
///
/// assert_eq!(NoteValue::new(8), Some(NoteValue::EIGHTH));
/// assert_eq!(NoteValue::new(5), None);
/// assert_eq!(NoteValue::EIGHTH.to_smf_exponent(), 3);
/// ```
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Unit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(
    what = "a power of two from 1 to 64",
    valid = |raw| raw.is_power_of_two() && raw <= MAX_NOTE_VALUE
))]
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

    /// Returns this note value as the exponent a Standard MIDI File stores: `3` means an eighth
    /// note (2^3 = 8), not `8`.
    #[inline]
    #[must_use]
    pub const fn to_smf_exponent(self) -> u8 {
        self.0.trailing_zeros() as u8
    }

    /// Returns the note value for a Standard MIDI File denominator exponent (`3` is an eighth),
    /// or `None` if the exponent is above `6` (a sixty-fourth).
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::NoteValue;
    ///
    /// assert_eq!(NoteValue::from_smf_exponent(3), Some(NoteValue::EIGHTH));
    /// assert_eq!(NoteValue::from_smf_exponent(7), None);
    /// ```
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

// Conversions to the integer widths plugin formats use (CLAP takes `u16`, VST2 and VST3 take
// `i32`). Every value is at most 64, so each width holds it. A number read from a foreign
// source goes the other way through `TryFrom<u32>`, which checks it.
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

signature_conversions!(u16, i32);

/// How a note value is lengthened or shortened: not at all, by a dot, or as a triplet.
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
/// [`NoteModifier`], such as a dotted eighth. A tempo-synced delay names its delay time this way.
///
/// Every combination is a duration a score can write, so none is refused. A quarter note is
/// one beat ([`QUARTER`](Self::QUARTER)); the length in beats of any other is
/// [`to_beat_duration`](Self::to_beat_duration).
///
/// # Examples
///
/// ```
/// use tutti_music::{NoteDuration, NoteValue};
/// use tutti_units::{BeatDuration, Unit};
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

/// A quarter note, one beat.
impl Default for NoteDuration {
    #[inline]
    fn default() -> Self {
        Self::QUARTER
    }
}

/// Formats the duration as a fraction of a whole note with its modifier: `1/4`, `1/8.` for a
/// dotted eighth and `1/4T` for a quarter-note triplet.
impl core::fmt::Display for NoteDuration {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "1/{}", self.value)?;
        match self.modifier {
            NoteModifier::Plain => Ok(()),
            NoteModifier::Dotted => f.write_str("."),
            NoteModifier::Triplet => f.write_str("T"),
        }
    }
}

impl NoteDuration {
    /// A quarter note, one beat.
    pub const QUARTER: Self = Self::new(NoteValue::QUARTER);

    /// Creates the duration of the note `value` as written ([`NoteModifier::Plain`]).
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::{NoteDuration, NoteValue};
    /// use tutti_units::BeatDuration;
    ///
    /// let half = NoteDuration::new(NoteValue::HALF);
    /// assert_eq!(half.to_beat_duration(), BeatDuration::new(2.0));
    /// ```
    #[inline]
    #[must_use]
    pub const fn new(value: NoteValue) -> Self {
        Self {
            value,
            modifier: NoteModifier::Plain,
        }
    }

    /// Returns this duration dotted: one and a half times as long. A note has one modifier, so
    /// this replaces a [`triplet`](Self::triplet).
    #[inline]
    #[must_use]
    pub const fn dotted(mut self) -> Self {
        self.modifier = NoteModifier::Dotted;
        self
    }

    /// Returns this duration as a triplet: two thirds as long. A note has one modifier, so this
    /// replaces a [`dotted`](Self::dotted).
    #[inline]
    #[must_use]
    pub const fn triplet(mut self) -> Self {
        self.modifier = NoteModifier::Triplet;
        self
    }

    /// Returns the note value as written.
    #[inline]
    #[must_use]
    pub const fn value(self) -> NoteValue {
        self.value
    }

    /// Returns how the note value is modified.
    #[inline]
    #[must_use]
    pub const fn modifier(self) -> NoteModifier {
        self.modifier
    }

    /// Returns this duration in beats, a quarter note being one: `4 / value`, times 3/2 for a
    /// dot and 2/3 for a triplet. A whole note is 4 beats and a plain sixty-fourth 1/16.
    ///
    /// The result is the correctly rounded fraction: a quarter-note triplet is exactly
    /// `2.0 / 3.0`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::{NoteDuration, NoteValue};
    /// use tutti_units::BeatDuration;
    ///
    /// let triplet = NoteDuration::new(NoteValue::QUARTER).triplet();
    /// assert_eq!(triplet.to_beat_duration(), BeatDuration::new(2.0 / 3.0));
    /// ```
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

impl From<NoteValue> for NoteDuration {
    /// The note value, unmodified.
    #[inline]
    fn from(value: NoteValue) -> Self {
        Self::new(value)
    }
}

#[cfg(test)]
mod tests;
