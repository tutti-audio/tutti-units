//! `Pan`, `Balance`, `StereoWidth`, `Spread` and `Mix`.

use crate::{Amplitude, Unit};
#[cfg(doc)]
use crate::{Azimuth, Bipolar};

/// The position of a sound between the left and right speakers, from -1.0 (hard left) through
/// 0.0 (centre) to 1.0 (hard right).
///
/// [`new`](Pan::new) returns `None` outside that range; [`clamped`](Pan::clamped) limits the
/// value instead. To adjust the levels of a stereo signal that already has two channels, use
/// [`Balance`].
///
/// # Arithmetic
///
/// `Pan` can be compared, but it has no `+` or `*`: half of a pan position is not a pan
/// position, and two of them do not sum. To interpolate, blend the `f64` values
/// (`a * (1 - t) + b * t`) and call `new`.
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

/// A control for the relative level of the left and right channels of a stereo signal, from -1.0
/// (only the left channel) through 0.0 (both unchanged) to 1.0 (only the right channel).
///
/// It only turns the louder side's partner down and never turns the other side up, so the centre
/// is exactly unity gain, where the equal-power law of a [`Pan`] gives -3 dB on each side. See
/// [`gains`](Balance::gains) for the formula. A `Balance` and a `Pan` are different types with no
/// conversion between them: a balance only attenuates, and a pan places a source.
///
/// # Arithmetic
///
/// `Balance` can be compared, but it has no `+` or `*`, like [`Pan`].
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(min = -1.0, max = 1.0, neutral = 0.0), Atomic)]
pub struct Balance(f64);
impl Balance {
    /// Only the left channel, -1.0.
    pub const LEFT: Balance = Balance::MIN;
    /// Only the right channel, 1.0.
    pub const RIGHT: Balance = Balance::MAX;

    /// Returns the amplitudes to apply to the `(left, right)` channels:
    /// `(min(1, 1 - b), min(1, 1 + b))`.
    ///
    /// The result is `(1, 1)` at the centre, `(1, 0)` at [`LEFT`](Self::LEFT) and `(0, 1)` at
    /// [`RIGHT`](Self::RIGHT). Neither exceeds 1.
    ///
    /// ```
    /// use tutti_units::{Amplitude, Balance};
    /// assert_eq!(Balance::LEFT.gains(), (Amplitude::UNITY, Amplitude::SILENT));
    /// assert_eq!(Balance::default().gains(), (Amplitude::UNITY, Amplitude::UNITY));
    /// ```
    #[inline]
    #[must_use]
    pub fn gains(self) -> (Amplitude, Amplitude) {
        let b = self.0;
        (
            Amplitude::clamped((1.0 - b).min(1.0)),
            Amplitude::clamped((1.0 + b).min(1.0)),
        )
    }
}

/// The width of a stereo image, from 0.0 (mono) through 1.0 (unchanged) up to 12.0.
///
/// A width scales the difference between the left and right channels (the side signal) relative
/// to what they share (the mid signal), and so reshapes the image instead of making the signal
/// louder: it is not an [`Amplitude`]. [`new`](StereoWidth::new) returns `None` outside the range;
/// [`clamped`](StereoWidth::clamped) limits the value instead, and gives 1.0 for NaN.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(min = 0.0, max = 12.0, neutral = 1.0), Atomic)]
pub struct StereoWidth(f64);

impl StereoWidth {
    /// The width 0.0, which collapses the image to mono.
    pub const MONO: StereoWidth = StereoWidth::MIN;
}

/// How widely a sound is spread over the speakers of a surround or speaker array, from 0.0 (a
/// point source) to 1.0 (spread over the whole array).
///
/// It is not a [`Mix`]: it blends no pair of signals, although it has the same range.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(min = 0.0, max = 1.0, neutral = 0.0), Atomic)]
pub struct Spread(f64);

impl Spread {
    /// A point source, 0.0.
    pub const POINT: Spread = Spread::MIN;
    /// Spread over the whole array, 1.0.
    pub const DIFFUSE: Spread = Spread::MAX;
}

/// The balance between an unprocessed signal and a processed one: 0.0 is all dry (the input) and
/// 1.0 is all wet (the effect's output); in between is the linear blend
/// `dry * (1 - mix) + wet * mix`.
///
/// [`new`](Mix::new) returns `None` outside `0.0..=1.0`; [`clamped`](Mix::clamped) limits the
/// value instead and gives 1.0 ([`WET`](Mix::WET), the default) for NaN. A `Mix` can also be a
/// position on a 0 to 1 scale of an effect's own settings, such as a reverb's size.
///
/// # Arithmetic
///
/// `Mix` can be compared, but it has no `+`, `*` or negation: half of a blend is not a blend,
/// and `mix * 0.5` would read as dimming the wet signal when it actually moves the crossfade
/// point.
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
