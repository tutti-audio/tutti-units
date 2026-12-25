use super::*;

use crate::{Azimuth, Elevation};

/// Whether `got` narrowed to `f32` is within `ulps` units in the last place of
/// the `f32` closed form `want`.
fn narrows_to(got: f64, want: f32, ulps: u32) -> bool {
    let narrowed = got as f32;
    let (a, b) = (narrowed.to_bits() as i64, want.to_bits() as i64);
    (a - b).unsigned_abs() <= u64::from(ulps)
}

const CYCLE: f64 = 18_446_744_073_709_551_616.0;

#[test]
fn phase_wrap_lands_a_negative_phase_in_range() {
    // `%` and `fract` keep the sign of the input, so a negative phase would
    // stay negative and index off the front of a shape table.
    assert_eq!(-0.25_f64 % 1.0, -0.25);
    assert_eq!((-0.25_f64).fract(), -0.25);
    // `rem_euclid` — the only wrap `Phase` performs.
    assert_eq!(Phase::wrapped(-0.25), Some(Phase(0.75)));

    assert_eq!(Phase::wrapped(1.25), Some(Phase(0.25)));
    assert_eq!(Phase::wrapped(0.5), Some(Phase(0.5)));
    // Many turns out, either direction, still lands in range.
    assert_eq!(Phase::wrapped(-3.25), Some(Phase(0.75)));
    assert_eq!(Phase::wrapped(7.5), Some(Phase(0.5)));
}

/// `wrapped`'s two shortcuts are `rem_euclid`, bit for bit — including at
/// the edges of each range, where a sloppier wrap (`v - 1.0` for all
/// `v >= 1`, or `< 1.0` tested as `<= 1.0`) would hand back `1.0`, which is
/// not a phase.
#[test]
fn the_wrap_shortcuts_are_rem_euclid_exactly() {
    let mut probes = vec![
        0.0f64,
        -0.0,
        1.0,
        2.0,
        -1.0,
        f64::MIN_POSITIVE,
        1.0 - f64::EPSILON / 2.0,
        1.0 + f64::EPSILON,
        2.0 - f64::EPSILON,
        f64::NAN,
        f64::INFINITY,
    ];
    let mut state = 0x1234_5678_u32;
    for _ in 0..20_000 {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        probes.push((state >> 8) as f64 / (1u32 << 24) as f64 * 6.0 - 2.0);
    }
    for v in probes {
        // A `Phase` holds no negative zero, so `-0.0` is compared as `+0.0`.
        let want = v.rem_euclid(1.0) + 0.0;
        let Some(got) = Phase::wrapped(v).map(Phase::get) else {
            assert!(
                want.is_nan(),
                "wrapped({v:e}) refused, rem_euclid gives {want:e}"
            );
            continue;
        };
        assert!(
            got.to_bits() == want.to_bits(),
            "wrapped({v:e}) = {got:e}, rem_euclid gives {want:e}"
        );
    }
}

#[test]
fn phase_advances_backwards_without_escaping_the_cycle() {
    // A reverse-rate modulator: the case a sign-preserving wrap breaks.
    let p = Phase(0.1).wrapping_add(PhaseIncrement(-0.25));
    assert_eq!(p, Some(Phase(0.85)));
    assert!((0.0..1.0).contains(&p.unwrap().get()));

    // Forward across the seam.
    assert_eq!(
        Phase(0.9).wrapping_add(PhaseIncrement(0.25)),
        Phase::wrapped(1.15)
    );

    // Walking a full cycle backwards stays in range at every step.
    let mut cursor = Phase::START;
    for _ in 0..40 {
        cursor = cursor.wrapping_add(PhaseIncrement(-0.1)).unwrap();
        assert!((0.0..1.0).contains(&cursor.get()));
    }
}

#[test]
fn phase_increment_derives_from_frequency_and_rate() {
    // One cycle per second at 100 Hz sampling = 1/100 turn per sample.
    assert_eq!(
        PhaseIncrement::from_frequency(Hz::new(1.0), SampleRate::new(100.0).unwrap()),
        PhaseIncrement(0.01)
    );
}

/// `wrapped_signed` holds `[-pi, pi)` exactly for every finite input, with
/// `pi` the `f64` constant, and is the identity inside it.
///
/// The figures are `x mod 2pi` taken from a 80-digit evaluation, not from
/// the code under test. Up to `2^24` the result is within one `f64` ulp of
/// it; beyond that only the range is asserted, since the `f64` `2pi` no
/// longer holds the turn count.
#[test]
fn wrapped_signed_holds_its_range_exactly() {
    use core::f64::consts::PI;
    let in_range = |w: f64| (-PI..PI).contains(&w);
    let near = |w: f64, want: f64| (w - want).abs() < 3.0e-7;

    // Identity inside, bits and all: both ends of the closed side, the
    // largest value under `pi`, the zeros and the subnormals.
    for x in [
        -PI,
        PI.next_down(),
        0.0,
        -0.0,
        1.0,
        -1.0,
        f64::MIN_POSITIVE,
        -f64::MIN_POSITIVE,
        f64::from_bits(1),
        -f64::from_bits(1),
        f64::from_bits(0x007f_ffff),
    ] {
        assert_eq!(Radians(x).wrapped_signed().get().to_bits(), x.to_bits());
    }

    // `+pi` is the excluded end and folds to `-pi`.
    assert_eq!(Radians(PI).wrapped_signed(), Radians(-PI));

    // `x mod 2pi` into `[-pi, pi)`, exact to 80 digits.
    for (x, want) in [
        (3.0 * PI, -3.141_592_629_740_032_3),
        (16_384.0, -2.547_281_124_361_531_6),
        (33_554_432.0, -1.787_937_733_360_393_9),
        (1.0e6, -0.357_564_167_085_735),
        (-1.0e6, 0.357_564_167_085_735),
    ] {
        let w = Radians(x).wrapped_signed().get();
        assert!(in_range(w) && near(w, want), "{x:e} -> {w:e}, want {want}");
    }
    // The value just under `pi` that rounds to `pi` is the excluded end.
    assert_eq!(Radians(-3.0 * PI).wrapped_signed(), Radians(-PI));

    // Every magnitude, up to the largest finite `f64` and down to the
    // subnormals, in both signs.
    for bits in (1..0x7ff0_0000_0000_0000_u64).step_by(0x0003_1000_0000_1003) {
        let x = f64::from_bits(bits);
        for v in [x, -x, x.next_up(), x.next_down()] {
            let w = Radians(v).wrapped_signed().get();
            assert!(in_range(w), "{v:e} -> {w:e}");
        }
    }
    for v in [f64::MAX, -f64::MAX, f64::MAX.next_down(), f64::MIN] {
        let w = Radians(v).wrapped_signed().get();
        assert!(in_range(w), "{v:e} -> {w:e}");
    }
}

/// `Radians` wraps through `wrapped_signed`, never a saturating clamp.
#[test]
fn radians_wrap_signed_rather_than_saturating() {
    let pi = core::f64::consts::PI;

    // A deviation of +3pi/2 is really -pi/2. Keeping the larger number
    // moves a partial the wrong way round the circle.
    assert!((Radians(1.5 * pi).wrapped_signed().get() - (-0.5 * pi)).abs() < 1e-15);
    assert!((Radians(-1.5 * pi).wrapped_signed().get() - (0.5 * pi)).abs() < 1e-15);

    // Already inside: unchanged.
    assert_eq!(Radians(0.0).wrapped_signed(), Radians(0.0));

    // Half-open at +pi, which folds to -pi — the same point on the circle,
    // and the same convention `Phase::wrapped` uses at the top of a cycle.
    assert_eq!(Radians(pi).wrapped_signed(), Radians(-pi));

    // Arithmetic, not iteration: a phase accumulated over minutes of audio
    // wraps in constant time. The `while` loop this replaced ran once per
    // turn, on the audio thread.
    let far = Radians(1.0e6).wrapped_signed().get();
    assert!((-pi..pi).contains(&far), "{far}");
}

#[test]
fn turns_and_radians_convert_both_ways() {
    assert_eq!(Phase(0.5).to_radians(), Radians(core::f64::consts::PI));
    assert_eq!(Phase::START.to_radians(), Radians(0.0));
    assert_eq!(Radians::TAU.to_phase(), Some(Phase::START));
    assert_eq!(Radians(core::f64::consts::PI).to_phase(), Some(Phase(0.5)));

    // A quarter turn is the sine peak — the check that the units line up
    // rather than being off by tau somewhere.
    assert_eq!(Phase(0.25).to_radians().sin(), 1.0);
    assert_eq!(Phase::START.to_radians().cos(), 1.0);

    // Degrees reach radians too, so a panner converts once instead of
    // hand-multiplying by pi/180 at each trig call.
    assert_eq!(
        Azimuth::new(180.0).to_radians(),
        Radians(core::f64::consts::PI)
    );
    assert_eq!(Elevation::NEUTRAL.to_radians(), Radians(0.0));
}

#[test]
fn phase_sin_is_sine_of_a_turn() {
    assert_eq!(Phase::START.sin(), 0.0);
    assert_eq!(Phase(0.25).sin(), 1.0);
    assert_eq!(Phase(0.75).sin(), -1.0);
    assert!(Phase(0.5).sin().abs() < 1e-15);
    assert!((Phase(1.0 / 12.0).sin() - 0.5).abs() < 1e-15);
}

/// The f64 sine of a phase and the f64 sine of its radians are one function
/// to within f64 precision, over a whole turn.
#[test]
fn phase_sin_and_radians_sin_agree_to_f64_precision() {
    for i in 0..=1024u16 {
        let p = Phase(f64::from(i) / 1024.0);
        let (a, b) = (p.sin(), p.to_radians().sin());
        assert!((a - b).abs() < 1e-15, "{p:?}: {a} vs {b}");
    }
}

/// An `f32` signal path narrows an angle converter's `f64` result once; that
/// value is the `f32` closed form to within 2 ulp: the sine of a twelfth of a
/// turn is 1/2, of a quarter of the circle 1, and the cosine of a third of a
/// turn is -1/2.
#[test]
fn the_trig_converters_narrow_to_the_f32_closed_forms() {
    assert!(narrows_to(Phase(1.0 / 12.0).sin(), 0.5, 2));
    assert!(narrows_to(
        Phase(0.125).sin(),
        core::f32::consts::FRAC_1_SQRT_2,
        2
    ));
    assert!(narrows_to(
        Radians(core::f64::consts::FRAC_PI_6).sin(),
        0.5,
        2
    ));
    assert!(narrows_to(
        Radians(core::f64::consts::FRAC_PI_3).cos(),
        0.5,
        2
    ));
    assert!(narrows_to(
        Radians(2.0 * core::f64::consts::FRAC_PI_3).cos(),
        -0.5,
        2
    ));
}

/// Degrees reach radians as the `f32` constants `pi/2`, `pi` and `pi/6`, to
/// within 1 ulp once narrowed.
#[test]
fn degrees_narrow_to_the_f32_radian_constants() {
    use core::f32::consts::{FRAC_PI_2, FRAC_PI_6, PI};
    assert!(narrows_to(
        Azimuth::new(90.0).to_radians().get(),
        FRAC_PI_2,
        1
    ));
    assert!(narrows_to(Azimuth::new(180.0).to_radians().get(), PI, 1));
    assert!(narrows_to(
        Elevation::new(30.0).unwrap().to_radians().get(),
        FRAC_PI_6,
        1
    ));
}

/// The wraps and the phase step narrow to the `f32` figures: 190 degrees is
/// -170, a quarter-turn offset from a half turn is 0.75, and 1 kHz at 48 kHz steps
/// `1/48` of a turn.
#[test]
fn the_wraps_and_the_phase_step_narrow_to_the_f32_figures() {
    assert!(narrows_to(Azimuth::new(190.0).wrap().get(), -170.0, 0));
    assert!(narrows_to(
        Azimuth::new(170.0)
            .shortest_arc_to(Azimuth::new(-170.0))
            .get(),
        20.0,
        0
    ));
    assert!(narrows_to(
        Phase(0.5).wrapping_add(PhaseIncrement(0.25)).unwrap().get(),
        0.75,
        0
    ));
    // 7 - 2pi = 0.716_814_692_8 (from a 20-digit evaluation).
    assert!(narrows_to(
        Radians(7.0).wrapped_signed().get(),
        0.716_814_7,
        1
    ));
    let step = PhaseIncrement::from_frequency(Hz::new(1000.0), SampleRate::HZ_48000);
    assert!(narrows_to(step.get(), 1.0 / 48.0, 1));
}

#[test]
fn running_phase_at_a_quarter_turn_is_two_to_the_62() {
    assert_eq!(RunningPhase::at(Phase(0.25)).get(), 1_u64 << 62);
    assert_eq!(RunningPhase::at(Phase(0.5)).get(), 1_u64 << 63);
    assert_eq!(RunningPhase::at(Phase::START), RunningPhase::ZERO);
}

#[test]
fn running_phase_at_wraps_a_setting_and_holds_a_non_finite_one_at_the_start() {
    assert_eq!(RunningPhase::at(Phase(1.25)).get(), 1_u64 << 62);
    assert_eq!(RunningPhase::at(Phase(-0.25)).get(), 3 * (1_u64 << 62));
    assert_eq!(RunningPhase::at(Phase(f64::NAN)), RunningPhase::ZERO);
    assert_eq!(RunningPhase::at(Phase(f64::INFINITY)), RunningPhase::ZERO);
}

#[test]
fn a_step_of_two_to_the_k_wraps_to_the_start_after_two_to_the_64_minus_k_steps() {
    // 2^k * 2^(64-k) = 2^64 = 0 mod 2^64, and one step fewer is 2^64 - 2^k, not 0.
    for k in [40_u32, 52, 60, 63] {
        let step = PhaseStep::new(1_u64 << k);
        let n = 1_u64 << (64 - k);
        let mut p = RunningPhase::ZERO;
        for _ in 0..n - 1 {
            p = p.wrapping_add(step);
        }
        assert_eq!(p.get(), (1_u64 << k).wrapping_neg(), "k {k}");
        assert_eq!(p.wrapping_add(step), RunningPhase::ZERO, "k {k}");
    }
}

#[test]
fn n_steps_are_n_times_the_step_modulo_two_to_the_64() {
    let step = PhaseStep::new(0x0123_4567_89ab_cdef);
    let n = 1_000_003_u64;
    let mut p = RunningPhase::at(Phase(0.125));
    for _ in 0..n {
        p = p.wrapping_add(step);
    }
    let expect = (1_u64 << 61).wrapping_add(n.wrapping_mul(0x0123_4567_89ab_cdef));
    assert_eq!(p.get(), expect);
}

#[test]
fn a_negative_increment_steps_backwards_by_its_complement() {
    let fwd = PhaseStep::from(PhaseIncrement(0.125));
    let back = PhaseStep::from(PhaseIncrement(-0.125));
    assert_eq!(fwd.get(), 1_u64 << 61);
    assert_eq!(fwd.get().wrapping_add(back.get()), 0);
    let p = RunningPhase::at(Phase(0.5)).wrapping_add(back);
    assert_eq!(p.get(), 3 * (1_u64 << 61));
}

#[test]
fn a_non_finite_increment_is_a_zero_step() {
    for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(PhaseStep::from(PhaseIncrement(x)), PhaseStep::ZERO);
    }
}

#[test]
fn a_slow_lfo_step_is_exact_to_one_count_and_a_period_returns_to_the_start() {
    // 0.01 Hz at 192 kHz: a period is 19.2e6 samples.
    let inc = PhaseIncrement::from_frequency(Hz::new(0.01), SampleRate::HZ_192000);
    let step = PhaseStep::from(inc);
    // Within one count (2^-64 cycles, truncation) of the exact rational 1 / 19.2e6 of a cycle.
    let exact = CYCLE / 19_200_000.0;
    assert!((step.get() as f64 - exact).abs() <= 1.0, "{}", step.get());
    let mut p = RunningPhase::ZERO;
    for _ in 0..19_200_000_u64 {
        p = p.wrapping_add(step);
    }
    // 19.2e6 steps carry at most 19.2e6 counts of error: 1e-12 of a cycle.
    let residue = p.get().min(p.get().wrapping_neg());
    assert!(
        residue <= 19_200_000,
        "{residue} counts away from the start"
    );
}

#[test]
fn an_increment_of_a_cycle_and_a_quarter_steps_a_quarter() {
    assert_eq!(PhaseStep::from(PhaseIncrement(1.25)).get(), 1_u64 << 62);
}

#[test]
fn an_increment_of_half_a_cycle_is_two_to_the_63() {
    assert_eq!(PhaseStep::from(PhaseIncrement(0.5)).get(), 1_u64 << 63);
}

#[test]
fn a_negative_increment_steps_back_by_the_two_s_complement_of_the_positive_step() {
    for x in [1e-20, 2f64.powi(-40), 1.0 / 19.2e6, 0.125] {
        assert_eq!(
            PhaseStep::from(PhaseIncrement(-x)).get(),
            PhaseStep::from(PhaseIncrement(x)).get().wrapping_neg(),
            "{x}"
        );
    }
    // `-2^-60` cycles is exactly 16 counts back.
    assert_eq!(
        PhaseStep::from(PhaseIncrement(-(2f64.powi(-60)))).get(),
        0_u64.wrapping_sub(16)
    );
}

/// A phase starts a cycle by default, is ordered by its turns, and holds no negative zero.
#[test]
fn a_phase_defaults_to_the_start_and_is_ordered() {
    assert_eq!(Phase::default(), Phase::START);
    assert!(Phase(0.25) < Phase(0.5));
    assert_eq!(Phase::new(-0.0).unwrap().get().to_bits(), 0.0_f64.to_bits());
    assert_eq!(
        Phase::wrapped(-0.0).unwrap().get().to_bits(),
        0.0_f64.to_bits()
    );
}

/// `wrapped` refuses NaN and the infinities, and `wrapping_add` refuses a sum that is not
/// finite: a NaN increment, and an infinite one.
#[test]
fn wrapped_and_wrapping_add_refuse_what_is_not_finite() {
    for v in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(Phase::wrapped(v), None, "{v}");
        assert_eq!(Radians(v).to_phase(), None, "{v}");
        assert_eq!(Phase(0.5).wrapping_add(PhaseIncrement(v)), None, "{v}");
    }
    // The widest finite increments still land in range.
    for v in [f64::MAX, -f64::MAX] {
        let p = Phase::wrapped(v).unwrap();
        assert!((0.0..1.0).contains(&p.get()));
    }
}

/// `Azimuth::to_radians` and `Elevation::to_radians` are degrees times `pi / 180`, with no wrap:
/// 540 degrees is `3 * pi`, and the elevation poles are `-pi / 2` and `pi / 2`.
#[test]
fn the_angle_units_convert_to_radians_by_name() {
    use core::f64::consts::{FRAC_PI_2, PI};
    assert_eq!(Azimuth::new(540.0).to_radians(), Radians(3.0 * PI));
    assert_eq!(Azimuth::new(-90.0).to_radians(), Radians(-FRAC_PI_2));
    assert_eq!(Elevation::DOWN.to_radians(), Radians(-FRAC_PI_2));
    assert_eq!(Elevation::UP.to_radians(), Radians(FRAC_PI_2));
}

/// Nyquist, half the sample rate, is half a cycle a frame at any rate.
#[test]
fn nyquist_is_half_a_cycle_a_frame() {
    for rate in [
        SampleRate::HZ_44100,
        SampleRate::HZ_48000,
        SampleRate::HZ_96000,
    ] {
        assert_eq!(
            PhaseIncrement::from_frequency(Hz::new(rate.get() / 2.0), rate),
            PhaseIncrement::NYQUIST,
            "{rate:?}"
        );
    }
}

/// The step of an increment of `inc` cycles by integers: the fraction of a cycle past the whole
/// cycles towards zero, in counts of `2^-64` cycle towards zero, modulo a cycle; a NaN or an
/// infinity is 0.
fn step_of(inc: f64) -> u64 {
    let bits = inc.to_bits();
    let exponent = (bits >> 52) as i32 & 0x7ff;
    let mantissa = bits & ((1 << 52) - 1);
    if exponent == 0x7ff {
        return 0;
    }
    // The magnitude is `m * 2^-s`.
    let (m, s) = match exponent {
        0 => (mantissa, 1074),
        _ => (mantissa | 1 << 52, 1075 - exponent),
    };
    let count = match s {
        ..=0 => 0,
        1..=64 => ((u128::from(m) % (1 << s)) << (64 - s)) as u64,
        65..128 => m >> (s - 64),
        _ => 0,
    };
    if inc < 0.0 {
        count.wrapping_neg()
    } else {
        count
    }
}

#[test]
fn a_step_is_the_fraction_of_the_increment_at_every_edge_and_at_random() {
    let check = |x: f64| {
        let got = PhaseStep::from(PhaseIncrement::new(x));
        assert_eq!(got.get(), step_of(x), "{x:e}");
    };
    let mut edges = [0.0, 0.25, 0.5, 1.0, 1.5, 3.0, f64::MIN_POSITIVE, f64::MAX].to_vec();
    edges.extend([f64::INFINITY, f64::NAN]);
    for power in [
        -65, -64, -63, -53, -12, -11, -1, 0, 1, 31, 52, 53, 62, 63, 64,
    ] {
        let at = f64::from_bits(((1023 + power) as u64) << 52);
        edges.extend([at, at + 0.25, at * 1.5]);
    }
    for edge in edges {
        for x in [edge.next_down(), edge, edge.next_up()] {
            check(x);
            check(-x);
        }
    }
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    for _ in 0..200_000 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        // Any float, and one near the cycles an increment is made of.
        check(f64::from_bits(state));
        check((state as i64 >> (state % 50)) as f64 / (1u64 << 40) as f64);
    }
}
