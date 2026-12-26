use alloc::format;
use alloc::string::String;
use tutti_units::{Cents, FrequencyRatio, Hz, Semitones};

/// One of the twelve pitch classes of the octave: C, C sharp, D and so on, whatever the octave.
///
/// Classes are ordered from C and named with sharps; [`flat_name`](Self::flat_name) gives the
/// flat spelling.
///
/// # Examples
///
/// ```
/// use tutti_music::PitchClass;
///
/// assert_eq!(PitchClass::CSharp.sharp_name(), "C#");
/// assert_eq!(PitchClass::CSharp.flat_name(), "Db");
/// assert_eq!(PitchClass::from_semitones_above_c(14), PitchClass::D);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum PitchClass {
    /// C, the start of each octave.
    C,
    /// C sharp, enharmonically D flat.
    CSharp,
    /// D.
    D,
    /// D sharp, enharmonically E flat.
    DSharp,
    /// E.
    E,
    /// F.
    F,
    /// F sharp, enharmonically G flat.
    FSharp,
    /// G.
    G,
    /// G sharp, enharmonically A flat.
    GSharp,
    /// A. A4 is the 440 Hz tuning reference.
    A,
    /// A sharp, enharmonically B flat.
    ASharp,
    /// B.
    B,
}

impl PitchClass {
    /// All twelve classes, in ascending order from C.
    pub const ALL: [PitchClass; 12] = [
        Self::C,
        Self::CSharp,
        Self::D,
        Self::DSharp,
        Self::E,
        Self::F,
        Self::FSharp,
        Self::G,
        Self::GSharp,
        Self::A,
        Self::ASharp,
        Self::B,
    ];

    /// Returns the number of *semitones* (piano keys) above C, from 0 to 11.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::PitchClass;
    ///
    /// assert_eq!(PitchClass::C.semitones_above_c(), 0);
    /// assert_eq!(PitchClass::A.semitones_above_c(), 9);
    /// ```
    #[inline]
    #[must_use]
    pub const fn semitones_above_c(self) -> u8 {
        self as u8
    }

    /// Returns the name `semitones` above C, counting round again every 12.
    ///
    /// The example on [`PitchClass`](Self#examples) shows 14 giving D.
    #[inline]
    #[must_use]
    pub const fn from_semitones_above_c(semitones: u8) -> Self {
        Self::ALL[(semitones % 12) as usize]
    }

    /// Returns the name with sharps: `C`, `C#`, `D` and so on.
    ///
    /// [`PitchClass`](Self#examples) shows it beside [`flat_name`](Self::flat_name).
    #[inline]
    #[must_use]
    pub const fn sharp_name(self) -> &'static str {
        match self {
            Self::C => "C",
            Self::CSharp => "C#",
            Self::D => "D",
            Self::DSharp => "D#",
            Self::E => "E",
            Self::F => "F",
            Self::FSharp => "F#",
            Self::G => "G",
            Self::GSharp => "G#",
            Self::A => "A",
            Self::ASharp => "A#",
            Self::B => "B",
        }
    }

    /// Returns the name with flats: `C`, `Db`, `D` and so on.
    ///
    /// These are the same pitches, spelled another way.
    ///
    /// See [`PitchClass`](Self#examples) for an example.
    #[inline]
    #[must_use]
    pub const fn flat_name(self) -> &'static str {
        match self {
            Self::C => "C",
            Self::CSharp => "Db",
            Self::D => "D",
            Self::DSharp => "Eb",
            Self::E => "E",
            Self::F => "F",
            Self::FSharp => "Gb",
            Self::G => "G",
            Self::GSharp => "Ab",
            Self::A => "A",
            Self::ASharp => "Bb",
            Self::B => "B",
        }
    }

    /// Returns `true` for a name written with a sharp or flat: a black key on a piano.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::PitchClass;
    ///
    /// assert!(PitchClass::CSharp.is_accidental());
    /// assert!(!PitchClass::C.is_accidental());
    /// ```
    #[inline]
    #[must_use]
    pub const fn is_accidental(self) -> bool {
        matches!(
            self,
            Self::CSharp | Self::DSharp | Self::FSharp | Self::GSharp | Self::ASharp
        )
    }
}

impl core::fmt::Display for PitchClass {
    /// The sharp spelling, as [`sharp_name`](Self::sharp_name).
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.sharp_name())
    }
}

/// A note: a pitch class in a numbered octave, such as C#4.
///
/// Octaves use scientific pitch notation, where middle C is C4 and A4 is 440 Hz. A note can
/// name A9 or A-2, which have no MIDI note number, so no MIDI range limits it; a MIDI note
/// number is not part of this type.
///
/// Notes compare by pitch: a lower octave is less, then a lower pitch class.
///
/// # Examples
///
/// ```
/// use tutti_units::{Hz, Semitones};
/// use tutti_music::{Note, PitchClass};
///
/// let a4 = Note::A4;
/// assert_eq!(a4.frequency(), Hz::new(440.0));
///
/// let c_sharp_5 = a4.transpose(Semitones::new(4.0)).unwrap();
/// assert_eq!(c_sharp_5.class(), PitchClass::CSharp);
/// assert_eq!(c_sharp_5.flat_label(), "Db5");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Note {
    class: PitchClass,
    octave: i8,
}

// Notes are ordered by octave, then by class. The fields are stored (and serialized) as
// `(class, octave)`, so the order is written by hand and does not follow them.
impl PartialOrd for Note {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Note {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        (self.octave, self.class).cmp(&(other.octave, other.class))
    }
}

impl Note {
    /// The frequency of concert A (A4): 440 Hz.
    pub const A4_HZ: Hz = Hz::new(440.0);

    /// Concert A, 440 Hz.
    pub const A4: Note = Note {
        class: PitchClass::A,
        octave: 4,
    };

    /// Middle C.
    pub const C4: Note = Note {
        class: PitchClass::C,
        octave: 4,
    };

    /// Creates a note from its name and octave.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::{Note, PitchClass};
    ///
    /// assert_eq!(Note::new(PitchClass::C, 4), Note::C4);
    /// assert_eq!(Note::A4.class(), PitchClass::A);
    /// assert_eq!(Note::A4.octave(), 4);
    /// // A lower octave is a lower note, whatever the name.
    /// assert!(Note::new(PitchClass::B, 3) < Note::C4);
    /// ```
    #[inline]
    #[must_use]
    pub const fn new(class: PitchClass, octave: i8) -> Self {
        Self { class, octave }
    }

    /// Returns the pitch class, discarding the octave.
    ///
    /// See [`new`](Self::new#examples) for an example.
    #[inline]
    #[must_use]
    pub const fn class(self) -> PitchClass {
        self.class
    }

    /// Returns the octave in scientific pitch notation, where middle C is 4.
    ///
    /// See [`new`](Self::new#examples) for an example.
    #[inline]
    #[must_use]
    pub const fn octave(self) -> i8 {
        self.octave
    }

    /// Returns the number of semitones above C0, negative for a note below it.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::Note;
    ///
    /// assert_eq!(Note::A4.semitones_above_c0(), 57);
    /// ```
    #[inline]
    #[must_use]
    pub const fn semitones_above_c0(self) -> i32 {
        self.octave as i32 * 12 + self.class.semitones_above_c() as i32
    }

    /// Returns the note `semitones` above C0 (below it when negative), or `None` if its octave
    /// does not fit an `i8`: `semitones` outside `-1536..=1535`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::{Note, PitchClass};
    ///
    /// assert_eq!(Note::from_semitones_above_c0(57), Some(Note::A4));
    /// assert_eq!(Note::from_semitones_above_c0(-1), Some(Note::new(PitchClass::B, -1)));
    /// assert_eq!(Note::from_semitones_above_c0(1536), None);
    /// ```
    #[inline]
    #[must_use]
    pub fn from_semitones_above_c0(semitones: i32) -> Option<Self> {
        // `rem_euclid`, not `%`: a negative index must wrap into the octave
        // below rather than reflecting to a negative pitch class.
        Some(Self {
            class: PitchClass::from_semitones_above_c(semitones.rem_euclid(12) as u8),
            octave: i8::try_from(semitones.div_euclid(12)).ok()?,
        })
    }

    /// Returns the interval from `self` up to `other`, negative when `other` is lower.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::Note;
    /// use tutti_units::Semitones;
    ///
    /// assert_eq!(Note::C4.interval_to(Note::A4), Semitones::new(9.0));
    /// ```
    #[inline]
    #[must_use]
    pub fn interval_to(self, other: Note) -> Semitones {
        Semitones::new(f64::from(
            other.semitones_above_c0() - self.semitones_above_c0(),
        ))
    }

    /// Returns the note `by` semitones away.
    ///
    /// A fraction of a semitone is cut off toward zero, since no note lies between two piano keys. To
    /// go there, take the [`frequency`](Self::frequency) and change it.
    ///
    /// Returns `None` if `by` is NaN, or if the new octave does not fit an `i8`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::{Note, PitchClass};
    /// use tutti_units::Semitones;
    ///
    /// // Twelve semitones are an octave.
    /// let a5 = Note::A4.transpose(Semitones::new(12.0));
    /// assert_eq!(a5, Some(Note::new(PitchClass::A, 5)));
    /// assert_eq!(Note::A4.transpose(Semitones::new(-0.9)), Some(Note::A4));
    /// assert_eq!(Note::A4.transpose(Semitones::new(f64::NAN)), None);
    /// ```
    #[inline]
    #[must_use]
    pub fn transpose(self, by: Semitones) -> Option<Self> {
        if by.get().is_nan() {
            return None;
        }
        // `as` saturates an out-of-range or infinite value, which the octave check then refuses.
        Self::from_semitones_above_c0(self.semitones_above_c0().saturating_add(by.get() as i32))
    }

    /// Returns the frequency in twelve-tone equal temperament with A4 at 440 Hz. Other
    /// temperaments (just intonation, meantone) are not covered.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::Note;
    /// use tutti_units::Hz;
    ///
    /// assert_eq!(Note::A4.frequency(), Hz::new(440.0));
    /// ```
    #[inline]
    #[must_use]
    pub fn frequency(self) -> Hz {
        let steps = f64::from(self.semitones_above_c0() - Self::A4.semitones_above_c0());
        Self::A4_HZ * Semitones::new(steps).to_pitch_ratio()
    }

    /// Returns the nearest note to `freq`, and how far off it is.
    ///
    /// The offset is signed and from -50 to +50 cents: past that, a different note is nearer.
    /// Returns `None` for a frequency that is not finite and above zero.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::Note;
    /// use tutti_units::Hz;
    ///
    /// let (note, _offset) = Note::nearest_to(Hz::new(441.0)).unwrap();
    /// assert_eq!(note, Note::A4);
    /// assert!(Note::nearest_to(Hz::new(0.0)).is_none());
    /// ```
    pub fn nearest_to(freq: Hz) -> Option<(Self, Cents)> {
        // The inverse of `frequency`'s `Semitones::to_pitch_ratio`. A frequency whose ratio is
        // not a `FrequencyRatio` has no nearest note.
        let ratio = FrequencyRatio::new(freq.get() / Self::A4_HZ.get())?;
        let steps = Semitones::from_pitch_ratio(ratio);
        let nearest = libm::round(steps.get());
        let note = Self::from_semitones_above_c0(
            Self::A4.semitones_above_c0().saturating_add(nearest as i32),
        )?;
        Some((note, Semitones::new(steps.get() - nearest).to_cents()))
    }

    /// Returns the note written with flats, such as `A4` or `Db5`.
    ///
    /// [`Note`](Self#examples) shows it.
    #[must_use]
    pub fn flat_label(self) -> String {
        format!("{}{}", self.class.flat_name(), self.octave)
    }
}

impl core::fmt::Display for Note {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}{}", self.class, self.octave)
    }
}

#[cfg(test)]
mod tests;
