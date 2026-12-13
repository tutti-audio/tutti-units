use tutti_units::{Amplitude, Normalized, SampleRate, Samples, Seconds};

use crate::Law;

/// The length of the short fade used to avoid an audible click when a signal is switched on or
/// off or replaced: 5 ms, so it sounds the same at every sample rate. [`fade_frames`] gives
/// it in frames at a sample rate.
pub const FADE_DURATION: Seconds = Seconds::new(0.005);

/// Returns the number of frames in [`FADE_DURATION`] at `rate`, never less than 1.
///
/// # Examples
///
/// ```
/// use tutti_curve::fade_frames;
/// use tutti_units::{SampleRate, Samples};
///
/// assert_eq!(fade_frames(SampleRate::HZ_48000), Samples::new(240));
/// ```
#[inline]
#[must_use]
pub fn fade_frames(rate: SampleRate) -> Samples {
    FADE_DURATION.to_samples(rate).max(Samples::new(1))
}

/// How the gains of an outgoing and an incoming signal change during a crossfade.
///
/// [`EqualAmplitude`](Self::EqualAmplitude) gains sum to 1: use it when the two signals are the
/// same sound (in phase). [`EqualPower`](Self::EqualPower) gains have squares that sum to 1: use
/// it when they are different sounds, or you do not know, so the loudness stays constant.
///
/// Both gains follow a smootherstep curve ([`Law::Smootherstep`]) of the fade's position
/// `x = (k + 1) / (n + 1)` at frame `k` of an `n`-frame fade, so `x` is strictly between 0 and
/// 1: no frame of the fade is wholly the old signal or wholly the new one, and the outgoing and
/// incoming gains mirror each other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum FadeLaw {
    /// The gains are `(1 - s, s)`, where `s` is the smootherstep of the position, so they sum to
    /// one. Right for signals in phase (the same source before and after a change), which add
    /// in amplitude; an equal-power fade would raise the level by up to 3 dB mid-fade. A fade
    /// from or to silence uses one side of it.
    #[default]
    EqualAmplitude,
    /// The gains are `(cos(pi s / 2), sin(pi s / 2))`, so the squares of the gains sum to one.
    /// Right for signals not known to be in phase (a swap to another source, a sample's loop
    /// seam), which add in power.
    EqualPower,
}

impl FadeLaw {
    /// Returns `(out, in)`, the gains of the outgoing and the incoming signal at frame `k` of a
    /// fade `n` frames long, where `k` is below `n`.
    ///
    /// # Panics
    ///
    /// In debug builds, if `k >= n`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_curve::FadeLaw;
    /// use tutti_units::Samples;
    ///
    /// let (out, incoming) = FadeLaw::EqualAmplitude.gains(Samples::new(1), Samples::new(3));
    /// // Halfway through a three-frame fade each side is at half.
    /// assert_eq!(out.get(), 0.5);
    /// assert_eq!(incoming.get(), 0.5);
    /// ```
    #[inline]
    #[must_use]
    pub fn gains(self, k: Samples, n: Samples) -> (Amplitude, Amplitude) {
        let (k, n) = (k.get(), n.get());
        debug_assert!(k < n, "frame {k} of a {n}-frame fade");
        let s = Law::Smootherstep
            .eval(Normalized::clamped((k + 1) as f64 / (n + 1) as f64))
            .get();
        match self {
            Self::EqualAmplitude => (Amplitude::clamped(1.0 - s), Amplitude::clamped(s)),
            Self::EqualPower => {
                let a = s * core::f64::consts::FRAC_PI_2;
                (
                    Amplitude::clamped(libm::cos(a)),
                    Amplitude::clamped(libm::sin(a)),
                )
            }
        }
    }
}

#[cfg(test)]
mod tests;
