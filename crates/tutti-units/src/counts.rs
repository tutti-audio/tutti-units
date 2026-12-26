//! The count type [`Losses`].

use core::iter::Sum;
use core::ops::{Add, AddAssign};
#[cfg(feature = "metrics")]
use tutti_rt_metrics::Count;

/// Counts of events that were not delivered, split by cause.
///
/// Anything that carries events, such as a queue or a MIDI port, can report what it lost as one
/// `Losses`. The four counts are of events, not audio frames, and only grow. Add two with `+`, or
/// an iterator of them with `Sum`.
///
/// Create one with [`Losses::lost`], [`evicted`](Losses::evicted), [`refused`](Losses::refused) or
/// [`late`](Losses::late), and add the results. The struct is `#[non_exhaustive]`, so it cannot be
/// written out field by field.
///
/// # Examples
///
/// ```
/// use tutti_units::Losses;
///
/// let a = Losses::lost(1);
/// let b = Losses::evicted(2) + Losses::refused(3) + Losses::late(4);
/// assert_eq!((a + b).dropped(), 6);
/// assert_eq!([a, b].into_iter().sum::<Losses>().total(), 10);
/// ```
///
/// # The four causes
///
/// - [`lost`](Self::lost): never arrived, because a queue was full, or unreadable on arrival (a
///   MIDI system exclusive message that fails its checksum).
/// - [`evicted`](Self::evicted): stored, then discarded to make room for newer events.
/// - [`refused`](Self::refused): the destination could not accept it. It has no room, there is no
///   destination, or a MIDI 2.0 message cannot go to a MIDI 1.0 port.
/// - [`late`](Self::late): delivered at the first frame of a block, because its frame had passed.
///   It arrived, but at the wrong time.
///
/// # Saving
///
/// With the `serde` feature a `Losses` is its four counts, so a report can hold one. Every `u64` is
/// a valid count.
#[non_exhaustive]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Losses {
    /// Events that never arrived: refused because a queue was full, or unreadable.
    pub lost: u64,
    /// Events that were stored and then discarded to make room for newer ones.
    pub evicted: u64,
    /// Events that the destination could not accept, for example because it has no room, or
    /// because a MIDI 2.0 message cannot be sent to a MIDI 1.0 port.
    pub refused: u64,
    /// Events delivered after the frame they were due at. They arrived, but at the wrong time.
    pub late: u64,
}

impl Losses {
    /// A `Losses` with every count zero.
    pub const ZERO: Self = Self {
        lost: 0,
        evicted: 0,
        refused: 0,
        late: 0,
    };

    /// Returns a `Losses` of `n` [lost](Self::lost) events and nothing else.
    ///
    /// # Examples
    ///
    /// Each constructor fills one count. Lost, evicted and refused events count as dropped, and
    /// late ones do not:
    ///
    /// ```
    /// use tutti_units::Losses;
    ///
    /// let losses = Losses::lost(1) + Losses::evicted(2) + Losses::refused(3) + Losses::late(4);
    /// assert_eq!((losses.lost, losses.evicted, losses.refused, losses.late), (1, 2, 3, 4));
    /// assert_eq!(losses.dropped(), 6); // late events arrived
    /// assert_eq!(losses.total(), 10);
    /// ```
    #[must_use]
    pub const fn lost(n: u64) -> Self {
        Self {
            lost: n,
            ..Self::ZERO
        }
    }

    /// Returns a `Losses` of `n` [evicted](Self::evicted) events and nothing else.
    ///
    /// See the [example of `lost`](Self::lost()), which shows all four.
    #[must_use]
    pub const fn evicted(n: u64) -> Self {
        Self {
            evicted: n,
            ..Self::ZERO
        }
    }

    /// Returns a `Losses` of `n` [refused](Self::refused) events and nothing else.
    ///
    /// See the [example of `lost`](Self::lost()), which shows all four.
    #[must_use]
    pub const fn refused(n: u64) -> Self {
        Self {
            refused: n,
            ..Self::ZERO
        }
    }

    /// Returns a `Losses` of `n` [late](Self::late) events and nothing else.
    ///
    /// See the [example of `lost`](Self::lost()), which shows all four.
    #[must_use]
    pub const fn late(n: u64) -> Self {
        Self {
            late: n,
            ..Self::ZERO
        }
    }

    /// Returns the number of events that never arrived: `lost + evicted + refused`. Late events
    /// are not included.
    ///
    /// See the [example of `lost`](Self::lost()), which shows all four.
    #[must_use]
    pub const fn dropped(self) -> u64 {
        self.lost
            .saturating_add(self.evicted)
            .saturating_add(self.refused)
    }

    /// Returns the sum of all four counts, late events included.
    ///
    /// See the [example of `lost`](Self::lost()), which shows all four.
    #[must_use]
    pub const fn total(self) -> u64 {
        self.dropped().saturating_add(self.late)
    }

    /// Returns `self - earlier`, each count on its own, or zero for a count where `earlier` is
    /// larger. Use it to find the losses between two readings of the same counter.
    ///
    /// ```
    /// use tutti_units::Losses;
    /// let now = Losses::lost(9) + Losses::late(2);
    /// let before = Losses::lost(4) + Losses::late(5);
    /// assert_eq!(now.saturating_sub(before), Losses::lost(5));
    /// ```
    #[inline]
    #[must_use]
    pub const fn saturating_sub(self, earlier: Losses) -> Losses {
        Losses {
            lost: self.lost.saturating_sub(earlier.lost),
            evicted: self.evicted.saturating_sub(earlier.evicted),
            refused: self.refused.saturating_sub(earlier.refused),
            late: self.late.saturating_sub(earlier.late),
        }
    }
}

/// Adds each count separately, stopping at `u64::MAX` instead of overflowing.
impl Add for Losses {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self {
            lost: self.lost.saturating_add(rhs.lost),
            evicted: self.evicted.saturating_add(rhs.evicted),
            refused: self.refused.saturating_add(rhs.refused),
            late: self.late.saturating_add(rhs.late),
        }
    }
}

/// Adds each count separately, stopping at `u64::MAX` instead of overflowing.
impl AddAssign for Losses {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

/// Adds up the losses, starting from [`Losses::ZERO`].
impl Sum for Losses {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::ZERO, Add::add)
    }
}

/// Stores a `Losses` as four 64-bit words, in the order `lost`, `evicted`, `refused`, `late`,
/// for use with an atomic counter. Each word stops at `u64::MAX` on its own.
#[cfg(feature = "metrics")]
#[cfg_attr(docsrs, doc(cfg(feature = "metrics")))]
impl Count for Losses {
    type Words = [u64; 4];
    #[inline]
    fn to_words(self) -> [u64; 4] {
        [self.lost, self.evicted, self.refused, self.late]
    }
    #[inline]
    fn from_words([lost, evicted, refused, late]: [u64; 4]) -> Self {
        Self {
            lost,
            evicted,
            refused,
            late,
        }
    }
}

#[cfg(test)]
mod tests;
