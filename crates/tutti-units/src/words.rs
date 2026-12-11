//! How the counts and the float quantities are stored in an atomic word: the
//! [`Count`](tutti_rt_gauge::Count) of a counter and the
//! [`AtomicWord`](tutti_rt_atomic_cell::AtomicWord) of a gauge or a cell.
//!
//! A float quantity is its raw `f64`'s bits. A range-checked quantity decodes
//! through its own `new`, so a word outside its range reads `None` and a decode
//! never clamps. The counts are one tally each, and [`Losses`] is four.
//!
//! `AtomicWord` for an `Option` of a unit is not written here: the orphan rule
//! leaves `Option<Unit>` to neither this crate nor the trait's.

use tutti_rt_atomic_cell::AtomicWord;
use tutti_rt_gauge::Count;

use crate::{
    Amplitude, ArcDegrees, Azimuth, Balance, Beat, BeatDuration, BeatsPerCycle, Bipolar, BitDepth,
    Blocks, Bpm, Calls, Cents, CentsSpan, Chunks, CompressionRatio, Db, Drive, Elevation, Feedback,
    FramesPerBeat, FrequencyRatio, Gain, HoldFactor, Hz, Losses, Messages, Metres, Mix,
    ModulationIndex, Normalized, Pan, Phase, PhaseIncrement, PlaybackRate, Q, Radians, Recoveries,
    Resonance, Resyncs, SamplePosition, SampleRate, SampleSpan, Samples, Seconds, Semitones, Speed,
    Spread, StereoWidth, TimecodeFrames, Unit, Velocity,
};

/// Writes [`Count`] for a count of `u64`: its one tally is the count.
macro_rules! count_of_u64 {
    ($($(#[$m:meta])* $ty:ty),+ $(,)?) => {$(
        $(#[$m])*
        impl Count for $ty {
            type Words = [u64; 1];
            #[inline]
            fn to_words(self) -> [u64; 1] {
                [self.get()]
            }
            #[inline]
            fn from_words([count]: [u64; 1]) -> Self {
                Self::new(count)
            }
        }
    )+};
}

count_of_u64!(
    /// Audio blocks, as a counter counts them.
    Blocks,
    /// Calls, as a counter counts them.
    Calls,
    /// Transfer chunks, as a counter counts them.
    Chunks,
    /// MIDI messages, as a counter counts them.
    Messages,
    /// Refused events written again, as a counter counts them.
    Recoveries,
    /// Re-anchors, as a counter counts them.
    Resyncs,
);

/// Frames, as a counter counts them. A tally past `usize::MAX` reads as
/// `usize::MAX`.
impl Count for Samples {
    type Words = [u64; 1];
    #[inline]
    fn to_words(self) -> [u64; 1] {
        [self.get() as u64]
    }
    #[inline]
    fn from_words([count]: [u64; 1]) -> Self {
        Self::new(usize::try_from(count).unwrap_or(usize::MAX))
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

/// Writes [`AtomicWord`] for `f64` quantities: the word is the raw's bits, so a value
/// round-trips bit for bit at full width. An `unranged` quantity decodes every word, a
/// NaN payload included. A `ranged` one decodes through its own `new`, which refuses a
/// word outside its range.
macro_rules! word_of_f64 {
    (unranged: $($ty:ty),+ ; ranged: $($rty:ty),+ $(,)?) => {
        $(word_of_f64!(@impl $ty, |raw| Some(<$ty as Unit>::from_raw(raw)));)+
        $(word_of_f64!(@impl $rty, |raw| <$rty>::new(raw));)+
    };
    (@impl $ty:ty, |$raw:ident| $decode:expr) => {
        impl AtomicWord for $ty {
            #[inline]
            fn to_word(self) -> u64 {
                self.get().to_bits()
            }

            #[inline]
            fn from_word(word: u64) -> Option<Self> {
                let $raw = f64::from_bits(word);
                $decode
            }
        }
    };
}

word_of_f64!(
    unranged: Amplitude, ArcDegrees, Azimuth, Beat, BeatDuration, Cents, CompressionRatio, Db,
        Drive, Gain, Hz, Phase, PhaseIncrement, Q, Radians, SamplePosition, Seconds, Semitones,
        TimecodeFrames, Velocity;
    ranged: Balance, BeatsPerCycle, Bipolar, BitDepth, Bpm, CentsSpan, Elevation, Feedback,
        FramesPerBeat, FrequencyRatio, HoldFactor, Metres, Mix, ModulationIndex, Normalized, Pan,
        PlaybackRate, Resonance, SampleRate, SampleSpan, Speed, Spread, StereoWidth,
);
