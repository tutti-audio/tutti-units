use super::*;
use crate::Hz;

fn rounds<R: Real + From<f32>>() {
    let v = |x: f32| R::from(x);
    assert_eq!(v(0.5).round_ties_even(), v(0.0));
    assert_eq!(v(1.5).round_ties_even(), v(2.0));
    assert_eq!(v(2.5).round_ties_even(), v(2.0));
    assert_eq!(v(0.5).round(), v(1.0));
    assert_eq!(v(1.5).round(), v(2.0));
    assert_eq!(v(2.5).round(), v(3.0));
    assert_eq!(v(-0.5).round(), v(-1.0));
    assert_eq!(v(-0.5).round_ties_even(), v(0.0));
    assert!(v(-0.5).round_ties_even().signum() < v(0.0));
}

#[test]
fn from_unit_saturates_a_finite_quantity_to_a_finite_f32() {
    assert_eq!(f32::from_unit(Hz::new(1e300)), f32::MAX);
    assert_eq!(f32::from_unit(Hz::new(-1e300)), -f32::MAX);
    assert!(f32::from_unit(Hz::new(f64::NAN)).is_nan());
    assert_eq!(f32::from_unit(Hz::new(440.0)), 440.0f32);
}

#[test]
fn from_unit_at_f64_is_the_raw_value_when_finite() {
    for x in [0.1, 1e300, -1e-300, 48_000.0] {
        assert_eq!(f64::from_unit(Hz::new(x)), x);
    }
}

#[test]
fn from_unit_saturates_an_infinite_quantity_at_both_widths() {
    assert_eq!(f32::from_unit(Hz::new(f64::INFINITY)), f32::MAX);
    assert_eq!(f32::from_unit(Hz::new(f64::NEG_INFINITY)), -f32::MAX);
    assert_eq!(f64::from_unit(Hz::new(f64::INFINITY)), f64::MAX);
    assert_eq!(f64::from_unit(Hz::new(f64::NEG_INFINITY)), -f64::MAX);
    assert!(f64::from_unit(Hz::new(f64::NAN)).is_nan());
}

#[test]
fn from_design_saturates_a_figure_and_keeps_nan_at_both_widths() {
    assert_eq!(f32::from_design(1e300), f32::MAX);
    assert_eq!(f32::from_design(-1e300), -f32::MAX);
    assert_eq!(f32::from_design(f64::INFINITY), f32::MAX);
    assert_eq!(f64::from_design(f64::NEG_INFINITY), -f64::MAX);
    assert!(f32::from_design(f64::NAN).is_nan());
    assert!(f64::from_design(f64::NAN).is_nan());
    assert_eq!(f32::from_design(0.5), 0.5_f32);
    for x in [0.1, 1e300, -1e-300, 0.999_999_999] {
        assert_eq!(f64::from_design(x), x);
    }
}

#[test]
fn a_ranged_f64_and_a_unit_are_both_quantities() {
    use crate::{Normalized, Quantity};
    let n = Normalized::new(0.25).unwrap();
    assert_eq!(Quantity::get(n), n.get());
    assert_eq!(Quantity::get(Hz::new(440.0)), 440.0);
    assert_eq!(f32::from_unit(n), 0.25_f32);
}

#[test]
fn lit_is_the_literal_at_the_width() {
    assert_eq!(f32::lit(0.1), 0.1f32);
    assert_eq!(f64::lit(0.1), 0.1);
}

#[test]
fn a_count_is_exact_to_the_mantissa_and_rounds_to_nearest_above() {
    assert_eq!(f32::from_count(0), 0.0);
    assert_eq!(f64::from_count(0), 0.0);
    assert_eq!(f32::from_count(1 << 24), 16_777_216.0);
    assert_eq!(f64::from_count(1 << 24), 16_777_216.0);
    assert_eq!(f32::from_count((1 << 24) + 1), 16_777_216.0, "ties to even");
    assert_eq!(f64::from_count((1 << 24) + 1), 16_777_217.0);
    assert_eq!(f64::from_count(u32::MAX), 4_294_967_295.0);
}

#[test]
fn exp_m1_is_zero_at_zero_and_exact_near_zero() {
    assert_eq!(<f32 as Real>::exp_m1(0.0), 0.0);
    assert_eq!(<f64 as Real>::exp_m1(0.0), 0.0);
    // e^x - 1 = x + x^2/2 + ..., so at 1e-10 the result is x + 5e-21 to within
    // an ulp; `exp(x) - 1` is off by ~1e-16, a million ulps of the result.
    let x = 1e-10_f64;
    let exact = x + x * x / 2.0;
    assert!((<f64 as Real>::exp_m1(x) - exact).abs() <= exact * f64::EPSILON);
    assert!((<f64 as Real>::exp(x) - 1.0 - exact).abs() > exact * 1e-8);
    let y = 1e-10_f32;
    assert!((<f32 as Real>::exp_m1(y) - y).abs() <= y * f32::EPSILON);
}

#[test]
fn ln_1p_is_zero_at_zero_and_exact_near_zero_at_both_widths() {
    assert_eq!(<f32 as Real>::ln_1p(0.0), 0.0);
    assert_eq!(<f64 as Real>::ln_1p(0.0), 0.0);
    // ln(1 + x) = x - x^2/2 + ..., so at 1e-10 the result is x - 5e-21 to within an
    // ulp; `ln(1 + x)` is off by ~1e-16, about 1e10 ulps of the result.
    let x = 1e-10_f64;
    let exact = x - x * x / 2.0;
    assert!((<f64 as Real>::ln_1p(x) - exact).abs() <= exact * f64::EPSILON);
    assert!((<f64 as Real>::ln(1.0 + x) - exact).abs() > exact * 1e-8);
    // At f32, `1 + 1e-6` rounds to a multiple of 2^-23, so the naive form is off by
    // up to 6% of the result.
    let y = 1e-6_f32;
    let exact = f64::from(y) - f64::from(y) * f64::from(y) / 2.0;
    let got = f64::from(<f32 as Real>::ln_1p(y));
    assert!((got - exact).abs() <= exact * f64::from(f32::EPSILON));
    let naive = f64::from(<f32 as Real>::ln(1.0 + y));
    assert!((naive - exact).abs() > exact * 1e-2);
}

#[test]
fn ln_1p_of_one_is_ln_two() {
    assert!((<f64 as Real>::ln_1p(1.0) - core::f64::consts::LN_2).abs() <= f64::EPSILON);
    assert!((<f32 as Real>::ln_1p(1.0) - core::f32::consts::LN_2).abs() <= f32::EPSILON);
}

#[test]
fn mantissa_digits_are_the_ieee_significand_widths() {
    assert_eq!(<f32 as Real>::MANTISSA_DIGITS, 24);
    assert_eq!(<f64 as Real>::MANTISSA_DIGITS, 53);
}

#[test]
fn rounding_ties_follow_ieee_754() {
    rounds::<f32>();
    rounds::<f64>();
}

#[test]
fn atan_of_one_is_a_quarter_pi_and_sqrt_of_four_is_two() {
    assert!((<f64 as Real>::atan(1.0) - core::f64::consts::FRAC_PI_4).abs() < 1e-15);
    assert!((<f32 as Real>::atan(1.0) - core::f32::consts::FRAC_PI_4).abs() < 1e-7);
    assert_eq!(<f32 as Real>::sqrt(4.0), 2.0);
    assert_eq!(<f64 as Real>::sqrt(4.0), 2.0);
}
