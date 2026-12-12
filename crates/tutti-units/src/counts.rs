//! The count units: [`Blocks`], [`Calls`], [`Chunks`], [`ClippedSamples`], [`Messages`],
//! [`Recoveries`] and [`Resyncs`].
//!
//! One count unit per thing counted, so none can be added to a count of frames
//! ([`Samples`](crate::Samples)) or of any other thing. Like `Samples` each is
//! an integer that is compared, not a [`Unit`](crate::Unit): no parameter cell
//! holds it. A bare number becomes one with `new` and leaves with `get`; there
//! is no `From` either way.
//!
//! Absent on purpose:
//!
//! - `-` between two counts: an unsigned count has no safe `-`. A plain one
//!   wraps in release, and a saturating operator hides the ordering bug that
//!   produced it. The one real use, a count since a baseline reading, is
//!   named: [`Chunks::saturating_sub`] and [`Calls::saturating_sub`].
//! - `*` between two counts: a count squared is not a count.
//! - `+` with a bare `u64`: the operand could be any count; the caller says
//!   `new(n)`.
//! - `+` on [`Chunks`] and [`Resyncs`]: no caller totals them; add it with its
//!   use.
//!
//! ```compile_fail
//! use tutti_units::Resyncs;
//! let _ = Resyncs::new(1) + Resyncs::new(1);
//! ```
//!
//! ```compile_fail
//! use tutti_units::Chunks;
//! let _ = Chunks::new(1) + Chunks::new(1);
//! ```
//!
//! The one vocabulary an event holder reports its losses in.

use core::iter::Sum;
use core::ops::{Add, AddAssign};
use tutti_rt_atomic_cell::Count;

use crate::Unit;

/// A count of audio blocks: how many of a processor's process calls
/// something happened to.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Unit)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
#[unit(Counted, Saturating, Atomic)]
pub struct Blocks(u64);

/// A count of calls: how many calls something happened to.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Unit)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
#[unit(Counted, Saturating, Atomic)]
pub struct Calls(u64);

impl Calls {
    /// Returns the calls counted since `earlier`, a reading of the same
    /// running count: `self - earlier`, or zero when `earlier` is the later
    /// one (the count was reset between the readings).
    #[inline]
    #[must_use]
    pub const fn saturating_sub(self, earlier: Calls) -> Calls {
        Calls(self.0.saturating_sub(earlier.0))
    }
}

/// A count of transfer chunks: how many chunks of a pipelined transfer
/// something happened to.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Unit)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
#[unit(Counted, Atomic)]
pub struct Chunks(u64);

impl Chunks {
    /// Returns the chunks counted since `earlier`, a reading of the same
    /// running count: `self - earlier`, or zero when `earlier` is the later
    /// one (the count was reset between the readings).
    #[inline]
    #[must_use]
    pub const fn saturating_sub(self, earlier: Chunks) -> Chunks {
        Chunks(self.0.saturating_sub(earlier.0))
    }
}

/// A count of clipped samples: how many values a conversion held at an integer target's
/// `MIN` or `MAX` because their rounded value fell outside its range.
///
/// A count of values, not of frames: a stereo frame that clips on both channels is two.
/// A NaN read as zero is not a clip, and a conversion into a float clips nothing.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Unit)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
#[unit(Counted, Saturating, Atomic)]
pub struct ClippedSamples(u64);

/// A count of MIDI messages: how many messages something happened to (a
/// message that cannot be translated for a map entry).
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Unit)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
#[unit(Counted, Saturating, Atomic)]
pub struct Messages(u64);

/// A count of refused events a processor later wrote (a note-off sent again).
/// Subtracted from the refusals to give what never arrived, so it is no
/// [`Losses`](crate::Losses): a loss count would add it to them.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Unit)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
#[unit(Counted, Saturating, Atomic)]
pub struct Recoveries(u64);

/// A count of re-anchors: how many times a MIDI input's clock map was set
/// again on a reading instead of following it (a reading too far off the
/// prediction, or one the map refused and was rebuilt on).
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Unit)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
#[unit(Counted, Atomic)]
pub struct Resyncs(u64);

/// What an event path lost, in four cumulative counts of **events**.
///
/// Never frames: an audio loss stays a `Samples` (a reader's count of lost frames). Every holder of events (a queue, a MIDI port, an input, a
/// clock) answers one `Losses` from
/// its `losses()`, so a caller sums holders (`Add`, `Sum`) and never learns
/// each one's own getters.
///
/// - [`lost`](Self::lost): gone without a trace, or refused at a full ring on
///   the way in (the writer answers that the ring is full). A message
///   unreadable on arrival (a SysEx that fails its checksum) is one.
/// - [`evicted`](Self::evicted): held, then dropped to make room for another.
///   A full waiting list or a ring that overwrote its oldest.
/// - [`refused`](Self::refused): a port or a processor declined it: no room at the
///   destination, or no destination (a group with no port). A MIDI-CI message
///   that an output could not take whole counts as one, and so does a MIDI 2.0
///   only message on a MIDI 1.0 port.
/// - [`late`](Self::late): found past its frame and delivered at the block's
///   first frame. Not a loss of the event, a loss of its time.
///
/// `non_exhaustive`: build one count at a time ([`Losses::lost`] and its
/// kin, added together) or read a holder's.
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
/// Not serialized: a `Losses` is a counter reading of one run, and a document holding it
/// would carry the losses of a run that is over.
#[non_exhaustive]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Losses {
    /// Events lost: refused at a full ring, gone without a trace, or
    /// unreadable on arrival.
    pub lost: u64,
    /// Events dropped from a waiting list or overwritten in a ring for room.
    pub evicted: u64,
    /// Events a port or processor refused, or that had no port to go to, including
    /// a MIDI 2.0 only message on a MIDI 1.0 port.
    pub refused: u64,
    /// Events delivered after their frame.
    pub late: u64,
}

impl Losses {
    /// No losses.
    pub const ZERO: Self = Self {
        lost: 0,
        evicted: 0,
        refused: 0,
        late: 0,
    };

    /// `n` events [lost](Self::lost) and nothing else. A holder with several
    /// counts adds one constructor per count, so no count is placed by
    /// position.
    #[must_use]
    pub const fn lost(n: u64) -> Self {
        Self {
            lost: n,
            ..Self::ZERO
        }
    }

    /// `n` events [evicted](Self::evicted) and nothing else.
    #[must_use]
    pub const fn evicted(n: u64) -> Self {
        Self {
            evicted: n,
            ..Self::ZERO
        }
    }

    /// `n` events [refused](Self::refused) and nothing else.
    #[must_use]
    pub const fn refused(n: u64) -> Self {
        Self {
            refused: n,
            ..Self::ZERO
        }
    }

    /// `n` events [late](Self::late) and nothing else.
    #[must_use]
    pub const fn late(n: u64) -> Self {
        Self {
            late: n,
            ..Self::ZERO
        }
    }

    /// Events that never arrived: `lost + evicted + refused`. A late event
    /// arrived, so it is not in it.
    #[must_use]
    pub const fn dropped(self) -> u64 {
        self.lost
            .saturating_add(self.evicted)
            .saturating_add(self.refused)
    }

    /// Every count summed, late included.
    #[must_use]
    pub const fn total(self) -> u64 {
        self.dropped().saturating_add(self.late)
    }
}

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

impl AddAssign for Losses {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl Sum for Losses {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::ZERO, Add::add)
    }
}

/// One tally per count, in field order: a counter of `Losses` keeps `lost`, `evicted`,
/// `refused` and `late` as four words, each saturating on its own, so a port's losses
/// are one counter. A many-writer tally of `Losses` wraps per word instead; only the
/// counter saturates.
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
