use super::*;
use crate::{Hz, PhaseIncrement, PhaseStep, ReadPosition, RunningPhase, SampleRate, Samples};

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

/// The bits of `min` and `max` where the answer is not one of two ordered numbers: a NaN loses
/// from either side, and of two zeros `min` gives the second and `max` the first.
fn extremes<R: Real + From<f32>>() {
    let bits = |x: R| Into::<f64>::into(x).to_bits();
    let v = |x: f32| R::from(x);
    let want = |x: f64| x.to_bits();
    for (a, b) in [(0.0_f32, -0.0_f32), (-0.0, 0.0)] {
        assert_eq!(bits(v(a).min(v(b))), want(f64::from(b)), "min({a}, {b})");
        assert_eq!(bits(v(a).max(v(b))), want(f64::from(a)), "max({a}, {b})");
    }
    for (a, b) in [(1.0_f32, 2.0_f32), (2.0, 1.0)] {
        assert_eq!(v(a).min(v(b)), v(1.0));
        assert_eq!(v(a).max(v(b)), v(2.0));
    }
    for x in [-3.0, 3.0] {
        for (a, b) in [(R::NAN, v(x)), (v(x), R::NAN)] {
            assert_eq!(a.min(b), v(x));
            assert_eq!(a.max(b), v(x));
        }
    }
    assert!(R::NAN.min(R::NAN).is_nan() && R::NAN.max(R::NAN).is_nan());
}

#[test]
fn min_and_max_choose_a_number_over_nan_and_a_stated_zero() {
    extremes::<f32>();
    extremes::<f64>();
}

/// `signum` is the sign of a zero and of an infinity as of any number, and hands a NaN back as
/// it came, sign and payload.
#[test]
fn signum_takes_the_sign_bit_and_returns_a_nan_as_it_came() {
    for (x, want) in [
        (0.0_f32, 1.0_f32),
        (-0.0, -1.0),
        (f32::INFINITY, 1.0),
        (f32::NEG_INFINITY, -1.0),
        (f32::from_bits(1), 1.0),
        (-f32::MIN_POSITIVE, -1.0),
    ] {
        assert_eq!(<f32 as Real>::signum(x).to_bits(), want.to_bits(), "{x}");
        let (x, want) = (f64::from(x), f64::from(want));
        assert_eq!(<f64 as Real>::signum(x).to_bits(), want.to_bits(), "{x}");
    }
    for bits in [0x7fc0_1234_u32, 0xffc0_0001, 0x7f80_0001] {
        let x = f32::from_bits(bits);
        assert_eq!(<f32 as Real>::signum(x).to_bits(), bits);
    }
    for bits in [0x7ff8_0000_0000_1234_u64, 0xfff8_0000_0000_0001] {
        let x = f64::from_bits(bits);
        assert_eq!(<f64 as Real>::signum(x).to_bits(), bits);
    }
}

fn phase_at(count: u64) -> RunningPhase {
    RunningPhase::ZERO.wrapping_add(PhaseStep::new(count))
}

#[test]
fn the_crossing_is_the_top_24_bits_over_two_to_the_24_at_f32() {
    for top in [0_u64, 1, 12_345, (1 << 23) + 1, (1 << 24) - 1] {
        // Garbage below the top 24 bits must not change the value.
        let low = (1_u64 << 40) - 1;
        let v = f32::from_phase(phase_at((top << 40) | low));
        assert_eq!(f64::from(v), top as f64 / 16_777_216.0, "top {top}");
    }
}

#[test]
fn the_crossing_is_the_top_53_bits_over_two_to_the_53_at_f64() {
    for top in [0_u64, 1, 0x1f_ffff_ffff_ffff, (1 << 52) + 7] {
        let v = f64::from_phase(phase_at((top << 11) | 0x7ff));
        assert_eq!(v, top as f64 / 9_007_199_254_740_992.0, "top {top}");
    }
}

#[test]
fn the_crossing_stays_below_one_for_the_largest_position_at_both_widths() {
    let last = phase_at(u64::MAX);
    assert!(f32::from_phase(last) < 1.0);
    assert!(f64::from_phase(last) < 1.0);
    assert_eq!(f32::from_phase(last), 1.0 - f32::EPSILON / 2.0);
    assert_eq!(f64::from_phase(last), 1.0 - f64::EPSILON / 2.0);
}

#[test]
fn the_crossing_is_monotone_in_the_position() {
    let mut prev32 = -1.0_f32;
    let mut prev64 = -1.0_f64;
    let mut counts: Vec<u64> = (0..4096_u64)
        .map(|k| k.wrapping_mul(0x0040_1001_0020_0401))
        .collect();
    counts.sort_unstable();
    for c in counts {
        let (a, b) = (f32::from_phase(phase_at(c)), f64::from_phase(phase_at(c)));
        assert!(a >= prev32 && b >= prev64, "count {c}");
        (prev32, prev64) = (a, b);
    }
}

/// The failure a float phase had: at 0.01 Hz and 192 kHz the step is 5.2e-8 cycles, and an `f32`
/// phase near 0.5 rounds each add to one ulp (6.0e-8), a rate 15% fast. The running phase read
/// through `f32` wraps on the period, to within one sample.
#[test]
fn an_f32_read_phase_at_001_hz_and_192_khz_completes_three_periods_to_within_a_sample() {
    let rate = SampleRate::new(192_000.0).unwrap();
    let step = PhaseStep::from(PhaseIncrement::from_frequency(Hz::new(0.01), rate));
    let period = 19_200_000_u64;
    let mut p = RunningPhase::ZERO;
    let mut wraps = 0_u32;
    let mut last = 0.0_f32;
    for n in 1..=3 * period {
        p = p.wrapping_add(step);
        let v = f32::from_phase(p);
        if v < last {
            wraps += 1;
            // The wrap lands on a multiple of the period, to within one sample.
            let k = n / period;
            assert!(n.abs_diff(k * period) <= 1, "wrap at {n}");
        }
        last = v;
    }
    assert_eq!(wraps, 2);
    assert!(f32::from_phase(p) < 1e-6 || f32::from_phase(p) > 1.0 - 1e-6);
}

fn split<F: Real>(p: ReadPosition) -> (Samples, F) {
    (p.frames(), F::from_fraction_bits(p.fraction_bits()))
}

#[test]
fn the_split_is_the_whole_frames_and_the_top_24_fraction_bits_over_two_to_the_24_at_f32() {
    for top in [0_u64, 1, 12_345, (1 << 23) + 1, (1 << 24) - 1] {
        // Garbage below the top 24 fraction bits must not change the value.
        let (whole, frac) = split::<f32>(ReadPosition::new((7_u64 << 32) | (top << 8) | 0xff));
        assert_eq!(whole, Samples::new(7));
        assert_eq!(f64::from(frac), top as f64 / 16_777_216.0, "top {top}");
    }
}

#[test]
fn the_split_is_the_whole_32_fraction_bits_over_two_to_the_32_at_f64() {
    for low in [0_u64, 1, 0x8000_0000, 0xffff_ffff] {
        let (whole, frac) = split::<f64>(ReadPosition::new((1_900_800_u64 << 32) | low));
        assert_eq!(whole, Samples::new(1_900_800));
        assert_eq!(
            frac,
            low as f64 / ReadPosition::COUNTS_PER_FRAME,
            "low {low}"
        );
    }
}

#[test]
fn the_split_fraction_stays_below_one_for_the_largest_position_at_both_widths() {
    let (whole, f32_frac) = split::<f32>(ReadPosition::MAX);
    assert_eq!(whole, Samples::new(u32::MAX as usize));
    assert!(f32_frac < 1.0);
    assert!(split::<f64>(ReadPosition::MAX).1 < 1.0);
}

/// A fraction word keeps its top mantissa bits: 0 is 0, `2^63` is a half, and the largest word is
/// `1 - 2^-digits`, below 1 (`u64::MAX as f32 / 2^64` would round to exactly 1).
#[test]
fn a_fraction_word_truncates_to_the_width_and_stays_below_one() {
    assert_eq!(f32::from_fraction_bits(0), 0.0);
    assert_eq!(f64::from_fraction_bits(0), 0.0);
    assert_eq!(f32::from_fraction_bits(1 << 63), 0.5);
    assert_eq!(f64::from_fraction_bits(1 << 63), 0.5);
    assert_eq!(f32::from_fraction_bits(u64::MAX), 1.0 - 2f32.powi(-24));
    assert_eq!(f64::from_fraction_bits(u64::MAX), 1.0 - 2f64.powi(-53));
    assert!(f32::from_fraction_bits(u64::MAX) < 1.0);
}

/// The top `MANTISSA_DIGITS` bits (at most `cap`) as an integer over a power of two, exactly,
/// and below 1.
fn fraction_oracle<F: Real>(bits: u64, width: u32, cap: u32) -> (F, f64) {
    let digits = F::MANTISSA_DIGITS.min(cap);
    let want = (bits >> (width - digits)) as f64 / 2f64.powi(digits as i32);
    (F::lit(want), want)
}

fn fraction_pins<F: Real>() {
    let mut words = vec![0, 1, 1 << 63, u64::MAX];
    words.extend((0..64).map(|b| 1u64 << b));
    words.extend((0..4096u64).map(|i| i.wrapping_mul(0x9E37_79B9_7F4A_7C15)));
    for bits in words {
        let (want, exact) = fraction_oracle::<F>(bits, 64, 64);
        let got = F::from_fraction_bits(bits);
        assert_eq!(got, want, "from_fraction_bits {bits:#x}");
        assert_eq!(Into::<f64>::into(got), exact);
        assert!(got < F::ONE);
        assert_eq!(F::from_phase(phase_at(bits)), got);

        let pos = ReadPosition::new(bits);
        let frac = bits & ((1 << ReadPosition::FRACTION_BITS) - 1);
        let (want, _) = fraction_oracle::<F>(
            frac,
            ReadPosition::FRACTION_BITS,
            ReadPosition::FRACTION_BITS,
        );
        let got = F::from_fraction_bits(pos.fraction_bits());
        assert_eq!(got, want, "position fraction {bits:#x}");
        assert!(got < F::ONE);
    }
}

#[test]
fn f32_fraction_crossings_truncate_exactly_below_one() {
    fraction_pins::<f32>();
}

#[test]
fn f64_fraction_crossings_truncate_exactly_below_one() {
    fraction_pins::<f64>();
}

fn near<R: Real>(got: R, want: f64) {
    let (got, tol): (f64, f64) = (got.into(), 4.0 * R::EPSILON.into());
    assert!(
        (got - want).abs() <= tol * want.abs().max(1.0),
        "{got} is not {want}"
    );
}

/// Each function is checked against an exact identity.
fn identities<R: Real + From<f32>>() {
    let v = |x: f32| R::from(x);
    assert_eq!(v(8.0).log2(), v(3.0));
    assert_eq!(v(0.25).log2(), v(-2.0));
    assert_eq!(v(1.0).log2(), v(0.0));
    assert_eq!(v(3.0).hypot(v(4.0)), v(5.0));
    assert_eq!(v(-3.0).hypot(v(4.0)), v(5.0));
    assert_eq!(v(5.0).hypot(v(12.0)), v(13.0));
    near(v(1.0).asin(), core::f64::consts::FRAC_PI_2);
    near(v(-1.0).asin(), -core::f64::consts::FRAC_PI_2);
    assert_eq!(v(0.0).asin(), v(0.0));
    assert_eq!(v(1.0).acos(), v(0.0));
    near(v(0.0).acos(), core::f64::consts::FRAC_PI_2);
    near(v(-1.0).acos(), core::f64::consts::PI);
    assert!(v(1.5).asin().is_nan() && v(-1.5).acos().is_nan());
    assert_eq!(v(0.0).cosh(), v(1.0));
    assert_eq!(v(0.0).sinh(), v(0.0));
    // `sinh` is odd and `cosh` is even.
    for x in [0.25, 1.0, 2.5] {
        assert_eq!(v(-x).sinh(), -v(x).sinh());
        assert_eq!(v(-x).cosh(), v(x).cosh());
    }
    // cosh² - sinh² = 1.
    let x = v(0.75);
    near(x.cosh() * x.cosh() - x.sinh() * x.sinh(), 1.0);
}

#[test]
fn log2_hypot_and_the_inverse_and_hyperbolic_functions_hold_their_identities() {
    identities::<f32>();
    identities::<f64>();
}
