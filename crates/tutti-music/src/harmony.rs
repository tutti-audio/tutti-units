//! [`Chord`], [`Scale`], [`Key`] and [`Mode`]: the harmony a pitch-class set is read as.
//!
//! A chord and a scale are facts about pitch classes, so their root is a
//! [`PitchClass`], not a [`Note`](crate::Note): where in the octaves a chord is
//! voiced is a choice made where the notes are placed. The set a chord or a scale
//! holds is **relative** to its root (bit 0 is the root, see [`PitchClassSet`]); the
//! classes that sound are [`tones`](Chord::tones).

use crate::{PitchClass, PitchClassSet};
use core::fmt;

/// A chord: a root, the bass it is played over, and the classes above the root.
///
/// Any set over any root is a chord (a rootless voicing has bit 0 clear), so the
/// fields are public. [`intervals`](Self::intervals) is relative to the root, so the
/// same quality over another root is the same `intervals`. A chord has no name
/// here: naming an arbitrary set is presentation text.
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
    /// The classes of the chord, relative to the root.
    pub intervals: PitchClassSet,
}

impl Chord {
    /// The classes of a major triad above its root: root, major third, fifth.
    const MAJOR: PitchClassSet = PitchClassSet::masked(0b1001_0001);
    /// The classes of a minor triad above its root: root, minor third, fifth.
    const MINOR: PitchClassSet = PitchClassSet::masked(0b1000_1001);

    /// Returns the chord of `intervals` above `root`, in root position.
    #[must_use]
    pub const fn new(root: PitchClass, intervals: PitchClassSet) -> Self {
        Self {
            root,
            bass: root,
            intervals,
        }
    }

    /// Returns this chord played over `bass`: a slash chord.
    #[must_use]
    pub const fn over(mut self, bass: PitchClass) -> Self {
        self.bass = bass;
        self
    }

    /// Returns the major triad on `root`.
    #[must_use]
    pub const fn major(root: PitchClass) -> Self {
        Self::new(root, Self::MAJOR)
    }

    /// Returns the minor triad on `root`.
    #[must_use]
    pub const fn minor(root: PitchClass) -> Self {
        Self::new(root, Self::MINOR)
    }

    /// Returns the classes that sound, absolute: [`intervals`](Self::intervals)
    /// placed above the root.
    #[must_use]
    pub const fn tones(self) -> PitchClassSet {
        self.intervals.above(self.root)
    }
}

/// A scale: a tonic and the classes above it.
///
/// [`intervals`](Self::intervals) is relative to the tonic, so every major scale
/// has the same `intervals`; [`tones`](Self::tones) is the absolute set.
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
    /// The classes of the scale, relative to the tonic.
    pub intervals: PitchClassSet,
}

impl Scale {
    /// Returns the scale of `intervals` above `tonic`.
    #[must_use]
    pub const fn new(tonic: PitchClass, intervals: PitchClassSet) -> Self {
        Self { tonic, intervals }
    }

    /// Returns the classes that sound, absolute: [`intervals`](Self::intervals)
    /// placed above the tonic.
    #[must_use]
    pub const fn tones(self) -> PitchClassSet {
        self.intervals.above(self.tonic)
    }
}

/// Major or minor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Mode {
    /// A major key.
    Major,
    /// A minor key.
    Minor,
}

/// A tonic and a mode, shown as `C# minor`.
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
