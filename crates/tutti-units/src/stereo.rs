//! Stereo placement and blend: `Pan`, `Balance`, `StereoWidth`, `Spread` and `Mix`.

use crate::{Amplitude, Unit};
#[cfg(doc)]
use crate::{Azimuth, Bipolar};

/// Position on the left/right axis, `-1..1`. `-1` is hard left, `0`
/// center, `+1` hard right.
///
/// A *position*, like [`Azimuth`] — but on a segment rather than a circle,
/// so it saturates at the ends instead of wrapping, and unlike `Azimuth`
/// it orders (left really is less than right).
///
/// A control a caller sets, not a measured left/right balance of a signal. A
/// balance control on a stereo pair is [`Balance`].
///
/// Distinct from [`Bipolar`]: a pan position and a modulation amount are
/// different quantities that happen to share a range.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(range(error = TryFromPanError, min = -1.0, max = 1.0, neutral = 0.0), Atomic)]
pub struct Pan(f64);
// NOT `Scalable`: half of a pan position is not a pan position — the
// same argument `Mix` makes. Moving a source is `Azimuth::lerp_shortest`'s
// job on the circle, and interpolation here is a blend of the raw values, not a `*`.
// NOT `Additive`: two pan positions do not sum into a third.

impl Pan {
    /// Hard left.
    pub const LEFT: Pan = Pan::MIN;
    /// Hard right.
    pub const RIGHT: Pan = Pan::MAX;
}

/// A stereo balance, `-1..1`: `-1` keeps only the left channel, `0` both at
/// unity, `+1` only the right.
///
/// A control on a signal that is already a left/right pair. It attenuates
/// the side it moves away from and never boosts the other, so its centre is
/// exactly unity, where a panner's equal-power law reads -3 dB on each
/// side, and it holds no power constant. A [`Pan`] places a source with a
/// panner's law; the two are distinct types and there is no conversion
/// between them.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(range(error = TryFromBalanceError, min = -1.0, max = 1.0, neutral = 0.0), Atomic)]
pub struct Balance(f64);
// NOT `Scalable` / `Additive`: a position on a segment, as `Pan` is; half a
// balance is not a balance, and two do not sum.

impl Balance {
    /// Only the left channel.
    pub const LEFT: Balance = Balance::MIN;
    /// Only the right channel.
    pub const RIGHT: Balance = Balance::MAX;

    /// The `(left, right)` amplitudes of the linear balance law:
    /// `left = min(1, 1 - b)`, `right = min(1, 1 + b)`. `(1, 1)` at centre,
    /// `(1, 0)` at [`LEFT`](Self::LEFT), `(0, 1)` at [`RIGHT`](Self::RIGHT).
    /// Neither side exceeds unity.
    #[inline]
    #[must_use]
    pub fn gains(self) -> (Amplitude, Amplitude) {
        let b = self.0;
        (
            Amplitude::new((1.0 - b).min(1.0)),
            Amplitude::new((1.0 + b).min(1.0)),
        )
    }
}

/// Mid/side stereo width, `0..=12`. `0` collapses to mono, `1` leaves the image
/// unchanged, and above `1` widens it past the source.
///
/// The ceiling `12` is the widest figure a stereo widener produces: a panner spreading a source
/// over `180` degrees in steps of `15`. A width above it is not a width, and
/// [`new`](Self::new) refuses it; [`clamped`](Self::clamped) (`Unit::from_raw`) saturates,
/// a NaN reading the neutral `1`.
///
/// Not an [`Amplitude`] despite the matching range: it scales the *side*
/// component against the mid, so it reshapes the stereo image rather than
/// making the signal louder. Typing it as a gain would invite it into
/// signal multiplications where it does not belong.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(range(error = TryFromStereoWidthError, min = 0.0, max = 12.0, neutral = 1.0), Atomic)]
pub struct StereoWidth(f64);

impl StereoWidth {
    /// Collapsed to mono.
    pub const MONO: StereoWidth = StereoWidth::MIN;
}

/// Spatial diffusion, `0..1`: how widely a point source is smeared across
/// a speaker array. 0 is a point, 1 is fully diffuse.
///
/// Not a [`Mix`] — it blends no pair of signals; it is a geometric
/// property of the panning solution, and the VBAP panner consumes it as
/// such. Sharing `Mix`'s range is not sharing its meaning.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(range(error = TryFromSpreadError, min = 0.0, max = 1.0, neutral = 0.0), Atomic)]
pub struct Spread(f64);

impl Spread {
    /// A point source — no diffusion.
    pub const POINT: Spread = Spread::MIN;
    /// Fully diffuse across the array.
    pub const DIFFUSE: Spread = Spread::MAX;
}

/// A blend position between two signals, `0..=1`: `0` is all of the first
/// signal (the input, as it was before the processor: the "dry" end), `1` all of
/// the second (the processor's output: the "wet" end). In between is
/// `first * (1 - mix) + second * mix`, a linear interpolation.
///
/// Blending a processor this way mixes its output with its own input delayed by the
/// processor's declared latency, so the two stay aligned.
///
/// A *position on a scale*, not a magnitude — which is why it does not
/// scale: half of a 50% blend is not a meaningful quantity, and
/// `mix * 0.5` reads like it dims the wet signal when it actually moves
/// the crossfade point.
///
/// It is also a position on a `0..=1` scale among a processor's own settings,
/// not only between dry and wet (a reverb's diffusion or size, which each
/// algorithm maps onto its scale).
///
/// **Range-checked**: [`new`](Self::new) refuses NaN, the infinities and
/// anything outside `0..=1`, and so do `TryFrom<f64>` and serde.
/// [`Unit::from_raw`] is the one saturating
/// constructor, since a parameter cell holds any float: a NaN reads
/// [`WET`](Self::WET), the default.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(range(error = TryFromMixError, min = 0.0, max = 1.0, neutral = 1.0), Atomic)]
pub struct Mix(f64);
// NOT `Scalable` / `Additive`: see the type doc. Two blends
// summing to 1.4 is off the end of the crossfade.

impl Mix {
    /// All of the first signal and none of the second: the input as it was
    /// before the processor (a processor at `DRY` writes its aligned input, what a
    /// bypass writes) and none of the processor's output. The studio's "dry".
    pub const DRY: Mix = Mix::MIN;
    /// All of the second signal and none of the first: the processor's output and
    /// none of the input (a processor at `WET` is the processor as it is, with
    /// nothing blended). The studio's "wet".
    pub const WET: Mix = Mix::MAX;
}

/// What a domain deliberately lacks is as load-bearing as what it has. Each omitted
/// operator below is a `compile_fail` example, so adding the operator fails a test.
///
/// - `Mix + Mix`, `Mix * f64`, `-Mix`: a blend position does not compose, scale or negate (the derive emits `Neg` only for a symmetric range); half of a crossfade point is not a crossfade point.
///
/// ```compile_fail,E0369
/// use tutti_units::Mix;
/// let _ = Mix::new(0.5).unwrap() + Mix::new(0.25).unwrap();
/// ```
///
/// ```compile_fail,E0369
/// use tutti_units::Mix;
/// let _ = Mix::new(0.5).unwrap() * 0.5;
/// ```
///
/// ```compile_fail,E0600
/// use tutti_units::Mix;
/// let _ = -Mix::new(0.5).unwrap();
/// ```
///
/// - `Pan * f64`, `Pan + Pan`: a position on a segment, so the same argument `Mix` makes: half a pan position is not a pan position, and two of them do not sum. Interpolation is a blend of the raw positions (`a (1 - t) + b t`), not a `*`.
///
/// ```compile_fail,E0369
/// use tutti_units::Pan;
/// let _ = Pan::new(0.5).unwrap() * 0.5;
/// ```
///
/// ```compile_fail,E0369
/// use tutti_units::Pan;
/// let _ = Pan::new(0.5).unwrap() + Pan::new(0.25).unwrap();
/// ```
///
/// - `Balance * f64`, `Balance + Balance`: a position on a segment, as `Pan` is. There is no `From` between `Balance` and `Pan`: a balance only attenuates, a pan places a source.
///
/// ```compile_fail,E0369
/// use tutti_units::Balance;
/// let _ = Balance::new(0.5).unwrap() * 0.5;
/// ```
///
/// ```compile_fail,E0369
/// use tutti_units::Balance;
/// let _ = Balance::new(0.5).unwrap() + Balance::new(0.25).unwrap();
/// ```
///
/// ```compile_fail,E0277
/// use tutti_units::{Balance, Pan};
/// let _: Pan = Balance::new(0.5).unwrap().into();
/// ```
///
/// - `From<raw> for Unit`, `From<Unit> for raw`, so `.into()` between a unit and its bare number: a bare float must not become a unit unnamed at the call site, and a unit must not leave as a float by an `.into()` that hides which quantity it was. Build with `new`, read with `get` (generic code: the `Unit` trait's `from_raw` / `Quantity::get`).
///
/// ```compile_fail,E0277
/// use tutti_units::Pan;
/// let _: Pan = 1.0_f64.into();
/// ```
#[cfg(doctest)]
struct OmittedStereoOperators;

#[cfg(test)]
mod tests;
