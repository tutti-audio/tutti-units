//! `Velocity`, `Bipolar`, `Normalized` and `LineRange`.

#[cfg(doc)]
use crate::{Amplitude, Mix};
use crate::{Quantity, Unit};

/// How hard a note was struck or released, from 0.0 (softest) to 1.0 (hardest).
///
/// A MIDI 1.0 velocity of 0 to 127 maps to this range, and a MIDI 2.0 velocity has 16 bits of
/// resolution. The same type serves note-on and note-off velocity. `Velocity` is not a gain: it
/// is not meant to be multiplied onto a signal, because how loud a note sounds at a given
/// velocity is up to the instrument. It is not an [`Amplitude`], a [`Mix`] or a [`Bipolar`]
/// either.
///
/// A `Velocity` is always within `0.0..=1.0`. [`new`](Velocity::new) returns `None` for a value
/// outside it, NaN and the infinities included, and so does `TryFrom<f64>`;
/// [`clamped`](Velocity::clamped) limits the value instead (NaN gives 0.0), and so does
/// [`Unit::from_raw`].
///
/// # Arithmetic
///
/// `Velocity` can be compared. It has no `*` or `+`: use [`scaled`](Velocity::scaled) to make a
/// whole take softer or harder; it limits the result to the range.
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
    /// The softest velocity, 0.0. A note-on with this velocity is a note-off by MIDI convention.
    pub const SILENT: Velocity = Velocity::MIN;
    /// The middle velocity, 0.5, which MIDI 2.0 encodes as `0x8000`.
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

/// An amount between -1.0 and 1.0, such as the depth of a modulation or a pitch bend.
///
/// A negative amount inverts the effect: an LFO at depth -1.0 is the same shape upside down.
/// [`new`](Bipolar::new) returns `None` for NaN, an infinity or a value outside the range, and
/// so does `TryFrom<f64>`; [`clamped`](Bipolar::clamped) limits the value instead, and so does
/// [`Unit::from_raw`].
///
/// # Arithmetic
///
/// `Bipolar` can be negated and compared. It has no `+` or `*`, because the result could leave
/// the range: do the arithmetic on the `f64` and call `new` or `clamped`.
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
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(min = -1.0, max = 1.0, neutral = 0.0), Atomic)]
pub struct Bipolar(f64);

// NOT `Additive` and NOT `Scalable`: a sum or a scaled amount can leave
// `-1..=1`. Do the arithmetic on the raw number and call `new` (or
// `clamped`, where saturating is meant).
impl Bipolar {}

/// A value between 0.0 and 1.0 inclusive, for example a parameter's position between its
/// minimum and its maximum, or a MIDI controller value scaled to that range.
///
/// [`new`](Normalized::new) returns `None` for a value outside the range or NaN, and so does
/// deserializing; [`clamped`](Normalized::clamped) limits the value instead (NaN becomes 0.0).
/// `Normalized` has no arithmetic and no `From<f64>`, so that a number cannot become one
/// without being checked.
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
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(min = 0.0, max = 1.0, neutral = 0.0), Atomic)]
pub struct Normalized(f64);

impl Normalized {
    /// Returns `done / total` as a `Normalized`, limited to `0.0..=1.0`.
    ///
    /// If `total` is zero the result is 1.0, or 0.0 if `done` is also zero.
    ///
    /// ```
    /// use tutti_units::{Normalized, Samples};
    /// assert_eq!(Normalized::from_ratio(Samples::new(1), Samples::new(4)), Normalized::new(0.25).unwrap());
    /// assert_eq!(Normalized::from_ratio(Samples::new(5), Samples::new(4)), Normalized::new(1.0).unwrap());
    /// ```
    #[must_use]
    pub fn from_ratio(done: crate::Samples, total: crate::Samples) -> Self {
        Self::clamped(done.get() as f64 / total.get() as f64)
    }
}

/// An inclusive range `start..=end` of values of one unit, where either end may be infinite.
///
/// [`new`](LineRange::new) returns `None` if an end is NaN or if `start` is greater than `end`,
/// so limiting a value to a `LineRange` never panics. An infinite end puts no limit on that
/// side. For a section of a piece that repeats, see [`LoopRange`](crate::LoopRange).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineRange<U> {
    start: U,
    end: U,
}

/// Deserializes a `(start, end)` pair.
///
/// # Errors
///
/// Returns an error if the input is not a pair of `U`, or if [`LineRange::new`] returns `None`
/// for it.
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl<'de, U: Quantity + serde::Deserialize<'de>> serde::Deserialize<'de> for LineRange<U> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (start, end) = <(U, U) as serde::Deserialize>::deserialize(deserializer)?;
        Self::new(start, end).ok_or_else(|| {
            serde::de::Error::custom(
                "a line range has neither end NaN and its start at most its end",
            )
        })
    }
}

/// Serializes as a `(start, end)` pair.
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl<U: serde::Serialize> serde::Serialize for LineRange<U> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        (&self.start, &self.end).serialize(serializer)
    }
}

impl<U: Quantity> LineRange<U> {
    /// Returns the range `start..=end`, or `None` if either end is NaN or `start` is greater
    /// than `end`.
    ///
    /// ```
    /// use tutti_units::{Hz, LineRange};
    ///
    /// assert!(LineRange::new(Hz::new(20.0), Hz::new(20_000.0)).is_some());
    /// assert!(LineRange::new(Hz::new(f64::NEG_INFINITY), Hz::new(1.0)).is_some());
    /// assert!(LineRange::new(Hz::new(f64::NAN), Hz::new(1.0)).is_none());
    /// assert!(LineRange::new(Hz::new(2.0), Hz::new(1.0)).is_none());
    /// ```
    #[must_use]
    pub fn new(start: U, end: U) -> Option<Self> {
        // `start <= end` is false when either end is NaN.
        (start.get() <= end.get()).then_some(Self { start, end })
    }

    /// Returns the lowest value of the range.
    #[inline]
    #[must_use]
    pub fn start(self) -> U {
        self.start
    }

    /// Returns the highest value of the range.
    #[inline]
    #[must_use]
    pub fn end(self) -> U {
        self.end
    }
}

/// What a domain deliberately lacks is as load-bearing as what it has. Each omitted
/// operator below is a `compile_fail` example, so adding the operator fails a test.
///
/// - `Bipolar + Bipolar`, `Bipolar * f64`: a sum or a scaled amount can leave `-1..=1`. Do the arithmetic on the raw number and call `Bipolar::new` (or `clamped`). `Neg` stays: the other sign of an amount is in range.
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
/// - `Velocity * f64`: `scaled`, which clamps. The bare operator reads as half as loud, and velocity to loudness is the instrument's mapping, not arithmetic's: a patch may be louder at low velocity.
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
/// - `Velocity` is not an `Amplitude`, even though the ranges coincide: `sample * velocity` is not just meaningless but plausible, since it compiles as a volume dip and sounds like a quiet note.
///
/// ```compile_fail,E0277
/// use tutti_units::{Amplitude, Velocity};
/// let _: Amplitude = Velocity::new(0.5).into();
/// ```
///
/// - `From<raw> for Unit`, `From<Unit> for raw`, so `.into()` between a unit and its bare number: a bare float must not become a unit unnamed at the call site, and a unit must not leave as a float by an `.into()` that hides which quantity it was. Build with `new`, read with `get` (generic code: the `Unit` trait's `from_raw` / `Quantity::get`).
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
