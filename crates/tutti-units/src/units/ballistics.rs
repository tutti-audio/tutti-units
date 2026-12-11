// Ballistics: the attack and release of a one-pole follower.

use super::*;

/// The attack and release times of a follower on a quantity that rises toward a target and
/// falls back: a meter's face, a spectrum's averaging, a compressor's gain.
///
/// Both times are finite and not negative; [`new`](Self::new) refuses anything else. A time of 0
/// is instant. The pair is the times only: the one-pole step each follower runs is its own.
///
/// ```
/// use tutti_units::{Ballistics, Seconds};
///
/// let meter = Ballistics::new(Seconds::new(0.01), Seconds::new(0.1)).unwrap();
/// assert!(meter.attack() < meter.release(), "the meter rises faster than it falls");
/// assert!(Ballistics::new(Seconds::new(-1.0), Seconds::new(0.1)).is_none());
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(try_from = "(f64, f64)", into = "(f64, f64)")
)]
pub struct Ballistics {
    attack: Seconds,
    release: Seconds,
}

/// A time that is finite and not negative.
fn valid(t: Seconds) -> bool {
    t.get().is_finite() && t.get() >= 0.0
}

impl Ballistics {
    /// The pair of `attack` and `release`, or `None` when either is negative, NaN or infinite.
    /// Never clamps.
    #[inline]
    #[must_use]
    pub fn new(attack: Seconds, release: Seconds) -> Option<Self> {
        if valid(attack) && valid(release) {
            Some(Self { attack, release })
        } else {
            None
        }
    }

    /// The time a rising quantity takes to close `1 - 1/e` of the gap.
    #[inline]
    #[must_use]
    pub fn attack(self) -> Seconds {
        self.attack
    }

    /// The time a falling quantity takes to close `1 - 1/e` of the gap.
    #[inline]
    #[must_use]
    pub fn release(self) -> Seconds {
        self.release
    }
}

/// The wire form of [`Ballistics`] is the pair `(attack, release)` in seconds, read back
/// through [`Ballistics::new`], so a document cannot hold a refused time.
#[cfg(feature = "serde")]
impl From<Ballistics> for (f64, f64) {
    fn from(b: Ballistics) -> Self {
        (b.attack.get(), b.release.get())
    }
}

#[cfg(feature = "serde")]
impl TryFrom<(f64, f64)> for Ballistics {
    type Error = &'static str;

    fn try_from((attack, release): (f64, f64)) -> Result<Self, Self::Error> {
        Self::new(Seconds::new(attack), Seconds::new(release))
            .ok_or("an attack and release must be finite and not negative")
    }
}

#[cfg(test)]
mod tests;
