//! `Azimuth`, `Elevation`, `Direction`, `ArcDegrees`, `Metres` and `Speed`.

use crate::{Radians, Seconds, Unit};

/// A compass-like direction around the listener in degrees: 0 is ahead, positive is to the left.
///
/// Positive angles run counter-clockwise. Create one with [`Azimuth::new`]. Values from -180 up to
/// (not including) 180 are the usual range, and [`wrap`](Azimuth::wrap) brings any other into it.
///
/// # Examples
///
/// 170 and -170 degrees are 20 degrees apart, across the back:
///
/// ```
/// use tutti_units::{ArcDegrees, Azimuth};
///
/// assert_eq!(Azimuth::new(190.0).wrap(), Azimuth::new(-170.0));
/// assert_eq!(Azimuth::new(170.0).shortest_arc_to(Azimuth::new(-170.0)), ArcDegrees::new(20.0));
/// ```
///
/// # Arithmetic
///
/// `Azimuth` can be negated, which mirrors a direction left to right.
///
/// It cannot be compared with `<`, has no `clamp`, and has no `+` or `-`, because none of them wrap
/// around the circle. Use [`rotate_by`](Azimuth::rotate_by) to turn by an [`ArcDegrees`], and
/// [`shortest_arc_to`](Azimuth::shortest_arc_to) for the difference.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(Default, Signed, Circular, Atomic)]
pub struct Azimuth(f64);
// `Neg` is meaningful: it mirrors a bearing across the front axis. Everything else is a named
// method, as the type's `# Arithmetic` section says.

impl Azimuth {
    /// Straight ahead, 0 degrees.
    pub const FRONT: Azimuth = Azimuth(0.0);

    /// Returns this bearing in `-180..180`. For example 190 degrees becomes -170.
    ///
    /// NaN and the infinities give NaN.
    ///
    /// # Examples
    ///
    /// 190 degrees is the same direction as -170:
    ///
    /// ```
    /// use tutti_units::Azimuth;
    ///
    /// assert_eq!(Azimuth::new(190.0).wrap(), Azimuth::new(-170.0));
    /// assert_eq!(Azimuth::new(180.0).wrap(), Azimuth::new(-180.0));
    /// ```
    #[inline]
    #[must_use]
    pub fn wrap(self) -> Azimuth {
        // `rem_euclid` rounds a bearing just below -180 up to 360; it becomes the largest
        // bearing below 180 instead.
        let r = crate::maths::rem_euclid_f64(self.0 + 180.0, 360.0);
        Azimuth((if r >= 360.0 { 360.0_f64.next_down() } else { r }) - 180.0)
    }

    /// Returns the shortest turn from `self` to `to`, from -180 up to 180 degrees.
    ///
    /// From 170 to -170 it is +20, not -340. A half turn is -180. See the
    /// [type's example](Azimuth#examples).
    #[inline]
    #[must_use]
    pub fn shortest_arc_to(self, to: Azimuth) -> ArcDegrees {
        ArcDegrees(Azimuth(to.0 - self.0).wrap().0)
    }

    /// Returns the direction reached by turning `arc` from `self`, wrapped into `-180..180`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_units::{ArcDegrees, Azimuth};
    ///
    /// assert_eq!(Azimuth::new(170.0).rotate_by(ArcDegrees::new(20.0)), Azimuth::new(-170.0));
    /// ```
    #[inline]
    #[must_use]
    pub fn rotate_by(self, arc: ArcDegrees) -> Azimuth {
        Azimuth(self.0 + arc.0).wrap()
    }

    /// Returns the bearing in degrees as an angle in radians, without wrapping it.
    ///
    /// ```
    /// use tutti_units::{Azimuth, Radians};
    /// assert_eq!(Azimuth::new(180.0).to_radians(), Radians::new(core::f64::consts::PI));
    /// ```
    #[inline]
    #[must_use]
    pub fn to_radians(self) -> Radians {
        Radians::new(self.0.to_radians())
    }
}

/// The height of a direction above the horizon in degrees, from -90 (down) to 90 (up).
///
/// Create one with [`Elevation::new`], which returns `None` outside that range.
/// [`clamped`](Elevation::clamped) moves a value into it, and gives 0 for NaN.
///
/// # Examples
///
/// ```
/// use tutti_units::Elevation;
///
/// assert_eq!(Elevation::new(100.0), None);
/// assert_eq!(Elevation::clamped(100.0), Elevation::UP);
/// ```
///
/// # Arithmetic
///
/// Unlike an [`Azimuth`], an elevation has two ends, so it can be compared and clamped.
///
/// It has no `+`, because a sum could pass a pole: use
/// `Elevation::clamped(elevation.get() + arc.get())`.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(min = -90.0, max = 90.0, neutral = 0.0), Atomic)]
pub struct Elevation(f64);

impl Elevation {
    /// Straight down, -90 degrees.
    pub const DOWN: Elevation = Elevation::MIN;
    /// Straight up, 90 degrees.
    pub const UP: Elevation = Elevation::MAX;

    /// Returns the elevation in degrees as an angle in radians, within `-pi / 2..=pi / 2`.
    ///
    /// ```
    /// use tutti_units::{Elevation, Radians};
    /// assert_eq!(Elevation::UP.to_radians(), Radians::new(core::f64::consts::FRAC_PI_2));
    /// ```
    #[inline]
    #[must_use]
    pub fn to_radians(self) -> Radians {
        Radians::new(self.0.to_radians())
    }
}

/// A direction in space: an [`Azimuth`] around the listener and an [`Elevation`] up or down.
///
/// # Examples
///
/// ```
/// use tutti_units::{Azimuth, Direction, Elevation};
///
/// let ahead_and_up = Direction::new(Azimuth::FRONT, Elevation::UP);
/// assert_eq!(ahead_and_up.elevation, Elevation::UP);
/// ```
#[derive(Copy, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Direction {
    /// The horizontal direction.
    pub azimuth: Azimuth,
    /// The height above the horizontal plane.
    pub elevation: Elevation,
}

impl Direction {
    /// Creates a direction from an azimuth and an elevation.
    ///
    /// See the [type's example](Direction#examples).
    #[must_use]
    pub const fn new(azimuth: Azimuth, elevation: Elevation) -> Self {
        Self { azimuth, elevation }
    }
}

/// An amount of rotation in degrees, which may be negative.
///
/// It is the difference between two [`Azimuth`]s, for example. Create one with
/// [`ArcDegrees::new`].
///
/// # Examples
///
/// ```
/// use tutti_units::{ArcDegrees, Azimuth};
///
/// let turn = ArcDegrees::new(30.0) + ArcDegrees::new(15.0);
/// assert_eq!(Azimuth::FRONT.rotate_by(turn), Azimuth::new(45.0));
/// ```
///
/// # Arithmetic
///
/// Arcs can be added, subtracted, negated, scaled and compared. Add one to an azimuth with
/// [`Azimuth::rotate_by`]; `Azimuth + ArcDegrees` does not compile, because it would not wrap.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(Default, Ordered, Bounded, Additive, Signed, Scalable, Atomic)]
pub struct ArcDegrees(f64);
/// A distance in metres, never negative.
///
/// Create one with [`Metres::new`], which returns `None` for a negative value, NaN and infinity.
/// Dividing a distance by a [`Speed`] gives the [`Seconds`] that sound takes to travel it.
///
/// # Examples
///
/// ```
/// use tutti_units::{Metres, Seconds, Speed};
///
/// let delay = Metres::new(343.0).unwrap() / Speed::SOUND_IN_AIR_20C;
/// assert_eq!(delay, Seconds::new(1.0));
/// assert_eq!(Metres::new(2.0).unwrap() / Metres::new(4.0).unwrap(), 0.5);
/// assert_eq!(Metres::new(-1.0), None);
/// ```
///
/// # Arithmetic
///
/// `Metres` can be added (the sum stops at `f64::MAX`), divided by another `Metres` to give an
/// `f64`, and divided by a `Speed`.
///
/// It has no `-` and no `*` or `/` by a number, because each could leave the range. Use
/// [`abs_diff`](Metres::abs_diff) for the gap between two and [`scaled`](Metres::scaled) to
/// multiply. [`clamped`](Metres::clamped) moves a value into the range.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(min = 0.0, max = f64::MAX, neutral = 0.0), Atomic)]
pub struct Metres(f64);

impl Metres {
    /// Returns the distance multiplied by `factor`, or `None` if `factor` is negative or NaN or
    /// the result overflows.
    ///
    /// # Examples
    ///
    /// A distance cannot become negative:
    ///
    /// ```
    /// use tutti_units::Metres;
    ///
    /// let wall = Metres::new(4.0).unwrap();
    /// assert_eq!(wall.scaled(2.0), Metres::new(8.0));
    /// assert_eq!(wall.scaled(-1.0), None);
    /// ```
    #[inline]
    #[must_use]
    pub const fn scaled(self, factor: f64) -> Option<Self> {
        Self::new(self.0 * factor)
    }

    /// Returns the absolute difference between two distances.
    ///
    /// # Examples
    ///
    /// The gap between two distances, whichever is farther:
    ///
    /// ```
    /// use tutti_units::Metres;
    ///
    /// let near = Metres::new(1.0).unwrap();
    /// let far = Metres::new(5.0).unwrap();
    /// assert_eq!(near.abs_diff(far), far.abs_diff(near));
    /// assert_eq!(near.abs_diff(far).get(), 4.0);
    /// ```
    #[inline]
    #[must_use]
    pub fn abs_diff(self, other: Self) -> Self {
        Self((self.0 - other.0).abs())
    }
}

/// Adds two distances, stopping at the largest finite value on overflow.
impl core::ops::Add for Metres {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self((self.0 + rhs.0).min(f64::MAX))
    }
}

/// Adds a distance, stopping at the largest finite value on overflow.
impl core::ops::AddAssign for Metres {
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

/// Sums distances, starting from zero.
impl core::iter::Sum for Metres {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Metres::NEUTRAL, |a, b| a + b)
    }
}

/// Returns how many times `rhs` fits in `self`, as a plain number.
impl core::ops::Div for Metres {
    type Output = f64;
    #[inline]
    fn div(self, rhs: Self) -> f64 {
        self.0 / rhs.0
    }
}

/// Returns the time a wave at speed `rhs` takes to cover the distance.
impl core::ops::Div<Speed> for Metres {
    type Output = Seconds;
    #[inline]
    fn div(self, rhs: Speed) -> Seconds {
        Seconds::new(self.0 / rhs.0)
    }
}

/// A speed in metres per second, finite and above zero, such as the speed of sound.
///
/// Create one with [`Speed::new`], which returns `None` otherwise, or use
/// [`Speed::SOUND_IN_AIR_20C`].
///
/// # Examples
///
/// ```
/// use tutti_units::Speed;
///
/// assert_eq!(Speed::new(343.0), Some(Speed::SOUND_IN_AIR_20C));
/// assert_eq!(Speed::new(0.0), None);
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(min = f64::MIN_POSITIVE, max = f64::MAX), Atomic)]
pub struct Speed(f64);

impl Speed {
    /// The speed of sound in dry air at 20 degrees Celsius, 343 m/s.
    pub const SOUND_IN_AIR_20C: Self = Self(343.0);
}

/// What a domain deliberately lacks is as load-bearing as what it has. Each omitted
/// operator below is a `compile_fail` example, so adding the operator fails a test.
///
/// - `Azimuth < Azimuth`, `Azimuth.clamp(..)`: a wrapping coordinate has no ordering and no
///   saturating clamp. `wrap` is the constraint.
///
/// ```compile_fail,E0369
/// use tutti_units::Azimuth;
/// let _ = Azimuth::new(10.0) < Azimuth::new(20.0);
/// ```
///
/// ```compile_fail,E0599
/// use tutti_units::Azimuth;
/// let _ = Azimuth::new(10.0).clamp(Azimuth::ZERO, Azimuth::new(20.0));
/// ```
///
/// - `Azimuth + ArcDegrees`: `rotate_by`, which wraps; the operator would not. Same for
///   `Elevation + ArcDegrees` against `Elevation::clamped` over the sum, which clamps.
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
/// - `Azimuth - Azimuth`: `shortest_arc_to`; a plain subtraction takes the long way around the
///   seam.
///
/// ```compile_fail,E0369
/// use tutti_units::Azimuth;
/// let _ = Azimuth::new(350.0) - Azimuth::new(10.0);
/// ```
///
/// - `From<Azimuth> for Radians`, `From<Elevation> for Radians`: units convert by a named method,
///   `to_radians`, so the call site says which angle it turns.
///
/// ```compile_fail,E0277
/// use tutti_units::{Azimuth, Radians};
/// let _: Radians = Azimuth::new(90.0).into();
/// ```
///
/// ```compile_fail,E0277
/// use tutti_units::{Elevation, Radians};
/// let _: Radians = Elevation::UP.into();
/// ```
///
/// - `From<raw> for Unit`, `From<Unit> for raw`, so `.into()` between a unit and its bare number: a
///   bare float must not become a unit unnamed at the call site, and a unit must not leave as a
///   float by an `.into()` that hides which quantity it was. Build with `new`, read with `get`
///   (generic code: the `Unit` trait's `from_raw` / `Quantity::get`).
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
