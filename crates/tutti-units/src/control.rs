//! `Velocity`, `Bipolar`, `Normalized`, `LineRange` and `ParamId`.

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
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(range(what = "within 0..=1", valid = |raw| raw >= 0.0 && raw <= 1.0), Atomic)]
pub struct Velocity(f64);
// NOT `Scalable`: `velocity * 0.5` reads as "half as loud", which is
// exactly the amplitude confusion this type exists to prevent — the mapping
// from velocity to loudness is the instrument's, not arithmetic's. Scaling a
// performance is `Velocity::scaled`, which says what it does.
// NOT `Additive`: two velocities do not sum into a third.

impl PartialOrd for Velocity {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.0.partial_cmp(&other.0)
    }
}

impl core::fmt::Display for Velocity {
    #[inline]
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Display::fmt(&self.0, f)
    }
}

impl Unit for Velocity {
    /// Returns [`Velocity::clamped`] of `v`.
    #[inline]
    fn from_raw(v: f64) -> Self {
        Velocity::clamped(v)
    }

    #[inline]
    fn from_raw_checked(v: f64) -> Option<Self> {
        Velocity::new(v)
    }
}

impl Velocity {
    /// The softest velocity, 0.0. A note-on with this velocity is a note-off by MIDI convention.
    pub const SILENT: Velocity = Velocity(0.0);
    /// The hardest velocity, 1.0.
    pub const MAX: Velocity = Velocity(1.0);
    /// The middle velocity, 0.5, which MIDI 2.0 encodes as `0x8000`.
    pub const CENTER: Velocity = Velocity(0.5);

    /// Returns `v` limited to `0.0..=1.0`, with NaN giving [`SILENT`](Self::SILENT).
    #[inline]
    #[must_use]
    pub fn clamped(v: f64) -> Velocity {
        if v.is_nan() {
            Velocity::SILENT
        } else {
            Velocity(v.clamp(0.0, 1.0))
        }
    }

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

    /// Returns the smaller of `self` and `other`.
    #[inline]
    #[must_use]
    pub fn min(self, other: Self) -> Self {
        Self(f64::min(self.0, other.0))
    }

    /// Returns the larger of `self` and `other`.
    #[inline]
    #[must_use]
    pub fn max(self, other: Self) -> Self {
        Self(f64::max(self.0, other.0))
    }

    /// Returns `self` limited to `min..=max`.
    ///
    /// # Panics
    ///
    /// Panics if `min > max`, like `f64::clamp`.
    #[inline]
    #[must_use]
    pub fn clamp(self, min: Self, max: Self) -> Self {
        Self(f64::clamp(self.0, min.0, max.0))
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
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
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
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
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

/// The identifier a plugin gives one of its parameters.
///
/// It is the number the plugin format uses (VST3 `ParamID`, CLAP `clap_id`, AU
/// `AudioUnitParameterID`), or one made from a name with [`from_name`](Self::from_name). The
/// number has no meaning outside the plugin that issued it: ids need not be consecutive or
/// sorted, and two plugins may use the same number for unrelated parameters. A format that has
/// only a position in `0..count` (VST2) is carried by that position.
///
/// # Arithmetic
///
/// `ParamId` has no arithmetic, no `Default` and no `From<usize>`, so `id + 1` and
/// `for id in 0..n` do not compile; the examples of [`new`](Self::new) show each. Its `Ord`
/// exists so that ids can be keys of a map or a sorted list; it says nothing about the
/// parameters.
///
/// With the `serde` feature it serializes as the `u32` it wraps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(transparent)
)]
pub struct ParamId(u32);

impl ParamId {
    /// Creates a `ParamId` from the number a plugin format uses for a parameter.
    ///
    /// # Examples
    ///
    /// Each of these is a way a plain `u32` invites treating an id as a position, and none
    /// compiles for a `ParamId`:
    ///
    /// ```compile_fail
    /// # use tutti_units::ParamId;
    /// let id = ParamId::new(3);
    /// let _ = id + ParamId::new(1);
    /// ```
    /// ```compile_fail
    /// # use tutti_units::ParamId;
    /// for _id in ParamId::new(0)..ParamId::new(4) {}
    /// ```
    /// ```compile_fail
    /// # use tutti_units::ParamId;
    /// let params = ["a", "b"];
    /// let _ = params[ParamId::new(0)];
    /// ```
    /// ```compile_fail
    /// # use tutti_units::ParamId;
    /// // Id 0 is a real id (VST2's first parameter): there is no default to hold it by accident.
    /// let _ = ParamId::default();
    /// ```
    /// ```compile_fail
    /// # use tutti_units::ParamId;
    /// // A count is not an id: no `From<usize>` to make enumerate() fit.
    /// let _: ParamId = 0usize.into();
    /// ```
    ///
    /// What does compile is creating an id from a format's number, and reading it back:
    ///
    /// ```
    /// # use tutti_units::ParamId;
    /// let id = ParamId::new(0x4000_0001);
    /// assert_eq!(id.get(), 0x4000_0001);
    /// ```
    #[must_use]
    pub const fn new(id: u32) -> Self {
        Self(id)
    }

    /// Returns the number, to give back to the plugin format that issued it.
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }
}

impl ParamId {
    /// Creates an id from a name, so that the same name always gives the same id.
    ///
    /// The name is hashed with FNV-1a (32 bit, offset basis `0x811c9dc5`, prime `0x01000193`)
    /// over its UTF-8 bytes, and the hash is xor-folded to 24 bits (`h >> 24 ^ h & 0xffffff`).
    /// The id is that 24-bit hash in the upper bits and zero in the low 8 bits;
    /// [`at`](Self::at) sets the low bits.
    ///
    /// The function never changes, because a saved id is this number. Different names can give
    /// the same hash: use [`collides`](Self::collides) to check, for example in a `const`.
    ///
    /// ```
    /// use tutti_units::ParamId;
    ///
    /// const CUTOFF: ParamId = ParamId::from_name("cutoff");
    /// assert_eq!(CUTOFF.get(), 0x62f1_4b00);
    /// assert_eq!(ParamId::from_name("gain").at(3).get(), 0x5426_e503);
    /// ```
    #[must_use]
    pub const fn from_name(name: &str) -> Self {
        let bytes = name.as_bytes();
        let mut hash: u32 = 0x811c_9dc5;
        let mut i = 0;
        while i < bytes.len() {
            hash ^= bytes[i] as u32;
            hash = hash.wrapping_mul(0x0100_0193);
            i += 1;
        }
        Self(((hash >> 24) ^ (hash & 0x00ff_ffff)) << 8)
    }

    /// Returns this id with its low 8 bits set to `index`, to name the `index`th member of a
    /// group of parameters that share a name.
    ///
    /// ```
    /// use tutti_units::ParamId;
    ///
    /// let gains = ParamId::from_name("gains");
    /// assert_eq!(gains.at(0), gains);
    /// assert_eq!(gains.at(30).get() & 0xff, 30);
    /// assert_eq!(gains.at(30).get() >> 8, gains.get() >> 8);
    /// ```
    #[must_use]
    pub const fn at(self, index: u8) -> Self {
        Self((self.0 & !0xff) | index as u32)
    }

    /// Returns `true` if both ids have the same upper 24 bits, so that an id made from one name
    /// with [`at`](Self::at) can equal an id made from the other.
    ///
    /// Use it to check ids made by [`from_name`](Self::from_name); in a `const` assertion, a
    /// collision is a compile error.
    ///
    /// ```
    /// use tutti_units::ParamId;
    ///
    /// const _: () = assert!(!ParamId::from_name("cutoff").collides(ParamId::from_name("gain")));
    /// assert!(ParamId::from_name("cutoff").collides(ParamId::from_name("cutoff").at(7)));
    /// ```
    ///
    /// A pair that collides fails to compile:
    ///
    /// ```compile_fail
    /// use tutti_units::ParamId;
    ///
    /// const _: () = assert!(!ParamId::from_name("same").collides(ParamId::from_name("same")));
    /// ```
    #[must_use]
    pub const fn collides(self, other: Self) -> bool {
        self.0 >> 8 == other.0 >> 8
    }
}

impl core::fmt::Display for ParamId {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.0)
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
