//! Control values: `Velocity`, `Bipolar` and `Normalized`, the `LineRange` a value is held to and
//! the `ParamId` that names a parameter.

#[cfg(doc)]
use crate::{Amplitude, Mix};
use crate::{Quantity, Unit};

/// How hard a note was struck or released, `0..1`.
///
/// Normalized rather than a 7-bit code because MIDI 2.0's field is 16-bit:
/// storing `u8` would quantize to 128 steps permanently, and the widening
/// back out is not a multiply. Note-on and note-off velocity are the same quantity, which is why one type serves
/// both.
///
/// **Not an [`Amplitude`](crate::Amplitude)**, despite `0..1` and the temptation. A velocity
/// is never multiplied onto a signal: it selects a sample layer, sets an
/// envelope's peak, and opens a filter — a synth may be *louder* at low
/// velocity if that is how it is programmed. Giving it a gain's algebra
/// would license `sample * velocity`, silently turning a soft note into a
/// volume dip.
///
/// **Not a [`Mix`](crate::Mix)**: nothing is being blended, and a crossfade
/// position (a linear interpolation's `t`) is meaningless here. **Not a [`Bipolar`](crate::Bipolar)**: that
/// is bipolar, and there is no such thing as negative velocity.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(Ordered, Bounded, Atomic)]
pub struct Velocity(f64);
// NOT `Scalable`: `velocity * 0.5` reads as "half as loud", which is
// exactly the amplitude confusion this type exists to prevent — the mapping
// from velocity to loudness is the instrument's, not arithmetic's. Scaling a
// performance is `Velocity::scaled`, which says what it does.
// NOT `Additive`: two velocities do not sum into a third.

impl Velocity {
    /// Silence — a note-on at zero velocity is a note-off by MIDI convention.
    pub const SILENT: Velocity = Velocity(0.0);
    /// The hardest strike.
    pub const MAX: Velocity = Velocity(1.0);
    /// MIDI 2.0's center code (`0x8000`) — mezzo-forte, and the value a
    /// controller sending no velocity data should be treated as.
    pub const CENTER: Velocity = Velocity(0.5);

    /// Constrain into `0..=1`. A NaN stays NaN, where a range-checked type's `clamped` maps it to
    /// the neutral.
    #[inline]
    #[must_use]
    pub fn clamped(v: f64) -> Velocity {
        Velocity(v).clamp(Self::SILENT, Self::MAX)
    }

    /// Scale a whole performance's dynamics, staying in range.
    ///
    /// The named replacement for the omitted `Mul<f64>`: this is the one
    /// operation that is genuinely a rescale (a "soften the take" edit), and
    /// naming it keeps the *loudness* reading — which is the instrument's job,
    /// not arithmetic's — from being spelled the same way.
    #[inline]
    #[must_use]
    pub fn scaled(self, factor: f64) -> Velocity {
        Velocity::clamped(self.0 * factor)
    }
}

/// A signed amount, `-1..=1`: the depth of a modulation route, a pitch
/// bend, or the value of a control with no target of its own, such as a
/// macro's position.
///
/// Signed on purpose: a negative amount inverts, so an LFO at a depth of
/// [`MIN`](Self::MIN) is the same shape phase-flipped. That is the whole
/// reason this is not just an [`Amplitude`], and the reason it has a sign
/// where `Mix` and `Feedback` do not. It negates (`-x` is the same amount
/// the other way) and orders.
///
/// **Range-checked**: [`new`](Self::new) refuses NaN, the infinities and
/// anything outside `-1..=1`, and so do `TryFrom<f64>` and serde.
/// [`clamped`](Self::clamped) is the one
/// saturating constructor; [`Unit::from_raw`] is it too, since a parameter
/// cell holds any float.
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

/// A position on the unit interval, `0..=1`, with no meaning beyond it.
///
/// It is what a parameter's normalized value and a MIDI velocity or
/// controller value scaled to `0..=1` are, before anything reads them as a
/// level, a depth or a mix. Which plain value a position stands for is the
/// reader's answer, never a formula here.
///
/// A `Normalized` is always a finite value on `0..=1`. [`new`](Self::new)
/// refuses anything else (NaN included) and so does deserializing one.
/// [`clamped`](Self::clamped) is the named saturation, for a value that
/// arrives from outside and is better pinned than dropped (automation
/// output, a value an outside source reports).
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
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(range(min = 0.0, max = 1.0, neutral = 0.0), Atomic)]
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

/// The range a line value is held to: `start..=end` in the unit `U`, either end
/// possibly infinite.
///
/// Neither end is NaN and `start <= end` ([`new`](Self::new) refuses what is
/// not), so a clamp by it cannot panic or yield NaN, and an infinite end is no
/// clamp on that side.
///
/// A region of the beat axis a playhead loops over is a [`LoopRange`](crate::LoopRange): beats,
/// finite and never empty.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineRange<U> {
    start: U,
    end: U,
}

/// Reads `(start, end)` through [`LineRange::new`], so a document cannot hold a range it refuses.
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

/// Writes the pair `(start, end)`.
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl<U: serde::Serialize> serde::Serialize for LineRange<U> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        (&self.start, &self.end).serialize(serializer)
    }
}

impl<U: Quantity> LineRange<U> {
    /// `start..=end`, or `None` when either end is NaN or `start` exceeds `end`.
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

    /// The lowest value.
    #[inline]
    #[must_use]
    pub fn start(self) -> U {
        self.start
    }

    /// The highest value.
    #[inline]
    #[must_use]
    pub fn end(self) -> U {
        self.end
    }
}

/// An opaque parameter id: the number a plugin format gives a parameter (VST3 `ParamID`, CLAP
/// `clap_id`, AU `AudioUnitParameterID`), or one made from a name with [`from_name`](Self::from_name), a
/// stable way to mint one. [`at`](Self::at) and [`collides`](Self::collides) work on the
/// second kind.
///
/// **Opaque.** The number means something only to whoever issued it: plenty of issuers derive
/// it from a hash of the parameter name. It is not an index, not dense, not ordered, and two
/// issuers may use the same number for unrelated parameters.
///
/// That is the whole reason this is a newtype rather than a `u32`: the type has
/// no algebra, deliberately. There is no `Add`, no `From<usize>`, no `Step`, so
/// `id + 1` and `for id in 0..n` do not compile. A `u32` in a struct field
/// invites exactly those.
///
/// A format that has no id of its own, only a position in `[0, count)` (VST2's parameter), is
/// carried by that position, and the type's algebra is still absent for it: a caller holding a
/// `ParamId` does not know where it came from, and must not rely on the position.
///
/// [`Ord`] is derived and is arbitrary-but-total, for map keys and binary
/// search only (AU's parameter-bounds table sorts by it on the load path). A
/// comparison between two ids carries no meaning about the parameters; do not
/// read one as "earlier" or "lower".
///
/// Serializes as the bare `u32` it wraps — conversion happens where a format's
/// number enters, via [`new`](Self::new) / [`get`](Self::get).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(transparent)
)]
pub struct ParamId(u32);

impl ParamId {
    /// Wraps a format-native parameter id.
    ///
    /// The absent algebra is the point, so it is pinned here rather than only
    /// asserted in the type's docs — each of these is a way a `u32` field
    /// invites treating an opaque id as a position:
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
    /// What *does* compile is the deliberate crossing at a format boundary:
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

    /// Returns the underlying number, for handing back to the format that
    /// issued it.
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }
}

impl ParamId {
    /// The id a declared param's name hashes to, with lane 0.
    ///
    /// The name is hashed with FNV-1a (32 bit, offset basis `0x811c9dc5`, prime `0x01000193`) over
    /// its UTF-8 bytes, and the hash is xor-folded to 24 bits (`h >> 24 ^ h & 0xffffff`). The id is
    /// that 24-bit hash in the high bits and the lane in the low 8 bits, so `from_name(name)` has lane 0
    /// and [`at`](Self::at) picks another.
    ///
    /// The function is part of the id's contract: a saved id is this number, so it never changes.
    /// Two names can fold to the same 24 bits; [`collides`](Self::collides) tests for that, and
    /// code that declares several ids asserts it in a `const`.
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

    /// The id with its low 8 bits set to `index`: lane `index` of a counted param, whose rows
    /// share the name's 24-bit hash.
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

    /// Whether the two ids share a 24-bit hash, so that no lane of one can be told from a lane
    /// of the other.
    ///
    /// It is the check for ids made by [`from_name`](Self::from_name): a declaration asserts it per pair in a
    /// `const`, so a collision is a compile error.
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
