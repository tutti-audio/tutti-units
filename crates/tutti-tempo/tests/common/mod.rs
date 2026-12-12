#![allow(dead_code)]
use tutti_tempo::{TempoPoint, Transition};
use tutti_units::{Beat, Bpm, SampleRate};

pub(crate) const R: SampleRate = SampleRate::HZ_48000;

pub(crate) fn pt(beat: f64, tempo: f64, shape: Transition) -> TempoPoint {
    TempoPoint {
        beat: Beat::new(beat),
        tempo: Bpm::new(tempo).unwrap(),
        transition: shape,
    }
}

/// A fixed-seed generator: the same sequence on every platform.
///
/// SplitMix64 (Steele, Lea and Flood 2014; Vigna's reference).
pub(crate) struct Rng(u64);

impl Rng {
    pub(crate) fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform in `[0, 1)`.
    pub(crate) fn next(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
    }
}
