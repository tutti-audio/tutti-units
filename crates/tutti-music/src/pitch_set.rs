use crate::PitchClass;
use core::fmt;
use core::iter::FusedIterator;
use core::ops::{BitAnd, BitOr, Not};
use tutti_units::Unit;

/// A set of pitch classes, stored as twelve bits.
///
/// The bits are numbered from a reference note: bit 0 is the reference, bit 1 a semitone above
/// it, and so on. With C as the reference the set is *absolute*, and bit `n` is the class `n`
/// semitones above C ([`PitchClass::semitones_above_c`]). With a chord's root or a scale's
/// tonic as the reference the set is *relative*, as in [`Chord`](crate::Chord) and
/// [`Scale`](crate::Scale). [`above`](Self::above) and [`relative_to`](Self::relative_to)
/// convert between the two.
///
/// [`new`](Self::new) takes the 12 bits as a `u16` and returns `None` if a higher bit is set;
/// [`masked`](Self::masked) drops the higher bits instead.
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
#[unit(Serde(feature = "serde"))]
#[unit(range(bits = 12))]
pub struct PitchClassSet(u16);

impl PitchClassSet {
    /// The empty set, with no pitch class in it.
    pub const EMPTY: Self = Self(0);

    /// The bit that stands for `class`.
    const fn bit(class: PitchClass) -> u16 {
        1 << class.semitones_above_c()
    }

    /// Returns whether `class` is in the set.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::{PitchClass, PitchClassSet};
    ///
    /// let set: PitchClassSet = [PitchClass::C, PitchClass::E].into_iter().collect();
    /// assert!(set.contains(PitchClass::E));
    /// assert!(!set.contains(PitchClass::D));
    /// ```
    #[inline]
    #[must_use]
    pub const fn contains(self, class: PitchClass) -> bool {
        self.0 & Self::bit(class) != 0
    }

    /// Adds `class`. Returns `true` if it was not in the set.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::{PitchClass, PitchClassSet};
    ///
    /// let mut set = PitchClassSet::EMPTY;
    /// assert!(set.is_empty());
    /// assert!(set.insert(PitchClass::C));
    /// assert!(!set.insert(PitchClass::C)); // already there
    /// assert_eq!(set.len(), 1);
    /// assert!(set.remove(PitchClass::C));
    /// assert!(!set.remove(PitchClass::C));
    /// ```
    pub fn insert(&mut self, class: PitchClass) -> bool {
        let absent = !self.contains(class);
        self.0 |= Self::bit(class);
        absent
    }

    /// Removes `class`. Returns `true` if it was in the set.
    ///
    /// See [`insert`](Self::insert#examples) for an example.
    pub fn remove(&mut self, class: PitchClass) -> bool {
        let present = self.contains(class);
        self.0 &= !Self::bit(class);
        present
    }

    /// Returns the number of classes in the set.
    ///
    /// See [`insert`](Self::insert#examples) for an example.
    #[inline]
    #[must_use]
    pub const fn len(self) -> u32 {
        self.0.count_ones()
    }

    /// Returns whether the set holds no class.
    ///
    /// See [`insert`](Self::insert#examples) for an example.
    #[inline]
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Returns the classes in ascending order from C.
    ///
    /// See [`PitchClassSet`](Self#examples) for an example.
    #[must_use]
    pub const fn iter(self) -> PitchClassSetIter {
        PitchClassSetIter(self.0)
    }

    /// Places a relative set on `root`, giving the absolute set.
    ///
    /// Each note moves up by the root's semitones above C, counting round at the octave.
    /// [`PitchClassSet`](Self#examples) places a chord on G.
    #[must_use]
    pub const fn above(self, root: PitchClass) -> Self {
        Self::masked(self.rotated(root.semitones_above_c()))
    }

    /// Returns an absolute set counted from `root` instead of C.
    ///
    /// It is the inverse of [`above`](Self::above).
    ///
    /// See [`PitchClassSet`](Self#examples) for an example.
    #[must_use]
    pub const fn relative_to(self, root: PitchClass) -> Self {
        Self::masked(self.rotated((12 - root.semitones_above_c()) % 12))
    }

    /// The twelve bits rotated left by `by` places, `by` from 0 to 11.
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
