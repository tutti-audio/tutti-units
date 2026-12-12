//! Direction, distance and the speed of sound.

use crate::{Radians, Seconds, Unit};

/// A bearing on the horizontal circle, in degrees. 0 = front, positive =
/// counter-clockwise, canonical range `-180..180`.
///
/// A *wrapping* coordinate. There is no ordering (`Azimuth::new(170) <
/// Azimuth::new(-170)` is a meaningless question — they are 20 degrees apart)
/// and no `clamp` (constraining a bearing to a range is what
/// [`wrap`](Self::wrap) does correctly and what a saturating clamp does
/// wrongly). Displacements are [`ArcDegrees`].
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(Default, Signed, Circular, Atomic)]
pub struct Azimuth(f64);
// `Neg` is meaningful — mirroring a bearing across the front axis, which is how
// a left/right flip is expressed. Everything else is a named method:
// ordering and `clamp` are traps on a circle (see the type doc), and `+`/`-`
// belong to `ArcDegrees` via `rotate_by` / `shortest_arc_to`.

impl Azimuth {
    /// Directly ahead.
    pub const FRONT: Azimuth = Azimuth(0.0);

    /// The equivalent bearing in the canonical `-180..180` range, half-open at
    /// 180, for every finite input. NaN and the infinities give NaN.
    ///
    /// This is the operation a saturating `clamp` gets wrong: 190 degrees is
    /// 170 degrees to the *right* (`-170`), not the extreme left (`180`).
    /// Uses `rem_euclid`, not `%` — plain `%` preserves the dividend's sign, so
    /// it leaves negative inputs outside the range it is supposed to enforce.
    /// A bearing a hair under `-180` makes `rem_euclid` round up to 360; it
    /// lands on the largest bearing under 180 instead.
    #[inline]
    #[must_use]
    pub fn wrap(self) -> Azimuth {
        let r = crate::maths::rem_euclid_f64(self.0 + 180.0, 360.0);
        Azimuth((if r >= 360.0 { 360.0_f64.next_down() } else { r }) - 180.0)
    }

    /// The shortest signed rotation from `self` to `to`, in `-180..180`: a
    /// half turn is `-180`, as [`wrap`](Self::wrap) is half-open.
    ///
    /// The replacement for `to - self`. A plain subtraction across the seam
    /// gives the long way around: from 170 to -170 it reports -340 degrees
    /// rather than the correct +20.
    #[inline]
    #[must_use]
    pub fn shortest_arc_to(self, to: Azimuth) -> ArcDegrees {
        ArcDegrees(Azimuth(to.0 - self.0).wrap().0)
    }

    /// Rotate by a signed arc, wrapping. The replacement for `+`.
    #[inline]
    #[must_use]
    pub fn rotate_by(self, arc: ArcDegrees) -> Azimuth {
        Azimuth(self.0 + arc.0).wrap()
    }

    /// Interpolate toward `to` along the *short* arc, `t` in `0..=1`.
    ///
    /// The replacement for `a + (b - a) * t`, which takes the long way around
    /// the seam and is audible as a panner sweeping the wrong direction.
    #[inline]
    #[must_use]
    pub fn lerp_shortest(self, to: Azimuth, t: f64) -> Azimuth {
        self.rotate_by(self.shortest_arc_to(to) * t)
    }
}

impl From<Azimuth> for Radians {
    #[inline]
    fn from(a: Azimuth) -> Radians {
        Radians::new(a.0.to_radians())
    }
}

/// Height above the horizontal plane, in degrees, `-90..=90`. `-90` = directly below,
/// `0` = level, `+90` = directly overhead.
///
/// A *saturating* coordinate, and this is the whole reason it is a separate
/// type from [`Azimuth`]. The poles are endpoints, not a seam: tilting past
/// straight up does not continue over the top and come out behind you at
/// this layer, it stops. So ordering and `clamp` — traps on a circle — are
/// exactly right here. [`new`](Self::new) refuses a value past a pole;
/// [`clamped`](Self::clamped) (`Unit::from_raw`) saturates, a NaN reading level.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(range(error = TryFromElevationError, min = -90.0, max = 90.0, neutral = 0.0), Atomic)]
pub struct Elevation(f64);
// NOT `Additive`: `Elevation + Elevation` is a position sum with no
// origin, and it would also bypass the pole clamp. `Elevation::clamped(elevation.get() + arc.get())` is the addition.

impl Elevation {
    /// Directly below.
    pub const DOWN: Elevation = Elevation::MIN;
    /// Directly overhead.
    pub const UP: Elevation = Elevation::MAX;

    /// Straight-line interpolation, `t` in `0..=1`. Correct here precisely
    /// because there is no seam to cross.
    #[inline]
    #[must_use]
    pub fn lerp(self, to: Elevation, t: f64) -> Elevation {
        Elevation::from_raw(self.0 + (to.0 - self.0) * t)
    }
}

impl From<Elevation> for Radians {
    #[inline]
    fn from(e: Elevation) -> Radians {
        Radians::new(e.0.to_radians())
    }
}

/// Where a source is aimed: a bearing and a height.
///
/// The two are different units on purpose (a bearing wraps, a height
/// saturates), so a pair of them is one named value and not a tuple that can
/// be written the wrong way round.
#[derive(Copy, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Direction {
    /// The bearing on the horizontal circle.
    pub azimuth: Azimuth,
    /// The height above the horizontal plane.
    pub elevation: Elevation,
}

impl Direction {
    /// The direction at `azimuth` and `elevation`.
    #[must_use]
    pub const fn new(azimuth: Azimuth, elevation: Elevation) -> Self {
        Self { azimuth, elevation }
    }
}

/// A signed angular *displacement* in degrees — the difference between two
/// angles, not an angle itself.
///
/// The partner to [`Azimuth`] and [`Elevation`]: those name where something
/// is, this names how far to turn. Being a displacement, it has the full
/// algebra its positions cannot have — two rotations compose, and a
/// rotation scales.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(Default, Ordered, Bounded, Additive, Signed, Scalable, Atomic)]
pub struct ArcDegrees(f64);
// Deliberately NOT `Affine(ArcDegrees)`, though the pair looks
// exactly like `Beat`/`BeatDuration` and the ability would expand cleanly. The
// generated `+` and `-` are plain float arithmetic with no wrap, which is the
// precise bug class this split was made to eliminate — `Azimuth(170) +
// ArcDegrees(20)` would give 190, a bearing outside the canonical range that
// then compares and clamps wrongly forever after. `rotate_by` and
// `shortest_arc_to` are the wrapping forms, and they are the only forms.
//
// `Elevation` is left out for a different reason: its `+` must clamp at the
// poles, which `Affine` also does not do. `Elevation::clamped` over the sum is that form.

// ── Oscillator phase ────────────────────────────────────────────────────────
//
// Phase is measured in *turns* — one full cycle is 1.0, not 360 and not 2·pi.
// That choice is why `Phase` is its own type rather than an `Azimuth`: a
// modulator's shape table is indexed by turns, and the conversion to radians
// happens once, at the `sin`/`cos` call.
//
// `Phase` performs exactly one wrap, `rem_euclid`, and offers no other. The two
// obvious alternatives are both wrong for negative input: `%` and `.fract()`
// keep the dividend's sign. A negative phase escapes the `[0, 1)` range every
// consumer assumes, and the consumers do not check — a reverse-rate LFO or a
// negative phase offset reads off the front of a shape table.

/// A distance in metres, within `0..=f64::MAX`.
///
/// [`new`](Self::new) refuses NaN, the infinities and anything negative, and so
/// do `TryFrom<f64>` and serde;
/// [`clamped`](Self::clamped) saturates. A
/// separation between two points has no direction, so there is no signed
/// distance type: [`abs_diff`](Self::abs_diff) is the gap between two
/// distances.
///
/// ```
/// use tutti_units::{Metres, Seconds, Speed};
///
/// let delay = Metres::new(343.0).unwrap() / Speed::SOUND_IN_AIR_20C;
/// assert_eq!(delay, Seconds::new(1.0));
/// assert_eq!(Metres::new(2.0).unwrap() / Metres::new(4.0).unwrap(), 0.5);
/// assert_eq!(Metres::new(-1.0), None);
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(range(error = TryFromMetresError, min = 0.0, max = f64::MAX, neutral = 0.0), Atomic)]
pub struct Metres(f64);

// Deliberately absent, and the omissions are load-bearing:
//
// - `Sub` (`Additive`) — the difference of two distances can be negative, which
//   no `Metres` is. `abs_diff` is the replacement.
// - `Mul<f64>` / `Div<f64>` (`Scalable`) — a negative or NaN factor leaves the
//   range. `scaled` is the replacement: it refuses the result `new` refuses.
// - `From<f64>` — a bare number cannot be refused there; `new` is the checked
//   constructor. `Unit::from_raw` is `clamped`, the one saturating constructor, since
//   a parameter cell holds any float.
// - `Speed * Seconds -> Metres` and `Metres / Seconds -> Speed` — not yet used.
impl Metres {
    /// The distance scaled by `factor`, or `None` when the product is not a
    /// distance: a negative or NaN factor, or an overflow.
    #[inline]
    #[must_use]
    pub const fn scaled(self, factor: f64) -> Option<Self> {
        Self::new(self.0 * factor)
    }

    /// The gap between two distances, `|self - other|`: the replacement for
    /// `Sub`, which a non-negative distance cannot have.
    #[inline]
    #[must_use]
    pub fn abs_diff(self, other: Self) -> Self {
        Self((self.0 - other.0).abs())
    }
}

/// Distances add. A sum that overflows `f64` stays at the largest finite
/// distance, so the range holds; that is unreachable for a physical distance.
impl core::ops::Add for Metres {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self((self.0 + rhs.0).min(f64::MAX))
    }
}

impl core::ops::AddAssign for Metres {
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

/// The distance of several, from zero.
impl core::iter::Sum for Metres {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Metres::NEUTRAL, |a, b| a + b)
    }
}

/// The ratio of two distances, a bare number: the `1 / r` of a gain.
impl core::ops::Div for Metres {
    type Output = f64;
    #[inline]
    fn div(self, rhs: Self) -> f64 {
        self.0 / rhs.0
    }
}

/// The time a wave at `rhs` takes to cover the distance, `r / c`.
impl core::ops::Div<Speed> for Metres {
    type Output = Seconds;
    #[inline]
    fn div(self, rhs: Speed) -> Seconds {
        Seconds::new(self.0 / rhs.0)
    }
}

/// A speed in metres per second: finite and above zero. It is the speed of
/// a wave in a medium, so [`SOUND_IN_AIR_20C`](Self::SOUND_IN_AIR_20C) is
/// the constant a delay is computed from; there is no signed velocity type.
///
/// [`new`](Self::new) refuses NaN, the infinities, zero and anything
/// negative, and so do `TryFrom<f64>` and serde.
///
/// ```
/// use tutti_units::Speed;
///
/// assert_eq!(Speed::new(343.0), Some(Speed::SOUND_IN_AIR_20C));
/// assert_eq!(Speed::new(0.0), None);
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(range(error = TryFromSpeedError, what = "finite and above zero", valid = |raw| raw > 0.0 && raw <= f64::MAX), Atomic)]
pub struct Speed(f64);

impl Speed {
    /// The speed of sound in dry air at 20 degrees Celsius, 343 m/s.
    pub const SOUND_IN_AIR_20C: Self = Self(343.0);
}

impl PartialOrd for Speed {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.0.partial_cmp(&other.0)
    }
}

/// What a domain deliberately lacks is as load-bearing as what it has. Each omitted
/// operator below is a `compile_fail` example, so adding the operator fails a test.
///
/// - `Azimuth < Azimuth`, `Azimuth.clamp(..)`: a wrapping coordinate has no ordering and no saturating clamp. `wrap` is the constraint.
///
/// ```compile_fail,E0369
/// use tutti_units::Azimuth;
/// let _ = Azimuth::new(10.0) < Azimuth::new(20.0);
/// ```
///
/// ```compile_fail,E0599
/// use tutti_units::Azimuth;
/// let _ = Azimuth::new(10.0).clamp(Azimuth::new(0.0), Azimuth::new(20.0));
/// ```
///
/// - `Azimuth + ArcDegrees`: `rotate_by`, which wraps; the operator would not. Same for `Elevation + ArcDegrees` against `Elevation::clamped` over the sum, which clamps.
///
/// ```compile_fail,E0369
/// use tutti_units::{Azimuth, ArcDegrees};
/// let _ = Azimuth::new(350.0) + ArcDegrees::new(20.0);
/// ```
///
/// ```compile_fail,E0369
/// use tutti_units::{Elevation, ArcDegrees};
/// let _ = Elevation::new(80.0).unwrap() + ArcDegrees::new(20.0);
/// ```
///
/// - `Azimuth - Azimuth`: `shortest_arc_to`; a plain subtraction takes the long way around the seam.
///
/// ```compile_fail,E0369
/// use tutti_units::Azimuth;
/// let _ = Azimuth::new(350.0) - Azimuth::new(10.0);
/// ```
///
/// - `From<raw> for Unit`, `From<Unit> for raw`, so `.into()` between a unit and its bare number: a bare float must not become a unit unnamed at the call site, and a unit must not leave as a float by an `.into()` that hides which quantity it was. Build with `new`, read with `get` (generic code: the `Unit` trait's `from_raw` / `Quantity::get`).
///
/// ```compile_fail,E0277
/// use tutti_units::Azimuth;
/// let _: Azimuth = 1.0_f64.into();
/// ```
///
/// ```compile_fail,E0277
/// use tutti_units::Azimuth;
/// let _: f64 = Azimuth::new(10.0).into();
/// ```
#[cfg(doctest)]
struct OmittedSpaceOperators;

#[cfg(test)]
mod tests;
