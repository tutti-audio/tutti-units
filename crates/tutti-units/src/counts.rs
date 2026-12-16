//! The count types: [`Blocks`], [`Calls`], [`Chunks`], [`ClippedSamples`], [`Messages`],
//! [`Recoveries`], [`Resyncs`] and [`Losses`].

use core::iter::Sum;
use core::ops::{Add, AddAssign};
use tutti_rt_atomic_cell::Count;

use crate::Unit;

/// A number of blocks of audio, such as how many calls to an audio effect had an underrun.
///
/// Each count type in this crate counts one kind of thing, so a count of blocks cannot be added
/// to a count of frames ([`Samples`](crate::Samples)) or of anything else. It is an integer that
/// can be compared, not a [`Unit`].
///
/// # Arithmetic
///
/// Counts of the same type can be added; the sum stops at `u64::MAX` instead of overflowing.
/// There is no `-` (a plain one wraps and a saturating one hides a mistake of order), no `*`
/// and no `+` with a bare number.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Unit)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
#[unit(Counted, Saturating, Atomic)]
pub struct Blocks(u64);

/// A number of function calls.
///
/// # Arithmetic
///
/// Like [`Blocks`], counts of calls can be added, with the sum stopping at `u64::MAX`. Use
/// [`saturating_sub`](Calls::saturating_sub) to find how many calls were counted between two
/// readings of the same counter.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Unit)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
#[unit(Counted, Saturating, Atomic)]
pub struct Calls(u64);

impl Calls {
    /// Returns `self - earlier`, or zero if `earlier` is larger.
    ///
    /// ```
    /// use tutti_units::Calls;
    /// assert_eq!(Calls::new(9).saturating_sub(Calls::new(4)), Calls::new(5));
    /// assert_eq!(Calls::new(4).saturating_sub(Calls::new(9)), Calls::ZERO);
    /// ```
    #[inline]
    #[must_use]
    pub const fn saturating_sub(self, earlier: Calls) -> Calls {
        Calls(self.0.saturating_sub(earlier.0))
    }
}

/// A number of chunks of data in a transfer.
///
/// # Arithmetic
///
/// `Chunks` can be compared and read with `get`, but not added. Use
/// [`saturating_sub`](Chunks::saturating_sub) to find how many were counted between two
/// readings of the same counter.
///
/// ```compile_fail,E0369
/// use tutti_units::Chunks;
/// let _ = Chunks::new(1) + Chunks::new(1);
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Unit)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
#[unit(Counted, Atomic)]
pub struct Chunks(u64);

impl Chunks {
    /// Returns `self - earlier`, or zero if `earlier` is larger.
    ///
    /// ```
    /// use tutti_units::Chunks;
    /// assert_eq!(Chunks::new(9).saturating_sub(Chunks::new(4)), Chunks::new(5));
    /// assert_eq!(Chunks::new(4).saturating_sub(Chunks::new(9)), Chunks::ZERO);
    /// ```
    #[inline]
    #[must_use]
    pub const fn saturating_sub(self, earlier: Chunks) -> Chunks {
        Chunks(self.0.saturating_sub(earlier.0))
    }
}

/// The number of sample values that were limited to the smallest or largest value of an integer
/// format when converting audio, because the converted value was out of range.
///
/// It counts values, not frames: a stereo frame that clips on both channels counts as two. A NaN
/// converted to zero is not a clip, and a conversion into a float clips nothing.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Unit)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
#[unit(Counted, Saturating, Atomic)]
pub struct ClippedSamples(u64);

/// A number of MIDI messages.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Unit)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
#[unit(Counted, Saturating, Atomic)]
pub struct Messages(u64);

/// The number of events that were refused at first and then delivered after all, such as a
/// note-off that was sent again.
///
/// It is not a [`Losses`]: subtract it from the refusals to find the events that never arrived.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Unit)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
#[unit(Counted, Saturating, Atomic)]
pub struct Recoveries(u64);

/// The number of times a MIDI input had to restart its timing from a new timestamp, because the
/// old estimate was too far off or was refused.
///
/// # Arithmetic
///
/// Like [`Chunks`], `Resyncs` can be compared but not added.
///
/// ```compile_fail,E0369
/// use tutti_units::Resyncs;
/// let _ = Resyncs::new(1) + Resyncs::new(1);
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Unit)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
#[unit(Counted, Atomic)]
pub struct Resyncs(u64);

/// The events a queue or port did not deliver, split by cause.
///
/// The four fields count events, not audio frames, and add up over time. Anything that holds
/// events (a queue, a MIDI port, an input, a clock) can report its losses as one `Losses`, so
/// a caller can add them up with `+` or `Sum`.
///
/// - [`lost`](Self::lost): events that never arrived, refused because a queue was full or
///   unreadable on arrival (a SysEx message that fails its checksum).
/// - [`evicted`](Self::evicted): events that were stored and then discarded to make room for
///   newer ones.
/// - [`refused`](Self::refused): events that the destination could not accept, for example
///   because it has no room or there is no destination, or because a MIDI 2.0 message cannot be
///   sent to a MIDI 1.0 port.
/// - [`late`](Self::late): events delivered at the first frame of a block because their frame
///   was already past. They arrived, but at the wrong time.
///
/// Because `Losses` is `#[non_exhaustive]`, build one with [`Losses::lost`],
/// [`evicted`](Losses::evicted), [`refused`](Losses::refused) or [`late`](Losses::late) and add
/// the results.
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
/// `Losses` is not serialized: it is a reading of one run, and a document holding it would carry
/// the losses of a run that is over.
#[non_exhaustive]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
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
    #[must_use]
    pub const fn lost(n: u64) -> Self {
        Self {
            lost: n,
            ..Self::ZERO
        }
    }

    /// Returns a `Losses` of `n` [evicted](Self::evicted) events and nothing else.
    #[must_use]
    pub const fn evicted(n: u64) -> Self {
        Self {
            evicted: n,
            ..Self::ZERO
        }
    }

    /// Returns a `Losses` of `n` [refused](Self::refused) events and nothing else.
    #[must_use]
    pub const fn refused(n: u64) -> Self {
        Self {
            refused: n,
            ..Self::ZERO
        }
    }

    /// Returns a `Losses` of `n` [late](Self::late) events and nothing else.
    #[must_use]
    pub const fn late(n: u64) -> Self {
        Self {
            late: n,
            ..Self::ZERO
        }
    }

    /// Returns the number of events that never arrived: `lost + evicted + refused`. Late events
    /// are not included.
    #[must_use]
    pub const fn dropped(self) -> u64 {
        self.lost
            .saturating_add(self.evicted)
            .saturating_add(self.refused)
    }

    /// Returns the sum of all four counts, late events included.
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
