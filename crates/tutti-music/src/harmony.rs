use crate::{PitchClass, PitchClassSet};
use core::fmt;

/// A chord: a root, a bass note (the root, unless the chord is a slash chord such as C/E) and
/// the other pitch classes as offsets above the root.
///
/// The root is a [`PitchClass`], not a [`Note`](crate::Note): which octaves the chord is played
/// in is not stored. [`intervals`](Self::intervals) is relative to the root (see
/// [`PitchClassSet`]), so the same kind of chord over another root has the same `intervals`.
/// Any set over any root is a chord, so the fields are public; a chord has no name.
///
/// # Examples
///
/// ```
/// use tutti_music::{Chord, PitchClass};
///
/// let c_major = Chord::major(PitchClass::C);
/// assert_eq!(c_major.intervals.get(), 0x91);
/// assert_eq!(c_major.bass, PitchClass::C);
///
/// // D minor over F: a first inversion.
/// let d_minor_over_f = Chord::minor(PitchClass::D).over(PitchClass::F);
/// assert_eq!(d_minor_over_f.bass, PitchClass::F);
/// assert_eq!(
///     d_minor_over_f.tones().iter().collect::<Vec<_>>(),
///     [PitchClass::D, PitchClass::F, PitchClass::A],
/// );
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Chord {
    /// The root.
    pub root: PitchClass,
    /// The bass: the root in root position.
    pub bass: PitchClass,
    /// The pitch classes of the chord, as offsets above the root: bit 0 is the root itself.
    pub intervals: PitchClassSet,
}

impl Chord {
    /// The classes of a major triad above its root: root, major third, fifth.
    const MAJOR: PitchClassSet = PitchClassSet::masked(0b1001_0001);
    /// The classes of a minor triad above its root: root, minor third, fifth.
    const MINOR: PitchClassSet = PitchClassSet::masked(0b1000_1001);

    /// Returns the chord of `intervals` above `root`, with the root as its bass.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::{Chord, PitchClass, PitchClassSet};
    ///
    /// let power = PitchClassSet::new(0b1000_0001).unwrap(); // root and fifth
    /// let chord = Chord::new(PitchClass::E, power);
    /// assert_eq!(chord.bass, PitchClass::E);
    /// ```
    #[must_use]
    pub const fn new(root: PitchClass, intervals: PitchClassSet) -> Self {
        Self {
            root,
            bass: root,
            intervals,
        }
    }

    /// Returns this chord with another bass note, as in the slash chord on
    /// [`Chord`](Self#examples).
    #[must_use]
    pub const fn over(mut self, bass: PitchClass) -> Self {
        self.bass = bass;
        self
    }

    /// Returns the major chord on `root`: the root, 4 and 7 semitones up.
    ///
    /// # Examples
    ///
    /// Major and minor differ in the middle note:
    ///
    /// ```
    /// use tutti_music::{Chord, PitchClass};
    ///
    /// assert!(Chord::major(PitchClass::C).tones().contains(PitchClass::E));
    /// assert!(Chord::minor(PitchClass::C).tones().contains(PitchClass::DSharp)); // E flat
    /// ```
    #[must_use]
    pub const fn major(root: PitchClass) -> Self {
        Self::new(root, Self::MAJOR)
    }

    /// Returns the minor chord on `root`: the root, 3 and 7 semitones up.
    ///
    /// See [`major`](Self::major#examples) for the two side by side.
    #[must_use]
    pub const fn minor(root: PitchClass) -> Self {
        Self::new(root, Self::MINOR)
    }

    /// Returns the pitch classes of the chord, now counted from C instead of from the root:
    /// [`intervals`](Self::intervals) placed above the root.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::{Chord, PitchClass};
    ///
    /// let tones = Chord::major(PitchClass::G).tones();
    /// assert!(tones.contains(PitchClass::B));
    /// assert!(!tones.contains(PitchClass::A));
    /// ```
    #[must_use]
    pub const fn tones(self) -> PitchClassSet {
        self.intervals.above(self.root)
    }
}

/// A scale: a tonic (its first note) and the other pitch classes as offsets above it.
///
/// [`intervals`](Self::intervals) is relative to the tonic, so every major scale has the same
/// `intervals`; [`tones`](Self::tones) is the set counted from C.
///
/// # Examples
///
/// ```
/// use tutti_music::{PitchClass, PitchClassSet, Scale};
///
/// // D major: the major scale's relative set over D.
/// let major = PitchClassSet::new(0xAB5).unwrap();
/// let d_major = Scale::new(PitchClass::D, major);
/// assert!(d_major.tones().contains(PitchClass::CSharp));
/// assert!(!d_major.tones().contains(PitchClass::C));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Scale {
    /// The tonic.
    pub tonic: PitchClass,
    /// The pitch classes of the scale, as offsets above the tonic: bit 0 is the tonic itself.
    pub intervals: PitchClassSet,
}

impl Scale {
    /// Returns the scale of `intervals` above `tonic`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::{PitchClass, PitchClassSet, Scale};
    ///
    /// let major = PitchClassSet::new(0xAB5).unwrap();
    /// let scale = Scale::new(PitchClass::C, major);
    /// assert_eq!(scale.tones(), major);
    /// ```
    #[must_use]
    pub const fn new(tonic: PitchClass, intervals: PitchClassSet) -> Self {
        Self { tonic, intervals }
    }

    /// Returns the notes of the scale, counted from C, as on [`Scale`](Self#examples).
    #[must_use]
    pub const fn tones(self) -> PitchClassSet {
        self.intervals.above(self.tonic)
    }
}

/// Whether a key is major or minor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Mode {
    /// A major key.
    Major,
    /// A minor key.
    Minor,
}

/// A key: a tonic pitch class and a [`Mode`], shown as `C# minor`.
///
/// # Examples
///
/// ```
/// use tutti_music::{Key, Mode, PitchClass};
///
/// let key = Key { tonic: PitchClass::CSharp, mode: Mode::Minor };
/// assert_eq!(key.to_string(), "C# minor");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Key {
    /// The tonic.
    pub tonic: PitchClass,
    /// The mode.
    pub mode: Mode,
}

impl fmt::Display for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mode = match self.mode {
            Mode::Major => "major",
            Mode::Minor => "minor",
        };
        write!(f, "{} {mode}", self.tonic.sharp_name())
    }
}

#[cfg(test)]
mod tests;
