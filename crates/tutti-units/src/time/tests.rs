use super::*;

#[test]
fn seconds_to_samples_names_its_rounding() {
    // 0.5 s at 44100 is exactly 22050 frames — every variant agrees.
    assert_eq!(
        Seconds(0.5).to_samples(SampleRate::HZ_44100),
        Samples::new(22_050)
    );
    assert_eq!(
        Seconds(0.5).to_samples_floor(SampleRate::HZ_44100),
        Samples::new(22_050)
    );
    assert_eq!(
        Seconds(0.5).to_samples_ceil(SampleRate::HZ_44100),
        Samples::new(22_050)
    );

    // 10 ms at 44100 is 441.0; nudge it so the three diverge.
    let odd = Seconds(0.010_5);
    assert_eq!(
        odd.to_samples_floor(SampleRate::HZ_44100),
        Samples::new(463)
    );
    assert_eq!(odd.to_samples_ceil(SampleRate::HZ_44100), Samples::new(464));
    assert_eq!(odd.to_samples(SampleRate::HZ_44100), Samples::new(463));

    // Allocation must never under-size: ceil is >= nearest, always.
    for ms in 1..200 {
        let s = Seconds(ms as f64 * 0.001);
        assert!(s.to_samples_ceil(SampleRate::HZ_48000) >= s.to_samples(SampleRate::HZ_48000));
        assert!(s.to_samples(SampleRate::HZ_48000) >= s.to_samples_floor(SampleRate::HZ_48000));
    }
}

#[test]
fn seconds_to_samples_collapses_nonsense_to_zero() {
    // `NaN as usize` is already 0 and a negative cast already saturates —
    // this pins the behaviour so it is stated rather than inherited.
    assert_eq!(
        Seconds(f64::NAN).to_samples(SampleRate::HZ_48000),
        Samples::ZERO
    );
    assert_eq!(
        Seconds(f64::INFINITY).to_samples(SampleRate::HZ_48000),
        Samples::ZERO
    );
    assert_eq!(
        Seconds(-1.0).to_samples(SampleRate::HZ_48000),
        Samples::ZERO
    );
}

#[test]
fn seconds_to_samples_computes_wide_enough_for_a_long_render() {
    // f32 cannot represent frame counts past 2^24 (~6 min at 48k), which
    // is why the arithmetic widens to f64 before rounding.
    let hour = Seconds(3600.0);
    assert_eq!(
        hour.to_samples(SampleRate::HZ_48000),
        Samples::new(172_800_000)
    );
}

#[test]
fn seconds_to_samples_takes_the_typed_rate() {
    // The converter the DSP processors call: it takes the typed rate, so an
    // untyped rate in a processor field has to justify itself at the call.
    assert_eq!(
        Seconds(1.0).to_samples(SampleRate::HZ_48000),
        Samples::new(48_000)
    );
    // And the rounding split holds through the typed form.
    assert_eq!(
        Seconds(0.5).to_samples_floor(SampleRate::new(3.0).unwrap()),
        Samples::new(1)
    );
    assert_eq!(
        Seconds(0.5).to_samples_ceil(SampleRate::new(3.0).unwrap()),
        Samples::new(2)
    );
}

/// A `Seconds` names every frame: a frame count round-trips exactly through
/// seconds and back, well past the 256 s where an `f32` second (spacing 2^-15 s
/// at that point) stopped being able to, and out to a day at 192 kHz.
#[test]
fn a_seconds_round_trip_is_exact_for_every_frame_a_project_holds() {
    for rate in [
        SampleRate::HZ_48000,
        SampleRate::HZ_96000,
        SampleRate::HZ_192000,
    ] {
        let round_trips =
            |n: usize| Samples::new(n).to_seconds(rate).to_samples(rate) == Samples::new(n);
        let day = (86_400.0 * rate.get()) as usize;
        for n in (0..=day).step_by(9_973) {
            assert!(round_trips(n), "{n} frames at {rate:?}");
        }
        // The frames around 256 s at 48 kHz, where an `f32` first failed.
        for n in 12_288_000..12_288_400 {
            assert!(round_trips(n), "{n} frames at {rate:?}");
        }
    }
}

#[test]
fn frame_offset_keeps_the_sign_where_to_samples_clamps() {
    // -0.5 s at 48 kHz is exactly -24 000 frames.
    assert_eq!(Seconds(-0.5).to_frame_offset(SampleRate::HZ_48000), -24_000);
    assert_eq!(Seconds(0.5).to_frame_offset(SampleRate::HZ_48000), 24_000);
    assert_eq!(
        Seconds(-0.5).to_samples(SampleRate::HZ_48000),
        Samples::ZERO
    );
}

#[test]
fn frame_offset_rounds_to_nearest_half_away_from_zero() {
    // At 3 Hz, 1/9 s is a third of a frame.
    let rate = SampleRate::new(3.0).unwrap();
    let third = Seconds(1.0 / 9.0);
    let neg = Seconds(-1.0 / 9.0);
    assert_eq!(third.to_frame_offset(rate), 0);
    assert_eq!(neg.to_frame_offset(rate), 0);
    // Exactly half a frame (1/6 s at 3 Hz) rounds away from zero, either sign.
    assert_eq!(Seconds(0.5 / 3.0).to_frame_offset(rate), 1);
    assert_eq!(Seconds(-0.5 / 3.0).to_frame_offset(rate), -1);
    // Two thirds rounds away from zero, either sign.
    assert_eq!(Seconds(2.0 / 9.0).to_frame_offset(rate), 1);
    assert_eq!(Seconds(-2.0 / 9.0).to_frame_offset(rate), -1);
}

#[test]
fn frame_offset_of_nonsense_is_zero_and_huge_saturates() {
    assert_eq!(Seconds(f64::NAN).to_frame_offset(SampleRate::HZ_48000), 0);
    assert_eq!(
        Seconds(1e300).to_frame_offset(SampleRate::HZ_48000),
        i64::MAX
    );
    assert_eq!(
        Seconds(-1e300).to_frame_offset(SampleRate::HZ_48000),
        i64::MIN
    );
    assert_eq!(
        Seconds(f64::INFINITY).to_frame_offset(SampleRate::HZ_48000),
        i64::MAX
    );
    assert_eq!(
        Seconds(f64::NEG_INFINITY).to_frame_offset(SampleRate::HZ_48000),
        i64::MIN
    );
}

/// What `TimecodeFrames` deliberately lacks, beside the definition in `time.rs`:
///
/// - `Mul<TimecodeFrames>`: frames squared is no quantity; scaling is `Mul<f64>`.
/// - `Div<TimecodeFrames> -> f64`: a comparison is `<`; whole counts come from `floor`.
/// - `Rem`: a label wraps by its own fields, and `SmpteTimecode::from_frame_count`
///   owns the drop-frame wrap.
/// - a signed `floor`/`round`: a count before zero splits with `split`.
/// - `From<f64>`, `From<TimecodeFrames> for f64`: `new` and `get`.
///
/// Each replacement is asserted here.
#[test]
fn timecode_frames_omissions_have_their_replacements() {
    let frames = TimecodeFrames::new(2.5);
    assert_eq!(frames * 2.0, TimecodeFrames::new(5.0));
    assert!(frames < TimecodeFrames::from_count(3));
    assert_eq!(frames.floor(), 2);
    assert_eq!(TimecodeFrames::new(frames.get()), frames);
    assert_eq!(
        TimecodeFrames::new(-2.5).split().map(|(whole, _)| whole),
        Some(-3)
    );
}

/// `round` is nearest (half away from zero), `floor` is down, and a count no whole
/// number holds (NaN, negative) is 0, so a caller that needs a refusal checks first.
#[test]
fn timecode_frames_name_their_rounding() {
    assert_eq!(TimecodeFrames::new(2.5).round(), 3);
    assert_eq!(TimecodeFrames::new(2.5).floor(), 2);
    assert_eq!(TimecodeFrames::new(2.499).round(), 2);
    assert_eq!(TimecodeFrames::new(7.0).round(), 7);
    assert_eq!(TimecodeFrames::new(7.0).floor(), 7);
    for bad in [-1.5, f64::NAN, f64::NEG_INFINITY] {
        assert_eq!(TimecodeFrames::new(bad).round(), 0, "{bad}");
        assert_eq!(TimecodeFrames::new(bad).floor(), 0, "{bad}");
    }
    assert_eq!(TimecodeFrames::new(f64::INFINITY).floor(), u64::MAX);
}

/// `split` floors a count before zero (where `floor` gives 0), keeps the fraction in
/// `0..1`, and names no whole part for a count that has none.
#[test]
fn timecode_frames_split_signed_whole_and_fraction() {
    assert_eq!(
        TimecodeFrames::new(2.25).split(),
        Some((2, TimecodeFrames::new(0.25)))
    );
    assert_eq!(
        TimecodeFrames::new(-1.5).split(),
        Some((-2, TimecodeFrames::new(0.5)))
    );
    assert_eq!(
        TimecodeFrames::new(-3.0).split(),
        Some((-3, TimecodeFrames::ZERO))
    );
    let (whole, fraction) = TimecodeFrames::new(-0.75).split().unwrap();
    assert_eq!(whole, -1);
    assert_eq!(
        TimecodeFrames::new(whole as f64) + fraction,
        TimecodeFrames::new(-0.75)
    );
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 9.1e15, -9.1e15] {
        assert_eq!(TimecodeFrames::new(bad).split(), None, "{bad}");
    }
}

/// A whole count converts exactly both ways, and the counts add, scale and order as
/// frames do.
#[test]
fn timecode_frames_compose_as_a_count() {
    let five = TimecodeFrames::from_count(5);
    assert_eq!(five.floor(), 5);
    assert_eq!(five + TimecodeFrames::new(0.5), TimecodeFrames::new(5.5));
    assert_eq!(five * 2.0, TimecodeFrames::from_count(10));
    assert_eq!((-five).abs(), five);
    assert!(TimecodeFrames::new(1.5) < five);
    assert_eq!(
        five - TimecodeFrames::from_count(TimecodeFrames::new(5.25).floor()),
        TimecodeFrames::ZERO
    );
}

/// **A one-pole smoother built from `to_one_pole_coefficient` reaches `1 − e⁻¹`
/// of a unit step after `τ` seconds**, stepped per sample at `rate` and
/// per block through `to_one_pole_coefficient_over`.
#[test]
fn one_pole_step_response_reaches_one_minus_inverse_e_after_tau() {
    let want = 1.0 - (-1.0f64).exp();
    for (tau, rate) in [(0.01, 48_000.0), (0.5, 44_100.0), (2.0, 96_000.0)] {
        let c = Seconds(tau).to_one_pole_coefficient(SampleRate::new(rate).unwrap());
        let n = Seconds(tau)
            .to_samples(SampleRate::new(rate).unwrap())
            .get();
        let mut y = 0.0f64;
        for _ in 0..n {
            y += c * (1.0 - y);
        }
        assert!((y - want).abs() < 1e-4, "τ {tau} at {rate}: {y}");
    }
    // Stepped once per 10 ms block, τ = 100 ms: ten steps.
    let c = Seconds(0.1).to_one_pole_coefficient_over(Seconds(0.01));
    let mut y = 0.0f64;
    for _ in 0..10 {
        y += c * (1.0 - y);
    }
    assert!((y - want).abs() < 1e-5, "per block: {y}");
}

/// **A zero, negative or NaN time constant is instant (1); an infinite
/// one holds (0); a step form's empty step moves nothing.** And a long
/// time constant keeps a coefficient above zero.
///
/// A zero smoothing time is instant, never frozen.
#[test]
fn one_pole_zero_time_is_instant_and_bad_input_is_defined() {
    let sr = SampleRate::HZ_48000;
    for tau in [0.0, -0.0, -1.0, f64::NAN, f64::NEG_INFINITY] {
        assert_eq!(Seconds(tau).to_one_pole_coefficient(sr), 1.0, "τ {tau}");
        assert_eq!(
            Seconds(tau).to_one_pole_coefficient_over(Seconds(0.01)),
            1.0
        );
        assert_eq!(Seconds(tau).to_one_pole_coefficient_over(Seconds(0.0)), 1.0);
    }
    assert_eq!(Seconds(f64::INFINITY).to_one_pole_coefficient(sr), 0.0);
    for step in [0.0, -0.01, f64::NAN] {
        assert_eq!(
            Seconds(0.1).to_one_pole_coefficient_over(Seconds(step)),
            0.0
        );
    }
    // 1000 s at 48 kHz: about 2.08e-8, not cancelled to 0.
    let long = Seconds(1_000.0).to_one_pole_coefficient(sr);
    assert!((long * 48e6 - 1.0).abs() < 1e-6, "{long}");
    // Every finite positive input lands in [0, 1].
    for tau in [1e-9, 1e-3, 1.0, 1e6] {
        let c = Seconds(tau).to_one_pole_coefficient(sr);
        assert!((0.0..=1.0).contains(&c), "τ {tau}: {c}");
    }
}

/// `to_one_pole_coefficient` is the closed form `-expm1(-1 / (tau * rate))` to `1e-15` relative and
/// `to_one_pole_coefficient_over` is `-expm1(-step / tau)` to `1e-12` relative, both in `f64`; narrowed
/// once they are the closed form's `f32`.
#[test]
fn the_one_pole_coefficients_are_the_closed_form_in_f64() {
    for (tau, rate) in [
        (0.01_f64, 48_000.0_f64),
        (0.1, 44_100.0),
        (1_000.0, 96_000.0),
        (1e-5, 8_000.0),
    ] {
        let closed = -(-1.0 / (tau * rate)).exp_m1();
        let c = Seconds(tau).to_one_pole_coefficient(SampleRate::new(rate).unwrap());
        assert!(
            ((c - closed) / closed).abs() <= 1e-15,
            "τ {tau}: {c} vs {closed}"
        );
        assert_eq!(c as f32, closed as f32);
        let step = 1.0 / rate;
        let closed_over = -(-step / tau).exp_m1();
        let over = Seconds(tau).to_one_pole_coefficient_over(Seconds(step));
        assert!(
            ((over - closed_over) / closed_over).abs() <= 1e-12,
            "over, τ {tau}"
        );
        assert_eq!(over as f32, closed_over as f32);
    }
}

/// **The leave of a one-pole is `exp(-1 / (τ rate))`, held to the exponential's digits**: a time
/// constant of a twentieth of a frame leaves `exp(-20) = 2.06e-9` of the gap, and instant and
/// holding times are 0 and 1.
#[test]
fn one_pole_leave_is_the_exponential_and_is_not_cancelled() {
    let sr = SampleRate::HZ_48000;
    let tau = Seconds(0.05 / 48_000.0);
    assert_eq!(tau.to_one_pole_decay(sr), (-20.0f64).exp());
    for t in [0.0, -1.0, f64::NAN, f64::NEG_INFINITY] {
        assert_eq!(Seconds(t).to_one_pole_decay(sr), 0.0, "τ {t}");
    }
    assert_eq!(Seconds(f64::INFINITY).to_one_pole_decay(sr), 1.0);
    for t in [1e-6, 1e-3, 0.1, 10.0] {
        let (c, r) = (
            Seconds(t).to_one_pole_coefficient(sr),
            Seconds(t).to_one_pole_decay(sr),
        );
        assert!((c + r - 1.0).abs() < 1e-15, "τ {t}: {c} + {r}");
    }
}

/// **A long time constant keeps its relative precision.** At `n = tau * rate = 1e9` frames the
/// coefficient is `x - x^2/2 + x^3/6` for `x = 1e-9`, to a relative `1e-12`; `1 - exp(-x)` is off by
/// the rounding of `exp(-x)` near 1, about `1e-16 / 1e-9`, which is over `1e-8` relative.
#[test]
fn a_long_time_constant_keeps_its_relative_precision() {
    let sr = SampleRate::HZ_48000;
    let x = 1e-9f64;
    let series = x - x * x / 2.0 + x * x * x / 6.0;
    let tau = Seconds(1e9 / 48_000.0);
    let got = tau.to_one_pole_coefficient(sr);
    assert!(((got - series) / series).abs() < 1e-12, "{got} vs {series}");
    // The coefficient over a step of one frame is the same figure.
    let over = tau.to_one_pole_coefficient_over(Seconds(1.0 / 48_000.0));
    assert!(
        ((over - series) / series).abs() < 1e-12,
        "{over} vs {series}"
    );
    // The form this replaced fails the same bound.
    let naive = 1.0 - (-x).exp();
    assert!(((naive - series) / series).abs() > 1e-9, "{naive}");
}
