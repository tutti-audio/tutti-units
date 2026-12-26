//! `Pan`, `StereoWidth` and `Mix`.

#[cfg(doc)]
use crate::Amplitude;
use crate::Unit;
#[cfg(doc)]
use crate::{Azimuth, Bipolar};

/// Where a sound sits between the speakers, from -1.0 (left) to 1.0 (right), with 0.0 the centre.
///
/// Create one with [`Pan::new`], which returns `None` outside that range.
/// [`clamped`](Pan::clamped) moves a value into it instead. The default is the centre.
///
/// # Examples
///
/// ```
/// use tutti_units::Pan;
///
/// assert!(Pan::LEFT < Pan::default());
/// assert_eq!(Pan::new(1.5), None);
/// assert_eq!(Pan::clamped(1.5), Pan::RIGHT);
/// ```
///
/// # Arithmetic
///
/// `Pan` can be compared. It has no `+` or `*`: half of a position is not a position, and two of
/// them do not sum. To move smoothly between two, blend the `f64` values, `a * (1 - t) + b * t`,
/// and call `new`.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(min = -1.0, max = 1.0, neutral = 0.0), Atomic)]
pub struct Pan(f64);
impl Pan {
    /// Hard left, -1.0.
    pub const LEFT: Pan = Pan::MIN;
    /// Hard right, 1.0.
    pub const RIGHT: Pan = Pan::MAX;
}

/// How wide a stereo sound is, from 0.0 (mono) through 1.0 (unchanged) up to 12.0.
///
/// Create one with [`StereoWidth::new`], which returns `None` outside the range.
/// [`clamped`](StereoWidth::clamped) moves a value into it, and gives 1.0 for NaN.
///
/// A width scales the difference between the left and right channels, the *side* signal, against
/// what they share, the *mid* signal. It reshapes the sound without turning it up, so it is not an
/// [`Amplitude`].
///
/// # Examples
///
/// ```
/// use tutti_units::StereoWidth;
///
/// assert_eq!(StereoWidth::default().get(), 1.0);
/// assert_eq!(StereoWidth::MONO.get(), 0.0);
/// assert_eq!(StereoWidth::new(20.0), None);
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(min = 0.0, max = 12.0, neutral = 1.0), Atomic)]
pub struct StereoWidth(f64);

impl StereoWidth {
    /// The width 0.0, which collapses the image to mono.
    pub const MONO: StereoWidth = StereoWidth::MIN;
}

/// The balance between a signal and its effect: 0.0 is all *dry* (input), 1.0 all *wet* (effect).
///
/// In between, the output is `dry * (1 - mix) + wet * mix`. Create one with [`Mix::new`], which
/// returns `None` outside `0.0..=1.0`. The default is all wet.
///
/// A `Mix` can also be a position on a 0 to 1 scale of an effect's own settings, such as the size
/// of a reverb.
///
/// # Examples
///
/// ```
/// use tutti_units::Mix;
///
/// assert_eq!(Mix::default(), Mix::WET);
/// assert_eq!(Mix::new(1.5), None);
/// assert_eq!(Mix::clamped(1.5), Mix::WET);
/// ```
///
/// # Arithmetic
///
/// `Mix` can be compared. It has no `+`, `*` or negation: `mix * 0.5` would read as turning the
/// effect down when it actually moves the crossfade point.
///
/// [`clamped`](Mix::clamped) moves a value into the range and gives [`WET`](Mix::WET) for NaN.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(min = 0.0, max = 1.0, neutral = 1.0), Atomic)]
pub struct Mix(f64);
impl Mix {
    /// Only the unprocessed (dry) signal, 0.0.
    pub const DRY: Mix = Mix::MIN;
    /// Only the processed (wet) signal, 1.0.
    pub const WET: Mix = Mix::MAX;
}

/// What a domain deliberately lacks is as load-bearing as what it has. Each omitted
/// operator below is a `compile_fail` example, so adding the operator fails a test.
///
/// - `Mix + Mix`, `Mix * f64`, `-Mix`: a blend position does not compose, scale or negate (the
///   derive emits `Neg` only for a symmetric range); half of a crossfade point is not a crossfade
///   point.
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
/// - `Pan * f64`, `Pan + Pan`: a position on a segment, so the same argument `Mix` makes: half a
///   pan position is not a pan position, and two of them do not sum. Interpolation is a blend of
///   the raw positions (`a (1 - t) + b t`), not a `*`.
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
/// - `From<raw> for Unit`, `From<Unit> for raw`, so `.into()` between a unit and its bare number: a
///   bare float must not become a unit unnamed at the call site, and a unit must not leave as a
///   float by an `.into()` that hides which quantity it was. Build with `new`, read with `get`
///   (generic code: the `Unit` trait's `from_raw` / `Quantity::get`).
///
/// ```compile_fail,E0277
/// use tutti_units::Pan;
/// let _: Pan = 1.0_f64.into();
/// ```
#[cfg(doctest)]
struct OmittedStereoOperators;
