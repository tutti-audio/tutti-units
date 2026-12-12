//! [`PitchClassSet`]: a set of the twelve pitch classes.

use crate::PitchClass;
use core::fmt;
use core::iter::FusedIterator;
use core::ops::{BitAnd, BitOr, Not};
use tutti_units::Unit;

/// A set of the twelve pitch classes, held as twelve bits.
///
/// Bit `n` is the pitch class `n` semitones above the reference the set is read
/// from. A set is **absolute** when the reference is C (bit 0 is
/// [`PitchClass::C`], as in [`PitchClass::semitones_above_c`]) and **relative**
/// when the reference is the root of a [`Chord`](crate::Chord) or the tonic of a
/// [`Scale`](crate::Scale), whose bit 0 is that root. [`above`](Self::above)
/// places a relative set over a root and [`relative_to`](Self::relative_to)
/// takes it back, so one type holds both readings.
///
/// The raw is the twelve bits themselves: [`new`](Self::new) refuses a raw
/// with a bit past the twelfth, [`masked`](Self::masked) keeps the low twelve
/// bits of a raw a wire has just framed, and serde reads the raw back through
/// `new`. A set has no order, so it is not `Ord`.
///
/// # Examples
///
/// ```
/// use tutti_music::{PitchClass, PitchClassSet};
///
/// // The major triad, relative to its root: root, major third, fifth.
/// let triad = PitchClassSet::new(0b1001_0001).unwrap();
/// assert!(triad.contains(PitchClass::C) && triad.contains(PitchClass::E));
/// assert_eq!(triad.len(), 3);
///
/// // Over G, it is G, B and D.
/// let g_major = triad.above(PitchClass::G);
/// assert_eq!(
///     g_major.iter().collect::<Vec<_>>(),
///     [PitchClass::D, PitchClass::G, PitchClass::B],
/// );
/// assert_eq!(g_major.relative_to(PitchClass::G), triad);
///
/// // A raw with a bit past the twelfth is refused, never masked.
/// assert_eq!(PitchClassSet::new(0x1000), None);
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(range(error = TryFromPitchClassSetError, bits = 12))]
pub struct PitchClassSet(u16);

impl PitchClassSet {
    /// The empty set.
    pub const EMPTY: Self = Self(0);

    /// The bit of `class`.
    const fn bit(class: PitchClass) -> u16 {
        1 << class.semitones_above_c()
    }

    /// Returns whether `class` is in the set.
    #[inline]
    #[must_use]
    pub const fn contains(self, class: PitchClass) -> bool {
        self.0 & Self::bit(class) != 0
    }

    /// Adds `class`, returning whether it was absent.
    pub fn insert(&mut self, class: PitchClass) -> bool {
        let absent = !self.contains(class);
        self.0 |= Self::bit(class);
        absent
    }

    /// Removes `class`, returning whether it was present.
    pub fn remove(&mut self, class: PitchClass) -> bool {
        let present = self.contains(class);
        self.0 &= !Self::bit(class);
        present
    }

    /// Returns the number of classes in the set.
    #[inline]
    #[must_use]
    pub const fn len(self) -> u32 {
        self.0.count_ones()
    }

    /// Returns whether the set holds no class.
    #[inline]
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Returns the classes in ascending order from C.
    #[must_use]
    pub const fn iter(self) -> PitchClassSetIter {
        PitchClassSetIter(self.0)
    }

    /// Returns this set, read as relative to a root, placed above `root`: every
    /// class moves up by the root's semitones above C, wrapping at the octave.
    #[must_use]
    pub const fn above(self, root: PitchClass) -> Self {
        Self::masked(self.rotated(root.semitones_above_c()))
    }

    /// Returns this set, read as absolute, relative to `root`: the inverse of
    /// [`above`](Self::above), so `set.above(root).relative_to(root) == set`.
    #[must_use]
    pub const fn relative_to(self, root: PitchClass) -> Self {
        Self::masked(self.rotated((12 - root.semitones_above_c()) % 12))
    }

    /// The twelve bits rotated left by `by` places, `by` in `0..12`.
    const fn rotated(self, by: u8) -> u16 {
        let wide = (self.0 as u32) << by;
        // The twelve bits that wrapped round the top land at the bottom.
        (wide | (wide >> 12)) as u16
    }
}

impl fmt::Debug for PitchClassSet {
    /// The classes' sharp names, as `PitchClassSet{C, E, G}`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PitchClassSet{")?;
        for (i, class) in self.iter().enumerate() {
            if i > 0 {
                f.write_str(", ")?;
            }
            f.write_str(class.sharp_name())?;
        }
        f.write_str("}")
    }
}

impl BitOr for PitchClassSet {
    type Output = Self;

    /// The union.
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

impl BitAnd for PitchClassSet {
    type Output = Self;

    /// The intersection.
    fn bitand(self, rhs: Self) -> Self {
        Self(self.0 & rhs.0)
    }
}

impl Not for PitchClassSet {
    type Output = Self;

    /// The complement within the twelve classes.
    fn not(self) -> Self {
        Self::masked(!self.0)
    }
}

impl FromIterator<PitchClass> for PitchClassSet {
    fn from_iter<I: IntoIterator<Item = PitchClass>>(classes: I) -> Self {
        let mut set = Self::EMPTY;
        set.extend(classes);
        set
    }
}

impl Extend<PitchClass> for PitchClassSet {
    fn extend<I: IntoIterator<Item = PitchClass>>(&mut self, classes: I) {
        for class in classes {
            self.insert(class);
        }
    }
}

impl IntoIterator for PitchClassSet {
    type Item = PitchClass;
    type IntoIter = PitchClassSetIter;

    fn into_iter(self) -> PitchClassSetIter {
        self.iter()
    }
}

/// The classes of a [`PitchClassSet`], ascending from C: [`PitchClassSet::iter`].
#[derive(Clone, Debug)]
pub struct PitchClassSetIter(u16);

impl Iterator for PitchClassSetIter {
    type Item = PitchClass;

    fn next(&mut self) -> Option<PitchClass> {
        if self.0 == 0 {
            return None;
        }
        let lowest = self.0.trailing_zeros();
        self.0 &= self.0 - 1;
        Some(PitchClass::from_semitones_above_c(lowest as u8))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.0.count_ones() as usize;
        (n, Some(n))
    }
}

impl DoubleEndedIterator for PitchClassSetIter {
    fn next_back(&mut self) -> Option<PitchClass> {
        if self.0 == 0 {
            return None;
        }
        let highest = 15 - self.0.leading_zeros();
        self.0 &= !(1 << highest);
        Some(PitchClass::from_semitones_above_c(highest as u8))
    }
}

impl ExactSizeIterator for PitchClassSetIter {}

impl FusedIterator for PitchClassSetIter {}

#[cfg(test)]
mod tests;
