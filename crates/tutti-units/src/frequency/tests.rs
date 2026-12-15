use super::*;

// What is deliberately *absent* is as load-bearing as what is present.
// These must not compile; the ledger is here so a future contributor does
// not "helpfully" add them.
//
// - `Hz / Hz -> FrequencyRatio` — `Hz / Hz` is the bare `f64`; the checked conversion is
//   `FrequencyRatio::new(f / base)`.
// - `Hz / Hz -> FrequencyRatio` — `Hz / Hz` is the bare `f64`; the checked conversion is
//   `FrequencyRatio::new(f / base)`.

/// `period` and `frequency` are the one route between a frequency and its cycle's time: they
/// are exact inverses at a power of two and refuse a value that has no period.
#[test]
fn a_frequency_and_its_period_are_one_route() {
    assert_eq!(Hz(1000.0).period(), Some(Seconds::new(0.001)));
    assert_eq!(Seconds::new(0.5).frequency(), Some(Hz(2.0)));
    assert_eq!(Hz(256.0).period(), Some(Seconds::new(0.003_906_25)));
    assert_eq!(Hz(256.0).period().unwrap().frequency(), Some(Hz(256.0)));
    for bad in [0.0f64, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(Hz(bad).period(), None, "{bad}");
    }
    // A subnormal time has a reciprocal past `f64::MAX`.
    for bad in [0.0f64, -1.0, f64::NAN, f64::INFINITY, 5e-324] {
        assert_eq!(Seconds::new(bad).frequency(), None, "{bad}");
    }
    assert_eq!(Seconds::new(1e-60).frequency(), Some(Hz(1e60)));
    assert_eq!(Hz::ZERO, Hz(0.0));
    assert_eq!(Seconds::ZERO, Seconds::ZERO);
}

/// A file header hands out a `u32`, which widens exactly.
#[test]
fn a_whole_hertz_rate_is_a_sample_rate() {
    assert_eq!(SampleRate::from_hz(48_000), Some(SampleRate::HZ_48000));
    assert_eq!(SampleRate::from_hz(0), None);
}

#[test]
fn sample_rate_orders_and_bounds_but_does_not_compose() {
    assert!(SampleRate::HZ_44100 < SampleRate::HZ_48000);
    assert_eq!(
        SampleRate::HZ_44100.max(SampleRate::HZ_48000),
        SampleRate::HZ_48000
    );
    assert_eq!(
        SampleRate::HZ_192000.clamp(SampleRate::HZ_44100, SampleRate::HZ_48000),
        SampleRate::HZ_48000
    );
    // Deliberately absent, per the omission ledger beside the definition:
    // `HZ_44100 + HZ_48000` (not a rate), `HZ_48000 * 2.0` (a scaled rate is a
    // different *device* rate), and `HZ_48000 / HZ_44100` (that quotient is a
    // sample-rate conversion ratio, which a consumer derives with its own guards).
}

#[test]
fn nyquist_crosses_from_clock_rate_to_signal_frequency() {
    assert_eq!(SampleRate::HZ_48000.nyquist_scaled(1.0), Hz(24_000.0));
    assert_eq!(SampleRate::HZ_44100.nyquist_scaled(1.0), Hz(22_050.0));

    // The margin is a fraction of *Nyquist*, not of the sample rate. The
    // call sites this replaced scaled the rate (`sr * 0.499`), so porting
    // one means doubling its constant — 0.499 of the rate is 0.998 of
    // Nyquist. Getting that backwards halves every filter's usable range,
    // so it is pinned here.
    assert_eq!(SampleRate::HZ_48000.nyquist_scaled(1.0), Hz(24_000.0));
    assert_eq!(SampleRate::HZ_48000.nyquist_scaled(0.5), Hz(12_000.0));
    let svf = SampleRate::HZ_48000.nyquist_scaled(0.998);
    assert!((svf.get() - 48_000.0 * 0.499).abs() < 1e-9);
}

#[test]
fn nyquist_scaled_refuses_to_exceed_nyquist() {
    // A margin above unity would hand back a frequency above Nyquist —
    // the exact aliasing bug the clamp exists to stop.
    assert_eq!(SampleRate::HZ_48000.nyquist_scaled(1.5), Hz(24_000.0));
    assert_eq!(SampleRate::HZ_48000.nyquist_scaled(-0.2), Hz::ZERO);
}

/// A rate is finite and above zero: `new` refuses every other raw, and keeps
/// the smallest positive and the largest finite ones.
#[test]
fn sample_rate_new_refuses_what_is_not_a_finite_positive_rate() {
    for bad in [
        0.0,
        -0.0,
        -1.0,
        -48_000.0,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        assert_eq!(SampleRate::new(bad), None, "{bad}");
    }
    for good in [f64::MIN_POSITIVE, 1e-300, 44_100.0, f64::MAX] {
        assert_eq!(SampleRate::new(good).map(SampleRate::get), Some(good));
    }
}

/// The named rates are the figures they are named for.
#[test]
fn the_named_sample_rates_are_their_figures() {
    let named = [
        (SampleRate::HZ_8000, 8_000.0),
        (SampleRate::HZ_22050, 22_050.0),
        (SampleRate::HZ_44100, 44_100.0),
        (SampleRate::HZ_48000, 48_000.0),
        (SampleRate::HZ_88200, 88_200.0),
        (SampleRate::HZ_96000, 96_000.0),
        (SampleRate::HZ_192000, 192_000.0),
    ];
    for (rate, hz) in named {
        assert_eq!(rate.get(), hz);
    }
}

#[test]
fn one_second_holds_the_rate_rounded_up_and_at_least_one_frame() {
    assert_eq!(SampleRate::HZ_44100.one_second(), Samples::new(44_100));
    assert_eq!(SampleRate::HZ_48000.one_second(), Samples::new(48_000));
    assert_eq!(
        SampleRate::new(44_100.5).unwrap().one_second(),
        Samples::new(44_101)
    );
    assert_eq!(SampleRate::new(0.2).unwrap().one_second(), Samples::new(1));
}

/// A frequency is the reciprocal of its period in `f64`, with no narrowing between.
#[test]
fn a_frequency_is_the_reciprocal_of_its_period() {
    assert_eq!(Hz(440.0).period(), Some(Seconds::new(1.0 / 440.0)));
    assert_eq!(Seconds::new(1.0 / 440.0).frequency(), Some(Hz(440.0)));
}

/// A kernel in `f32` narrows a `Hz` and its period once; each is the `f32` closed form within 1 ulp.
#[test]
fn a_frequency_narrows_to_the_f32_closed_form() {
    for hz in [20.0_f32, 261.625_58, 440.0, 1_000.0, 18_000.0] {
        let period = Hz(f64::from(hz)).period().unwrap().get() as f32;
        assert!((period - 1.0 / hz).abs() <= period * f32::EPSILON);
        let nyquist = SampleRate::new(f64::from(hz))
            .unwrap()
            .nyquist_scaled(1.0)
            .get() as f32;
        assert_eq!(nyquist, hz / 2.0);
    }
}

/// A sample rate crosses into data as its rate in hertz.
#[test]
fn a_sample_rate_is_a_quantity_of_its_hertz() {
    assert_eq!(
        <f64 as crate::Real>::from_unit(SampleRate::HZ_48000),
        48_000.0
    );
}

/// **A frequency of a quarter of the rate turns a quarter of `TAU` per frame, exactly.**
///
/// 12 kHz at 48 kHz is `f / fs = 0.25`, exact in binary; `TAU * 0.25` only moves the exponent,
/// so the result is `TAU / 4`, which is `FRAC_PI_2` bit for bit (`TAU` is `2 * PI`).
#[test]
fn a_quarter_rate_frequency_turns_a_quarter_turn_per_frame() {
    let w = Hz(12_000.0).to_radians_per_frame(SampleRate::HZ_48000);
    assert_eq!(w.get().to_bits(), core::f64::consts::FRAC_PI_2.to_bits());
    let w = Hz(24_000.0).to_radians_per_frame(SampleRate::HZ_48000);
    assert_eq!(w.get().to_bits(), core::f64::consts::PI.to_bits());
}

/// **`finite_or` returns the value itself when finite, `-0.0` included, else the fallback.**
#[test]
fn finite_or_keeps_a_finite_value_and_replaces_a_non_finite_one() {
    let fallback = Hz(440.0);
    assert_eq!(
        Hz(-0.0).finite_or(fallback).get().to_bits(),
        (-0.0_f64).to_bits()
    );
    assert_eq!(Hz(1e300).finite_or(fallback), Hz(1e300));
    assert_eq!(Hz(-3.5).finite_or(fallback), Hz(-3.5));
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(Hz(bad).finite_or(fallback), fallback, "{bad}");
    }
    // A NaN fallback is returned as given, not repaired.
    assert!(Hz(f64::NAN).finite_or(Hz(f64::NAN)).get().is_nan());
}

/// A cutoff of `fs / (2 pi)` has a time constant of one frame: the pole is `exp(-1)` and the
/// coefficient its complement. The two sum to one, and a low cutoff at a high rate keeps its
/// relative precision where `1 - pole` has none.
#[test]
fn a_cutoff_one_pole_is_exp_minus_one_at_a_frame_and_keeps_its_precision() {
    let rate = SampleRate::HZ_48000;
    let fc = Hz::new(48_000.0 / core::f64::consts::TAU);
    assert!((fc.to_one_pole_decay(rate) - (-1.0f64).exp()).abs() <= f64::EPSILON);
    let sum = fc.to_one_pole_decay(rate) + fc.to_one_pole_coefficient(rate);
    assert!((sum - 1.0).abs() <= f64::EPSILON);
    let rate = SampleRate::HZ_192000;
    for hz in [1.0, 1e-3] {
        let x = core::f64::consts::TAU * hz / rate.get();
        // `-expm1(-x) = x - x^2/2 + x^3/6 - x^4/24`, to a relative error under `x^4 / 120`.
        let series = x - x.powi(2) / 2.0 + x.powi(3) / 6.0 - x.powi(4) / 24.0;
        let got = Hz::new(hz).to_one_pole_coefficient(rate);
        assert!(
            ((got - series) / series).abs() < 1e-15,
            "{hz} Hz: {got} vs {series}"
        );
    }
    assert_eq!(Hz::ZERO.to_one_pole_coefficient(rate), 0.0);
    assert_eq!(Hz::ZERO.to_one_pole_decay(rate), 1.0);
}
