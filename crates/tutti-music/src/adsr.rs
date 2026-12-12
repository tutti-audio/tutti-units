//! The four stages of an ADSR envelope.

use tutti_units::{Amplitude, Seconds};

/// An ADSR's stages: a synth's amplitude envelope, or any note-gated envelope.
///
/// Every stage is a straight line. A note-off releases from whatever level the
/// envelope has reached, taking `release` to reach silence; a note-on that
/// retriggers a sounding voice attacks from its current level.
///
/// The sustain is an [`Amplitude`], the held level as a fraction of the peak
/// (1.0): the one `Amplitude` among three [`Seconds`], so the types keep a
/// positional call from transposing a level and a time. A consumer decides what
/// it does with a value outside `[0, 1]`.
///
/// Equality is bitwise, so it is [`Eq`].
#[derive(Clone, Copy, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Adsr {
    /// Note-on to the peak. `0.0` is an instant click; a few milliseconds is a
    /// percussive edge; a second or more is a pad swell.
    pub attack: Seconds,
    /// The peak down to `sustain`. Irrelevant when `sustain` is unity.
    pub decay: Seconds,
    /// The held level, `0..=1` of the peak. `1.0` holds at full (an organ);
    /// `0.0` makes the note die away after decay however long the key is held
    /// (a pluck).
    pub sustain: Amplitude,
    /// Note-off to zero: how far past the last note-off a sound rings.
    pub release: Seconds,
}

impl Adsr {
    /// An envelope from attack, decay, sustain and release.
    #[must_use]
    pub const fn new(
        attack: Seconds,
        decay: Seconds,
        sustain: Amplitude,
        release: Seconds,
    ) -> Self {
        Self {
            attack,
            decay,
            sustain,
            release,
        }
    }

    fn bits(&self) -> [u64; 4] {
        [
            self.attack.get().to_bits(),
            self.decay.get().to_bits(),
            self.release.get().to_bits(),
            self.sustain.get().to_bits(),
        ]
    }
}

impl Default for Adsr {
    /// 10 ms attack, 100 ms decay, 0.7 sustain, 200 ms release.
    fn default() -> Self {
        Self::new(
            Seconds::new(0.01),
            Seconds::new(0.1),
            Amplitude::new(0.7),
            Seconds::new(0.2),
        )
    }
}

impl PartialEq for Adsr {
    fn eq(&self, other: &Self) -> bool {
        self.bits() == other.bits()
    }
}

impl Eq for Adsr {}

impl core::hash::Hash for Adsr {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.bits().hash(state);
    }
}

#[cfg(test)]
mod tests;
