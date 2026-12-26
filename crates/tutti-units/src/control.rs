//! `Velocity`, `Bipolar` and `Normalized`.

use crate::Unit;
#[cfg(doc)]
use crate::{Amplitude, Mix};

/// How hard a note was struck or released, from 0.0 (softest) to 1.0 (hardest).
///
/// Create one with [`Velocity::new`], which returns `None` outside `0.0..=1.0`, NaN and infinity
/// included. The same type serves note-on and note-off.
///
/// A MIDI 1.0 velocity of 0 to 127 maps to this range, and a MIDI 2.0 velocity has 16 bits of
/// resolution.
///
/// # Examples
///
/// ```
/// use tutti_units::Velocity;
///
/// assert_eq!(Velocity::new(0.5), Some(Velocity::CENTER));
/// assert_eq!(Velocity::new(1.5), None);
/// assert!(Velocity::SILENT < Velocity::MAX);
/// ```
///
/// # Not a volume
///
/// How loud a note sounds at a given velocity is up to the instrument, so a `Velocity` is not
/// meant to be multiplied onto a signal. It is not an [`Amplitude`], a [`Mix`] or a [`Bipolar`].
///
/// [`clamped`](Velocity::clamped) moves a value into the range (NaN gives 0.0), and so does
/// [`Unit::from_raw`]. `TryFrom<f64>` refuses what `new` refuses.
///
/// # Arithmetic
///
/// `Velocity` can be compared. It has no `*` or `+`: use [`scaled`](Velocity::scaled) to make a
/// whole performance softer or harder.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(min = 0.0, max = 1.0), Atomic)]
pub struct Velocity(f64);
// NOT `Scalable`: `velocity * 0.5` reads as "half as loud", which is
// exactly the amplitude confusion this type exists to prevent — the mapping
// from velocity to loudness is the instrument's, not arithmetic's. Scaling a
// performance is `Velocity::scaled`, which says what it does.
// NOT `Additive`: two velocities do not sum into a third.

impl Velocity {
    /// The softest velocity, 0.0.
    ///
    /// In MIDI 1.0, a note-on with a velocity of 0 means note-off.
    pub const SILENT: Velocity = Velocity::MIN;
    /// The middle velocity, 0.5, which MIDI 2.0 writes as `0x8000`.
    pub const CENTER: Velocity = Velocity(0.5);

    /// Returns this velocity multiplied by `factor`, limited to `0.0..=1.0`: a product past
    /// either end is that end, and a NaN product is 0.0.
    ///
    /// Use it to make a whole take softer or harder.
    ///
    /// ```
    /// use tutti_units::Velocity;
    /// let loud = Velocity::new(0.8).unwrap();
    /// assert_eq!(loud.scaled(0.5), Velocity::new(0.4).unwrap());
    /// assert_eq!(loud.scaled(2.0), Velocity::MAX);
    /// assert_eq!(loud.scaled(f64::NAN), Velocity::SILENT);
    /// ```
    #[inline]
    #[must_use]
    pub fn scaled(self, factor: f64) -> Velocity {
        Velocity::clamped(self.0 * factor)
    }
}

/// An amount from -1.0 to 1.0, such as the depth of a modulation or a pitch bend.
///
/// A negative amount inverts the effect: a low-frequency oscillator at depth -1.0 has the same
/// shape upside down. Create one with [`Bipolar::new`], which returns `None` outside the range,
/// NaN and infinity included.
///
/// # Examples
///
/// ```
/// use tutti_units::Bipolar;
///
/// assert_eq!(Bipolar::new(0.25).map(Bipolar::get), Some(0.25));
/// assert_eq!(Bipolar::new(1.5), None);
/// assert_eq!(-Bipolar::MAX, Bipolar::MIN);
/// assert_eq!(Bipolar::clamped(1.5), Bipolar::MAX);
/// ```
///
/// # Other ways to create one
///
/// [`clamped`](Bipolar::clamped) moves a value into the range, and so does [`Unit::from_raw`].
/// `TryFrom<f64>` refuses what `new` refuses.
///
/// # Arithmetic
///
/// `Bipolar` can be negated and compared. It has no `+` or `*`, because the result could leave the
/// range: do the arithmetic on the `f64` and call `new` or `clamped`.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(min = -1.0, max = 1.0, neutral = 0.0), Atomic)]
pub struct Bipolar(f64);

// NOT `Additive` and NOT `Scalable`: a sum or a scaled amount can leave
// `-1..=1`. Do the arithmetic on the raw number and call `new` (or
// `clamped`, where saturating is meant).
impl Bipolar {}

/// A value from 0.0 to 1.0, such as where a knob stands between its two ends.
///
/// It also serves for a MIDI controller value scaled to this range. Create one with
/// [`Normalized::new`], which returns `None` outside the range or for NaN.
///
/// # Examples
///
/// ```
/// use tutti_units::Normalized;
///
/// assert_eq!(Normalized::new(0.25).map(Normalized::get), Some(0.25));
/// assert_eq!(Normalized::new(40.0), None);
/// assert_eq!(Normalized::clamped(40.0), Normalized::new(1.0).unwrap());
/// assert_eq!(Normalized::clamped(f64::NAN), Normalized::new(0.0).unwrap());
/// ```
///
/// # Checking
///
/// [`clamped`](Normalized::clamped) moves a value into the range instead (NaN becomes 0.0).
/// Deserializing refuses what `new` refuses. There is no arithmetic and no `From<f64>`, so a
/// number cannot become a `Normalized` without being checked.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(min = 0.0, max = 1.0, neutral = 0.0), Atomic)]
pub struct Normalized(f64);

impl Normalized {
    /// Returns how much of `total` is `done`, as a value from 0.0 to 1.0.
    ///
    /// A `done` larger than `total` gives 1.0. If `total` is zero the result is 1.0, or 0.0 if
    /// `done` is also zero.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_units::{Normalized, Samples};
    ///
    /// assert_eq!(Normalized::from_ratio(Samples::new(1), Samples::new(4)), Normalized::new(0.25).unwrap());
    /// assert_eq!(Normalized::from_ratio(Samples::new(5), Samples::new(4)), Normalized::new(1.0).unwrap());
    /// ```
    #[must_use]
    pub fn from_ratio(done: crate::Samples, total: crate::Samples) -> Self {
        Self::clamped(done.get() as f64 / total.get() as f64)
    }
}

/// What a domain deliberately lacks is as load-bearing as what it has. Each omitted
/// operator below is a `compile_fail` example, so adding the operator fails a test.
///
/// - `Bipolar + Bipolar`, `Bipolar * f64`: a sum or a scaled amount can leave `-1..=1`. Do the
///   arithmetic on the raw number and call `Bipolar::new` (or `clamped`). `Neg` stays: the other
///   sign of an amount is in range.
///
/// ```compile_fail,E0369
/// use tutti_units::Bipolar;
/// let _ = Bipolar::new(0.5).unwrap() + Bipolar::new(0.25).unwrap();
/// ```
///
/// ```compile_fail,E0369
/// use tutti_units::Bipolar;
/// let _ = Bipolar::new(0.5).unwrap() * 0.5;
/// ```
///
/// - `Velocity * f64`: `scaled`, which clamps. The bare operator reads as half as loud, and
///   velocity to loudness is the instrument's mapping, not arithmetic's: a patch may be louder at
///   low velocity.
///
/// ```compile_fail,E0369
/// use tutti_units::Velocity;
/// let _ = Velocity::new(0.5) * 0.5;
/// ```
///
/// - `Velocity + Velocity`: two strikes do not sum into a harder one.
///
/// ```compile_fail,E0369
/// use tutti_units::Velocity;
/// let _ = Velocity::new(0.5) + Velocity::new(0.25);
/// ```
///
/// - `Velocity` is not an `Amplitude`, even though the ranges coincide: `sample * velocity` is not
///   just meaningless but plausible, since it compiles as a volume dip and sounds like a quiet
///   note.
///
/// ```compile_fail,E0277
/// use tutti_units::{Amplitude, Velocity};
/// let _: Amplitude = Velocity::new(0.5).into();
/// ```
///
/// - `From<raw> for Unit`, `From<Unit> for raw`, so `.into()` between a unit and its bare number: a
///   bare float must not become a unit unnamed at the call site, and a unit must not leave as a
///   float by an `.into()` that hides which quantity it was. Build with `new`, read with `get`
///   (generic code: the `Unit` trait's `from_raw` / `Quantity::get`).
///
/// ```compile_fail,E0277
/// use tutti_units::Velocity;
/// let _: Velocity = 1.0_f64.into();
/// ```
///
/// ```compile_fail,E0277
/// use tutti_units::Velocity;
/// let _: f64 = Velocity::new(0.5).into();
/// ```
#[cfg(doctest)]
struct OmittedControlOperators;

#[cfg(test)]
mod tests;
