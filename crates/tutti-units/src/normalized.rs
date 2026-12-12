//! [`Normalized`], a neutral value on `0..=1`.

use crate::Unit;

/// A position on the unit interval, `0..=1`, with no meaning beyond it.
///
/// It is what a plugin parameter's normalized value and a MIDI velocity or
/// controller value scaled to `0..=1` are, before anything reads them as a
/// level, a depth or a mix. Which plain value a position stands for is the
/// reader's answer, never a formula here.
///
/// A `Normalized` is always a finite value on `0..=1`. [`new`](Self::new)
/// refuses anything else (NaN included) and so does deserializing one.
/// [`clamped`](Self::clamped) is the named saturation, for a value that
/// arrives from outside and is better pinned than dropped (automation
/// output, a plugin's own report).
///
/// Deliberately no `Deref`, no `From<f64>` and no arithmetic: those are the
/// routes by which a raw float becomes a `Normalized` without passing the
/// check.
///
/// ```
/// use tutti_units::Normalized;
///
/// assert_eq!(Normalized::new(0.25).map(Normalized::get), Some(0.25));
/// assert_eq!(Normalized::new(40.0), None);
/// assert_eq!(Normalized::clamped(40.0), Normalized::new(1.0).unwrap());
/// assert_eq!(Normalized::clamped(f64::NAN), Normalized::new(0.0).unwrap());
/// ```
#[repr(transparent)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "f64", into = "f64"))]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[unit(range(error = TryFromNormalizedError, min = 0.0, max = 1.0, neutral = 0.0), Atomic)]
pub struct Normalized(f64);

impl Normalized {
    /// How far along `done` frames of `total` are: `done / total`, pinned onto
    /// `0..=1` as [`clamped`](Self::clamped) pins it (`total == 0` reads as
    /// arrived unless `done` is 0 too, which reads as not started). The one
    /// spelling of a frame count as progress.
    #[must_use]
    pub fn from_ratio(done: crate::Samples, total: crate::Samples) -> Self {
        Self::clamped(done.get() as f64 / total.get() as f64)
    }
}
