//! [`Real`], the arithmetic of `f32` and `f64`.

use core::fmt::{Debug, Display};
use core::iter::Sum;
use core::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Rem, Sub, SubAssign};

use crate::{Quantity, RunningPhase};

/// The two float types, `f32` and `f64`, so that signal processing code can be written once.
///
/// A filter or an oscillator written over `R: Real` runs at either width. Only `f32` and `f64`
/// implement it.
///
/// # Examples
///
/// ```
/// use tutti_units::{Db, Real};
///
/// fn apply<R: Real>(sample: R, gain: Db) -> R {
///     sample * R::from_unit(gain.to_amplitude())
/// }
///
/// assert_eq!(apply(0.5f32, Db::UNITY), 0.5);
/// assert_eq!(apply(0.5f64, Db::UNITY), 0.5);
/// ```
///
/// # Creating a value
///
/// - [`from_unit`](Real::from_unit): from a quantity such as [`Hz`](crate::Hz) or
///   [`Db`](crate::Db).
/// - [`from_design`](Real::from_design): from a coefficient you computed in `f64`.
/// - [`lit`](Real::lit): from a literal such as `0.5`.
/// - [`from_count`](Real::from_count): from an integer.
///
/// # Same result everywhere
///
/// The math goes through the `libm` crate, not the standard library's float methods, so a result is
/// the same on every platform. The comparisons of [`min`](Real::min), [`max`](Real::max) and
/// [`clamp`](Real::clamp) are written here.
///
/// A call on a concrete float, `x.sqrt()`, resolves to the standard library's method. Generic code
/// over `R: Real`, or `<f32 as Real>::sqrt(x)`, reaches this trait's:
///
/// ```
/// use tutti_units::Real;
///
/// assert_eq!(<f32 as Real>::sqrt(4.0), 2.0);
/// assert_eq!(<f64 as Real>::exp(0.0), 1.0);
/// ```
pub trait Real:
    sealed::Sealed
    + Copy
    + Debug
    + Display
    + PartialEq
    + PartialOrd
    + Send
    + Sync
    + 'static
    + Into<f64>
    + Sum
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Rem<Output = Self>
    + Neg<Output = Self>
    + AddAssign
    + SubAssign
    + MulAssign
    + DivAssign
{
    /// The largest finite value.
    const MAX: Self;
    /// The number of significant bits: 24 for `f32` and 53 for `f64`.
    const MANTISSA_DIGITS: u32;
    /// Zero.
    const ZERO: Self;
    /// One.
    const ONE: Self;
    /// Archimedes' constant, `π`.
    const PI: Self;
    /// The full turn, `2π`.
    const TAU: Self;
    /// The difference between one and the next larger value.
    const EPSILON: Self;
    /// Positive infinity.
    const INFINITY: Self;
    /// Not a number.
    const NAN: Self;

    /// Converts a quantity such as [`Hz`](crate::Hz) or [`Db`](crate::Db) to this type.
    ///
    /// A value too large for the type, an infinity included, becomes `Self::MAX` or `-Self::MAX`,
    /// where `as` would give an infinity. NaN stays NaN.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_units::{Hz, Real};
    ///
    /// assert_eq!(f32::from_unit(Hz::new(440.0)), 440.0f32);
    /// assert_eq!(f32::from_unit(Hz::new(1e300)), f32::MAX);
    /// assert_eq!(f64::from_unit(Hz::new(440.0)), 440.0);
    /// ```
    #[must_use]
    fn from_unit<Q: Quantity>(q: Q) -> Self;
    /// Converts a number computed in `f64`, such as a filter coefficient, to this type.
    ///
    /// Designing in `f64` and converting once at the end keeps the result accurate. A value too
    /// large for the type becomes `Self::MAX` or `-Self::MAX`, and NaN stays NaN.
    ///
    /// It differs from [`from_unit`](Self::from_unit) only in that its argument is not a
    /// [`Quantity`].
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_units::Real;
    ///
    /// let g = (core::f64::consts::PI * 1_000.0 / 48_000.0).tan();
    /// assert_eq!(f32::from_design(g), g as f32);
    /// assert_eq!(f32::from_design(1e300), f32::MAX);
    /// assert_eq!(f64::from_design(g), g);
    /// ```
    #[must_use]
    fn from_design(x: f64) -> Self;
    /// Converts a numeric literal to this type: `F::lit(0.5)` is `0.5` at either width.
    ///
    /// ```
    /// use tutti_units::Real;
    ///
    /// assert_eq!(f32::lit(0.1), 0.1f32);
    /// assert_eq!(f64::lit(0.1), 0.1);
    /// ```
    #[must_use]
    fn lit(x: f64) -> Self;
    /// Converts an integer to this type.
    ///
    /// The result is exact up to `2^24` for `f32` and `2^53` for `f64`, and rounded to the
    /// nearest value above that.
    ///
    /// ```
    /// use tutti_units::Real;
    ///
    /// assert_eq!(f32::from_count(1 << 24), 16_777_216.0);
    /// assert_eq!(f64::from_count(u32::MAX), 4_294_967_295.0);
    /// ```
    #[must_use]
    fn from_count(n: u32) -> Self;
    /// Converts a phase accumulator ([`RunningPhase`]) to this float type, as a fraction of a
    /// cycle in `[0, 1)`.
    ///
    /// The result is truncated to the float's precision (its
    /// [`MANTISSA_DIGITS`](Real::MANTISSA_DIGITS) top bits of the phase), so it never rounds up
    /// to `1.0`. Multiply by [`TAU`](Real::TAU) for radians.
    ///
    /// ```
    /// use tutti_units::{PhaseStep, Real, RunningPhase};
    ///
    /// let half = RunningPhase::ZERO.wrapping_add(PhaseStep::new(1 << 63));
    /// assert_eq!(f32::from_phase(half), 0.5);
    /// assert_eq!(f64::from_phase(half), 0.5);
    /// ```
    #[must_use]
    fn from_phase(p: RunningPhase) -> Self {
        Self::from_fraction_bits(p.get())
    }
    /// Reads a 64-bit word as a binary fraction (the word divided by `2^64`) and returns it as
    /// this float type, in `[0, 1)`.
    ///
    /// Only the top [`MANTISSA_DIGITS`](Real::MANTISSA_DIGITS) bits are kept, so uniform bits
    /// give values uniform over steps of `2^-MANTISSA_DIGITS`, and the result never rounds up
    /// to `1.0`.
    ///
    /// ```
    /// use tutti_units::Real;
    ///
    /// assert_eq!(f32::from_fraction_bits(1 << 63), 0.5);
    /// assert_eq!(f64::from_fraction_bits(u64::MAX), 1.0 - 2f64.powi(-53));
    /// ```
    #[must_use]
    fn from_fraction_bits(bits: u64) -> Self {
        let digits = Self::MANTISSA_DIGITS;
        let top = bits >> (u64::BITS - digits);
        // `top` has at most `MANTISSA_DIGITS` bits and the scale is a power of two, so the `f64`
        // product is exact and so is the narrowing to `Self`.
        Self::from_design(top as f64 * (1.0 / (1_u64 << digits) as f64))
    }
    /// Returns the absolute value.
    ///
    /// # Examples
    ///
    /// The distance from zero:
    ///
    /// ```
    /// use tutti_units::Real;
    ///
    /// assert_eq!(<f32 as Real>::abs(-0.5), 0.5);
    /// ```
    #[must_use]
    fn abs(self) -> Self;
    /// Returns the largest integer not above the value.
    ///
    /// # Examples
    ///
    /// The four ways to a whole number, on 2.5 and -2.5:
    ///
    /// ```
    /// use tutti_units::Real;
    ///
    /// let near = |x: f64| {
    ///     (Real::floor(x), Real::ceil(x), Real::round(x), Real::round_ties_even(x))
    /// };
    /// assert_eq!(near(2.5), (2.0, 3.0, 3.0, 2.0));
    /// assert_eq!(near(-2.5), (-3.0, -2.0, -3.0, -2.0));
    /// ```
    #[must_use]
    fn floor(self) -> Self;
    /// Returns the smallest integer not below the value.
    ///
    /// See the [example of `floor`](Self::floor).
    #[must_use]
    fn ceil(self) -> Self;
    /// Returns the nearest integer, a tie going away from zero.
    ///
    /// A whole value, NaN and the infinities are returned as they are, and a zero keeps its
    /// sign.
    ///
    /// See the [example of `floor`](Self::floor).
    #[must_use]
    fn round(self) -> Self;
    /// Returns the nearest integer, a tie going to the even one.
    ///
    /// This is IEEE 754 `roundToIntegralTiesToEven`. A whole value, NaN and the infinities are
    /// returned as they are, and a result of zero keeps the value's sign.
    ///
    /// See the [example of `floor`](Self::floor).
    #[must_use]
    fn round_ties_even(self) -> Self;
    /// Returns the square root.
    ///
    /// # Examples
    ///
    /// The side of a square of area 9:
    ///
    /// ```
    /// use tutti_units::Real;
    ///
    /// assert_eq!(<f32 as Real>::sqrt(9.0), 3.0);
    /// ```
    #[must_use]
    fn sqrt(self) -> Self;
    /// Returns `e` to the power of the value.
    ///
    /// At `f32` it is taken as `2^(x log2 e)` in `f64` and rounded once, within 0.501 ulp. At
    /// `f64` it is `libm`'s `exp`.
    ///
    /// # Examples
    ///
    /// The exponential and the natural logarithm undo each other at these points:
    ///
    /// ```
    /// use tutti_units::Real;
    ///
    /// assert_eq!(<f64 as Real>::exp(0.0), 1.0);
    /// assert_eq!(<f64 as Real>::ln(1.0), 0.0);
    /// ```
    #[must_use]
    fn exp(self) -> Self;
    /// Returns `e` to the power of the value, minus one.
    ///
    /// It is accurate near zero, where `exp(x) - 1` loses most of its digits.
    ///
    /// # Examples
    ///
    /// Near zero, `exp(x) - 1` rounds to nothing and these do not:
    ///
    /// ```
    /// use tutti_units::Real;
    ///
    /// let x = 1e-20_f64;
    /// assert_eq!(Real::exp(x) - 1.0, 0.0);
    /// assert_eq!(Real::exp_m1(x), x);
    /// assert_eq!(Real::ln_1p(x), x);
    /// ```
    #[must_use]
    fn exp_m1(self) -> Self;
    /// Returns the natural logarithm of one plus the value.
    ///
    /// It is accurate near zero, where `ln(1 + x)` loses most of its digits.
    ///
    /// See the [example of `exp_m1`](Self::exp_m1).
    #[must_use]
    fn ln_1p(self) -> Self;
    /// Returns 2 to the power of the value.
    ///
    /// # Examples
    ///
    /// Powers and logarithms of 2 and 10:
    ///
    /// ```
    /// use tutti_units::Real;
    ///
    /// assert_eq!(<f32 as Real>::exp2(3.0), 8.0);
    /// assert_eq!(<f32 as Real>::log2(8.0), 3.0);
    /// assert_eq!(<f32 as Real>::log10(1000.0), 3.0);
    /// ```
    #[must_use]
    fn exp2(self) -> Self;
    /// Returns the natural logarithm.
    ///
    /// See the [example of `exp`](Self::exp).
    #[must_use]
    fn ln(self) -> Self;
    /// Returns the base-10 logarithm.
    ///
    /// See the [example of `exp2`](Self::exp2).
    #[must_use]
    fn log10(self) -> Self;
    /// Returns the base-2 logarithm.
    ///
    /// See the [example of `exp2`](Self::exp2).
    #[must_use]
    fn log2(self) -> Self;
    /// Returns the value to the power `y`, with the special cases of C99's `pow`.
    ///
    /// At `f32` it is taken as `2^(y log2 |x|)` in `f64` and rounded once, within 0.501 ulp, so a
    /// result an `f32` holds exactly is returned exactly. The exponents 1, -1, 2 and 0.5 are the
    /// IEEE operation (`x`, `1 / x`, `x * x`, the square root), correctly rounded. At `f64` it
    /// is `libm`'s `pow`.
    ///
    /// ```
    /// use tutti_units::Real;
    ///
    /// assert_eq!(<f32 as Real>::powf(3.0, 4.0), 81.0);
    /// assert_eq!(<f32 as Real>::powf(-8.0, 3.0), -512.0);
    /// assert!(<f32 as Real>::powf(-8.0, 0.25).is_nan());
    /// ```
    #[must_use]
    fn powf(self, y: Self) -> Self;
    /// Returns the sine of the value, in radians.
    ///
    /// # Examples
    ///
    /// The circular functions at zero:
    ///
    /// ```
    /// use tutti_units::Real;
    ///
    /// assert_eq!(<f64 as Real>::sin(0.0), 0.0);
    /// assert_eq!(<f64 as Real>::cos(0.0), 1.0);
    /// assert_eq!(<f64 as Real>::tan(0.0), 0.0);
    /// ```
    #[must_use]
    fn sin(self) -> Self;
    /// Returns the cosine of the value, in radians.
    ///
    /// See the [example of `sin`](Self::sin).
    #[must_use]
    fn cos(self) -> Self;
    /// Returns the tangent of the value, in radians.
    ///
    /// See the [example of `sin`](Self::sin).
    #[must_use]
    fn tan(self) -> Self;
    /// Returns the hyperbolic tangent: odd, never decreasing, and at most 1 in magnitude.
    ///
    /// At `f32` it is within 0.501 ulp, a value below `2^-12` in magnitude being its own result;
    /// above, it is taken as `1 - 2 / (e^(2|x|) + 1)` in `f64` and rounded once. At `f64` it is
    /// `libm`'s `tanh`.
    ///
    /// # Examples
    ///
    /// A soft clipper: small values pass almost unchanged and large ones stop at 1:
    ///
    /// ```
    /// use tutti_units::Real;
    ///
    /// assert_eq!(<f32 as Real>::tanh(1e-5), 1e-5);
    /// assert_eq!(<f32 as Real>::tanh(100.0), 1.0);
    /// assert_eq!(<f32 as Real>::tanh(-100.0), -1.0);
    /// ```
    #[must_use]
    fn tanh(self) -> Self;
    /// Returns the arctangent, in radians, within `-π/2..=π/2`.
    ///
    /// # Examples
    ///
    /// The inverse functions at zero and outside their range:
    ///
    /// ```
    /// use tutti_units::Real;
    ///
    /// assert_eq!(<f64 as Real>::atan(0.0), 0.0);
    /// assert_eq!(<f64 as Real>::asin(0.0), 0.0);
    /// assert_eq!(<f64 as Real>::acos(1.0), 0.0);
    /// assert!(<f64 as Real>::asin(2.0).is_nan());
    /// ```
    #[must_use]
    fn atan(self) -> Self;
    /// Returns the arcsine, in radians, within `-π/2..=π/2`, or NaN outside `-1..=1`.
    ///
    /// See the [example of `atan`](Self::atan).
    #[must_use]
    fn asin(self) -> Self;
    /// Returns the arccosine, in radians, within `0..=π`, or NaN outside `-1..=1`.
    ///
    /// See the [example of `atan`](Self::atan).
    #[must_use]
    fn acos(self) -> Self;
    /// Returns the hyperbolic sine.
    ///
    /// # Examples
    ///
    /// The hyperbolic sine and cosine at zero:
    ///
    /// ```
    /// use tutti_units::Real;
    ///
    /// assert_eq!(<f64 as Real>::sinh(0.0), 0.0);
    /// assert_eq!(<f64 as Real>::cosh(0.0), 1.0);
    /// ```
    #[must_use]
    fn sinh(self) -> Self;
    /// Returns the hyperbolic cosine.
    ///
    /// See the [example of `sinh`](Self::sinh).
    #[must_use]
    fn cosh(self) -> Self;
    /// Returns the length of the long side of a right triangle with sides `self` and `other`.
    ///
    /// This is `sqrt(self² + other²)`, without an intermediate overflow or underflow.
    ///
    /// # Examples
    ///
    /// A 3, 4, 5 triangle, also where squaring would overflow:
    ///
    /// ```
    /// use tutti_units::Real;
    ///
    /// assert_eq!(<f32 as Real>::hypot(3.0, 4.0), 5.0);
    /// assert!(<f32 as Real>::hypot(3e30, 4e30).is_finite());
    /// ```
    #[must_use]
    fn hypot(self, other: Self) -> Self;
    /// Returns the angle of the point `(other, self)` from the positive x axis, in radians.
    ///
    /// This is the four-quadrant arctangent of `self / other`.
    ///
    /// # Examples
    ///
    /// Straight up is a quarter turn:
    ///
    /// ```
    /// use tutti_units::Real;
    ///
    /// assert_eq!(<f64 as Real>::atan2(1.0, 0.0), core::f64::consts::FRAC_PI_2);
    /// ```
    #[must_use]
    fn atan2(self, other: Self) -> Self;
    /// Returns `self * a + b` with one rounding.
    ///
    /// This is libm's software `fma`, slow on x86: not for a per-sample loop
    /// unless the single rounding is needed.
    ///
    /// # Examples
    ///
    /// Multiply, then add:
    ///
    /// ```
    /// use tutti_units::Real;
    ///
    /// assert_eq!(<f64 as Real>::mul_add(2.0, 3.0, 1.0), 7.0);
    /// ```
    #[must_use]
    fn mul_add(self, a: Self, b: Self) -> Self;
    /// Returns the smaller of the two, where a NaN loses to a number.
    ///
    /// Of two that compare equal, `-0.0` and `+0.0`, the answer is `other`.
    ///
    /// # Examples
    ///
    /// A NaN loses to a number, and `clamp` passes it through:
    ///
    /// ```
    /// use tutti_units::Real;
    ///
    /// assert_eq!(<f32 as Real>::min(1.0, 2.0), 1.0);
    /// assert_eq!(<f32 as Real>::max(f32::NAN, 2.0), 2.0);
    /// assert_eq!(<f32 as Real>::clamp(3.0, -1.0, 1.0), 1.0);
    /// assert!(<f32 as Real>::clamp(f32::NAN, -1.0, 1.0).is_nan());
    /// ```
    #[must_use]
    fn min(self, other: Self) -> Self;
    /// Returns the larger of the two, where a NaN loses to a number.
    ///
    /// Of two that compare equal, `-0.0` and `+0.0`, the answer is `self`.
    ///
    /// See the [example of `min`](Self::min).
    #[must_use]
    fn max(self, other: Self) -> Self;
    /// Returns the value limited to `min..=max`. A NaN is returned unchanged.
    ///
    /// The bounds are not checked: with `min > max` the result is `min` for a
    /// value below `min` and `max` otherwise. It never panics.
    ///
    /// See the [example of `min`](Self::min).
    #[must_use]
    fn clamp(self, min: Self, max: Self) -> Self;
    /// Returns `1.0` for a positive value or `+0.0`, `-1.0` for a negative one or `-0.0`, and
    /// NaN for NaN.
    ///
    /// # Examples
    ///
    /// The sign of a value, including the two zeros:
    ///
    /// ```
    /// use tutti_units::Real;
    ///
    /// assert_eq!(<f64 as Real>::signum(3.0), 1.0);
    /// assert_eq!(<f64 as Real>::signum(-0.0), -1.0);
    /// assert!(<f64 as Real>::signum(f64::NAN).is_nan());
    /// ```
    #[must_use]
    fn signum(self) -> Self;
    /// Returns `true` if the value is NaN.
    ///
    /// # Examples
    ///
    /// NaN is neither a number nor finite, and infinity is not finite:
    ///
    /// ```
    /// use tutti_units::Real;
    ///
    /// assert!(<f32 as Real>::is_nan(f32::NAN));
    /// assert!(!<f32 as Real>::is_finite(f32::INFINITY));
    /// assert!(<f32 as Real>::is_finite(1.0));
    /// ```
    #[must_use]
    fn is_nan(self) -> bool;
    /// Returns `true` if the value is neither infinite nor NaN.
    ///
    /// See the [example of `is_nan`](Self::is_nan).
    #[must_use]
    fn is_finite(self) -> bool;
}

// `e^x` in `f32` through `f64`: the product is out by a few `f64` ulps of at most 150 where the
// result is finite and not zero, under 1e-6 of an `f32` ulp before the one rounding. A NaN, an
// infinity, a zero and a result past either end come out of `exp2` as `exp` has them.
#[inline]
fn exp_f32(x: f32) -> f32 {
    libm::exp2(f64::from(x) * core::f64::consts::LOG2_E) as f32
}

// `x^y` in `f32` through `f64`. `|y log2 x|` is at most 150 where the result is finite and not
// zero, so the two `f64` functions are out by under 1e-6 of an `f32` ulp before the one rounding.
//
// `libm::powf` keeps the arguments C99 gives a value of their own (a zero, infinite or NaN base or
// exponent, a negative base with a fractional exponent) and the exponents it takes in one IEEE
// operation: `x * x` and `1 / x` round a tie to even, which the two steps do not.
#[inline]
fn pow_f32(x: f32, y: f32) -> f32 {
    let base = libm::fabsf(x);
    let exponent = libm::fabsf(y);
    let ordinary = base > 0.0 && base < f32::INFINITY && exponent < f32::INFINITY;
    let one_operation = exponent == 1.0 || y == 2.0 || y == 0.5;
    if !ordinary || one_operation || (x < 0.0 && y != libm::truncf(y)) {
        return libm::powf(x, y);
    }
    let magnitude = libm::exp2(f64::from(y) * libm::log2(f64::from(base))) as f32;
    // A negative base is here only with a whole `y`, and an odd one keeps the sign.
    if x < 0.0 && libm::fmodf(y, 2.0) != 0.0 {
        -magnitude
    } else {
        magnitude
    }
}

// `tanh x` in `f32`. Below `2^-12`, `|x|^3 / 3` is under half the `f32` spacing below `|x|`, so
// `x` is the correctly rounded value. From there the subtraction from 1 cancels at most 12 of the
// 53 bits of the `f64` quotient, and the sum `e^(2a) + 1` of a large `a` gives 1.
#[inline]
fn tanh_f32(x: f32) -> f32 {
    let a = libm::fabsf(x);
    if a < 1.0 / 4096.0 {
        return x;
    }
    let t = 1.0 - 2.0 / (libm::exp2(f64::from(a) * (2.0 * core::f64::consts::LOG2_E)) + 1.0);
    libm::copysignf(t as f32, x)
}

macro_rules! real_impl {
    (
        $t:ident,
        $abs:ident, $floor:ident, $ceil:ident, $round:ident, $roundeven:ident, $atan:ident,
        $sqrt:ident, $exp:path, $expm1:ident, $log1p:ident, $exp2:ident,
        $ln:ident, $log10:ident, $pow:path, $sin:ident, $cos:ident, $tan:ident,
        $tanh:path, $atan2:ident, $fma:ident, $copysign:ident,
        $log2:ident, $asin:ident, $acos:ident, $sinh:ident, $cosh:ident, $hypot:ident
    ) => {
        impl Real for $t {
            const MAX: Self = $t::MAX;
            const MANTISSA_DIGITS: u32 = $t::MANTISSA_DIGITS;
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const PI: Self = core::$t::consts::PI;
            const TAU: Self = core::$t::consts::TAU;
            const EPSILON: Self = $t::EPSILON;
            const INFINITY: Self = $t::INFINITY;
            const NAN: Self = $t::NAN;
            #[inline]
            fn from_unit<Q: Quantity>(q: Q) -> Self {
                Self::from_design(q.get())
            }
            #[inline]
            fn from_design(x: f64) -> Self {
                if x.is_nan() {
                    Self::NAN
                } else {
                    let max = f64::from($t::MAX);
                    x.clamp(-max, max) as $t
                }
            }
            #[inline]
            fn lit(x: f64) -> Self {
                x as $t
            }
            #[inline]
            fn from_count(n: u32) -> Self {
                n as $t
            }
            #[inline]
            fn exp_m1(self) -> Self {
                libm::$expm1(self)
            }
            #[inline]
            fn ln_1p(self) -> Self {
                libm::$log1p(self)
            }
            #[inline]
            fn abs(self) -> Self {
                libm::$abs(self)
            }
            #[inline]
            fn floor(self) -> Self {
                libm::$floor(self)
            }
            #[inline]
            fn ceil(self) -> Self {
                libm::$ceil(self)
            }
            #[inline]
            fn round(self) -> Self {
                libm::$round(self)
            }
            #[inline]
            fn round_ties_even(self) -> Self {
                libm::$roundeven(self)
            }
            #[inline]
            fn atan(self) -> Self {
                libm::$atan(self)
            }
            #[inline]
            fn sqrt(self) -> Self {
                libm::$sqrt(self)
            }
            #[inline]
            fn exp(self) -> Self {
                $exp(self)
            }
            #[inline]
            fn exp2(self) -> Self {
                libm::$exp2(self)
            }
            #[inline]
            fn ln(self) -> Self {
                libm::$ln(self)
            }
            #[inline]
            fn log10(self) -> Self {
                libm::$log10(self)
            }
            #[inline]
            fn log2(self) -> Self {
                libm::$log2(self)
            }
            #[inline]
            fn powf(self, y: Self) -> Self {
                $pow(self, y)
            }
            #[inline]
            fn sin(self) -> Self {
                libm::$sin(self)
            }
            #[inline]
            fn cos(self) -> Self {
                libm::$cos(self)
            }
            #[inline]
            fn tan(self) -> Self {
                libm::$tan(self)
            }
            #[inline]
            fn tanh(self) -> Self {
                $tanh(self)
            }
            #[inline]
            fn asin(self) -> Self {
                libm::$asin(self)
            }
            #[inline]
            fn acos(self) -> Self {
                libm::$acos(self)
            }
            #[inline]
            fn sinh(self) -> Self {
                libm::$sinh(self)
            }
            #[inline]
            fn cosh(self) -> Self {
                libm::$cosh(self)
            }
            #[inline]
            fn hypot(self, other: Self) -> Self {
                libm::$hypot(self, other)
            }
            #[inline]
            fn atan2(self, other: Self) -> Self {
                libm::$atan2(self, other)
            }
            #[inline]
            fn mul_add(self, a: Self, b: Self) -> Self {
                libm::$fma(self, a, b)
            }
            // Written out: `core`'s `min` and `max` leave the sign of a zero open, and `libm`'s
            // are calls, which a loop over a block cannot vectorize.
            #[inline]
            fn min(self, other: Self) -> Self {
                if <$t>::is_nan(other) || self < other {
                    self
                } else {
                    other
                }
            }
            #[inline]
            fn max(self, other: Self) -> Self {
                // The NaN test is of `other`: in `peak = peak.max(x)` the chain from one call to
                // the next is then one comparison and one choice.
                if self >= other || <$t>::is_nan(other) {
                    self
                } else {
                    other
                }
            }
            #[inline]
            fn clamp(self, min: Self, max: Self) -> Self {
                if self < min {
                    min
                } else if self > max {
                    max
                } else {
                    self
                }
            }
            #[inline]
            fn signum(self) -> Self {
                if <$t>::is_nan(self) {
                    self
                } else {
                    // A bit operation: `core`'s, which a loop inlines and vectorizes.
                    <$t>::copysign(1.0, self)
                }
            }
            #[inline]
            fn is_nan(self) -> bool {
                <$t>::is_nan(self)
            }
            #[inline]
            fn is_finite(self) -> bool {
                libm::$abs(self) < $t::INFINITY
            }
        }
    };
}

mod sealed {
    /// Closes [`Real`](super::Real) to `f32` and `f64`.
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

real_impl!(
    f32, fabsf, floorf, ceilf, roundf, roundevenf, atanf, sqrtf, exp_f32, expm1f, log1pf, exp2f,
    logf, log10f, pow_f32, sinf, cosf, tanf, tanh_f32, atan2f, fmaf, copysignf, log2f, asinf,
    acosf, sinhf, coshf, hypotf
);
real_impl!(
    f64,
    fabs,
    floor,
    ceil,
    round,
    roundeven,
    atan,
    sqrt,
    libm::exp,
    expm1,
    log1p,
    exp2,
    log,
    log10,
    libm::pow,
    sin,
    cos,
    tan,
    libm::tanh,
    atan2,
    fma,
    copysign,
    log2,
    asin,
    acos,
    sinh,
    cosh,
    hypot
);

#[cfg(test)]
mod tests;
