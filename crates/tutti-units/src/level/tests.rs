use super::*;

use crate::Normalized;

const RATE: f64 = 48_000.0;

fn pair(attack: f64, release: f64) -> Ballistics {
    Ballistics::new(Seconds::new(attack), Seconds::new(release)).expect("a valid pair")
}

/// The coefficients are `1 - exp(-1 / (t * rate))`, the one-pole step that closes `1 - 1/e`
/// of the gap in `t` seconds, pinned against the closed form to `1e-15` relative; narrowed
/// once they are the closed form's `f32`.
#[test]
fn coeffs_are_one_minus_exp_of_minus_one_over_time_times_rate() {
    let (attack, release) = pair(0.01, 0.1).to_coefficients(SampleRate::new(RATE).unwrap());
    let closed = |t: f64| 1.0 - (-1.0 / (t * RATE)).exp();
    assert!(((attack - closed(0.01)) / attack).abs() < 1e-15, "{attack}");
    assert!(
        ((release - closed(0.1)) / release).abs() < 1e-15,
        "{release}"
    );
    assert_eq!(attack as f32, closed(0.01) as f32);
    assert_eq!(release as f32, closed(0.1) as f32);
}

/// A step of one sample of audio time is the per-sample coefficient.
#[test]
fn to_coefficient_over_one_sample_is_the_coefficient_at_that_rate() {
    let b = pair(0.01, 0.1);
    let (attack, release) = b.to_coefficients(SampleRate::new(RATE).unwrap());
    let dt = Seconds::new(1.0 / RATE);
    assert!((b.to_coefficient_over(true, dt) - attack).abs() < 1e-9);
    assert!((b.to_coefficient_over(false, dt) - release).abs() < 1e-9);
}

/// Over a step of one time constant a one-pole closes `1 - 1/e` of the gap, the attack's for
/// a rising quantity and the release's for a falling one.
#[test]
fn to_coefficient_over_one_time_constant_closes_one_minus_inverse_e() {
    let b = pair(0.01, 0.1);
    let want = 1.0 - (-1.0f64).exp();
    assert!((b.to_coefficient_over(true, Seconds::new(0.01)) - want).abs() < 1e-6);
    assert!((b.to_coefficient_over(false, Seconds::new(0.1)) - want).abs() < 1e-6);
}

/// The convention: an instant (zero) time is coefficient 1, closing the whole gap, and a
/// positive time over a step that is not above zero holds: 0.
#[test]
fn a_zero_time_is_coefficient_one_and_a_zero_step_holds() {
    let b = pair(0.0, 0.0);
    assert_eq!(
        b.to_coefficients(SampleRate::new(RATE).unwrap()),
        (1.0, 1.0)
    );
    assert_eq!(b.to_coefficient_over(true, Seconds::new(0.001)), 1.0);
    assert_eq!(b.to_coefficient_over(false, Seconds::new(0.001)), 1.0);
    assert_eq!(pair(0.1, 0.1).to_coefficient_over(true, Seconds::ZERO), 0.0);
}

/// A time that is negative, NaN or infinite is refused, in either position.
#[test]
fn a_negative_or_non_finite_time_is_refused() {
    for bad in [-0.001, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            Ballistics::new(Seconds::new(bad), Seconds::new(0.1)),
            None,
            "{bad}"
        );
        assert_eq!(
            Ballistics::new(Seconds::new(0.1), Seconds::new(bad)),
            None,
            "{bad}"
        );
    }
    let b = pair(0.01, 0.1);
    assert_eq!(
        (b.attack(), b.release()),
        (Seconds::new(0.01), Seconds::new(0.1))
    );
}

/// The `TryFrom` of a pair accepts what `new` accepts, and its error names the refused pair in
/// lowercase text and is a `core::error::Error`.
#[test]
fn try_from_a_pair_refuses_what_new_refuses_and_names_it() {
    assert_eq!(Ballistics::try_from((0.01, 0.1)), Ok(pair(0.01, 0.1)));
    let refused = Ballistics::try_from((-1.0, 0.1)).unwrap_err();
    assert_eq!(
        refused,
        TryFromBallisticsError {
            attack: Seconds::new(-1.0),
            release: Seconds::new(0.1),
        }
    );
    assert_eq!(
        refused.to_string(),
        "(-1.0, 0.1) is not an attack and release that are finite and not negative"
    );
    let _: &dyn core::error::Error = &refused;
    assert_eq!(<(f64, f64)>::from(pair(0.01, 0.1)), (0.01, 0.1));
}

/// A document holds only a valid pair: a refused time fails to deserialize.
#[cfg(feature = "serde")]
#[test]
fn serde_round_trips_a_pair_and_refuses_a_negative_time() {
    let b = pair(0.01, 0.1);
    let json = serde_json::to_string(&b).unwrap();
    assert_eq!(serde_json::from_str::<Ballistics>(&json).unwrap(), b);
    assert!(serde_json::from_str::<Ballistics>("[-1.0, 0.1]").is_err());
}

#[test]
fn db_round_trips_through_amplitude() {
    assert_eq!(Db::UNITY.to_amplitude(), Amplitude(1.0));
    // -6 dB is very nearly half amplitude: 10^(-0.3).
    assert!((Db(-6.0).to_amplitude().get() - 0.501_187_233_627_272_3).abs() < 1e-15);
    // +6 dB exceeds 1.0 — amplitude is not a 0..1 quantity.
    assert!(Db(6.0).to_amplitude().get() > 1.99);

    let round = Db::from_amplitude(Db(-12.0).to_amplitude());
    assert!((round.get() - -12.0).abs() < 1e-12);
}

#[test]
fn db_leaves_the_silence_floor_to_its_consumer() {
    // The conversion itself applies no floor.
    assert!(Db::from_amplitude(Amplitude(0.0)).get().is_infinite());

    // -inf is what round-trips exactly: 10^(-inf/20) is 0.0, while
    // 10^(-144/20) is merely very small. A floor applied here would lose
    // that.
    assert_eq!(
        Db::from_amplitude(Amplitude::SILENT).to_amplitude(),
        Amplitude::SILENT
    );
    assert!(Db::FLOOR.to_amplitude().get() > 0.0);

    // `Db::FLOOR` still exists — it is what the consumers pin *to*, and
    // the three that do are the dynamics detectors, `ms_ratio`, and the
    // true-peak reading. It is simply not applied by the conversion.
    assert!(Db::FLOOR.get().is_finite());
}

#[test]
fn amplitude_is_not_a_normalized_scale() {
    // A gain routinely exceeds 1.0 — this is not a normalized `0..1`
    // scale. +6 dB is roughly a doubling.
    assert!(Db(6.0).to_amplitude() > Amplitude::UNITY);
    assert_eq!(Db::UNITY.to_amplitude(), Amplitude::UNITY);
    assert_eq!(Db::from_amplitude(Amplitude::UNITY), Db::UNITY);

    // Trimming a gain is a product with another amplitude.
    assert_eq!(Amplitude(2.0) * Amplitude(0.5), Amplitude::UNITY);
}

#[test]
fn db_adds_because_gain_stages_cascade() {
    // Two -6 dB stages in series is -12 dB. This is why `Db` is additive
    // while `Beat` is not.
    assert_eq!(Db(-6.0) + Db(-6.0), Db(-12.0));
    assert_eq!(-Db(6.0), Db(-6.0));
    assert!(Db(-3.0) > Db(-6.0));
}

/// Silence is `-inf`, as `Db::from_amplitude` says, and the figures are the
/// decibel definition: `20 · log10(2) = 6.0206`.
#[test]
fn db_from_amplitude_leaves_silence_at_minus_infinity() {
    assert_eq!(
        Db::from_amplitude(Amplitude::SILENT).get(),
        f64::NEG_INFINITY
    );
    assert_eq!(Db::from_amplitude(Amplitude::UNITY), Db::UNITY);
    assert!((Db::from_amplitude(Amplitude(2.0)).get() - 6.020_599_913_279_624).abs() < 1e-12);
    assert!((Db::from_amplitude(Amplitude(0.5)).get() + 6.020_599_913_279_624).abs() < 1e-12);
    assert!((Db::from_amplitude(Amplitude(0.1)).get() + 20.0).abs() < 1e-12);
    // The floor is the caller's: it is a different, finite number.
    assert_ne!(Db::from_amplitude(Amplitude::SILENT), Db::FLOOR);
}

/// The metering floor is 144 dB below full scale, about one 24-bit step
/// (`6.02 dB` a bit, 24 bits).
#[test]
fn the_metering_floor_is_144_db_down() {
    assert_eq!(Db::FLOOR.get(), -144.0);
    let amp = Db::FLOOR.to_amplitude().get();
    assert!((amp - 6.309_573_444_801_93e-8).abs() < 1e-22, "{amp:e}");
}

/// Signs multiply and magnitudes multiply: two inversions cancel.
#[test]
fn gains_compose_by_multiplying_their_signs() {
    assert_eq!(Gain(0.5) * Gain(4.0), Gain(2.0));
    assert_eq!(Gain(-0.5) * Gain(4.0), Gain(-2.0));
    assert_eq!(Gain::INVERTING * Gain::INVERTING, Gain::UNITY);
    assert_eq!(Gain(-3.0) * Gain::SILENT, Gain::SILENT);
    assert_eq!(Gain(-3.0) * Gain::UNITY, Gain(-3.0));
    let mut g = Gain(-2.0);
    g *= Gain(-0.25);
    assert_eq!(g, Gain(0.5));
}

/// Parallel paths sum, and a path and its inversion cancel.
#[test]
fn gains_sum_and_negate() {
    assert_eq!(Gain(0.75) + Gain(0.25), Gain::UNITY);
    assert_eq!(Gain::UNITY + Gain::INVERTING, Gain::SILENT);
    assert_eq!(Gain(0.5) - Gain(2.0), Gain(-1.5));
    assert_eq!(-Gain(0.5), Gain(-0.5));
    let mut g = Gain(1.0);
    g += Gain(-3.0);
    g -= Gain(0.5);
    assert_eq!(g, Gain(-2.5));
    assert!(Gain(-2.0) < Gain(-1.0));
    assert_eq!(Gain(-2.0).clamp(Gain(-1.0), Gain(1.0)), Gain(-1.0));
}

#[test]
fn a_gain_applies_to_a_sample_with_its_sign() {
    assert_eq!(Gain(0.5).apply(0.8), 0.4);
    assert_eq!(Gain::INVERTING.apply(0.25), -0.25);
    assert_eq!(Gain::UNITY.apply(0.3), 0.3);
    assert_eq!(Gain(-2.0).apply(0.5), -1.0);
    assert_eq!(Gain::SILENT.apply(0.5), 0.0);
}

#[test]
fn a_gain_converts_to_and_from_an_amplitude() {
    assert_eq!(Gain::from(Amplitude(0.5)), Gain(0.5));
    assert_eq!(Gain::from(Amplitude::UNITY), Gain::UNITY);

    assert_eq!(Gain(2.0).to_amplitude(), Some(Amplitude(2.0)));
    assert_eq!(Gain::SILENT.to_amplitude(), Some(Amplitude::SILENT));
    assert_eq!(Gain(-0.0).to_amplitude(), Some(Amplitude::SILENT));
    assert_eq!(Gain(-2.0).to_amplitude(), None);
    assert_eq!(Gain(f64::NAN).to_amplitude(), None);

    assert_eq!(Gain(0.5).to_amplitude(), Some(Amplitude(0.5)));
    assert_eq!(Gain(-0.5).to_amplitude(), None);
    assert_eq!(
        Gain(1.0).to_amplitude().map(Db::from_amplitude),
        Some(Db::UNITY)
    );
    for a in [0.0_f64, 0.25, 1.0, 8.0] {
        assert_eq!(Gain::from(Amplitude(a)).to_amplitude(), Some(Amplitude(a)));
    }
}

#[test]
fn a_gain_magnitude_drops_the_sign_and_keeps_the_level() {
    assert_eq!(Gain(-0.5).magnitude(), Amplitude(0.5));
    assert_eq!(Gain(0.5).magnitude(), Amplitude(0.5));
    assert_eq!(Gain::INVERTING.magnitude(), Amplitude::UNITY);
    assert_eq!(Gain::SILENT.magnitude(), Amplitude::SILENT);
    assert_eq!(Gain(-0.0).magnitude().get().to_bits(), 0.0f64.to_bits());
    // A NaN gain has no magnitude: it reads as silence, and an infinite one saturates.
    assert_eq!(Gain(f64::NAN).magnitude(), Amplitude::SILENT);
    assert_eq!(Gain(f64::INFINITY).magnitude(), Amplitude::MAX);
    for g in [-4.0, -1.0, -0.25, 0.0, 0.25, 1.0, 4.0] {
        assert_eq!(Gain(g).magnitude(), Gain(-g).magnitude());
        assert_eq!(Gain(g).magnitude().get(), g.abs());
    }
}

#[test]
fn a_gain_reciprocal_undoes_it_and_refuses_zero() {
    assert_eq!(Gain(4.0).recip(), Some(Gain(0.25)));
    assert_eq!(Gain(-0.5).recip(), Some(Gain(-2.0)));
    assert_eq!(Gain::SILENT.recip(), None);
    assert_eq!(Gain(-0.0).recip(), None);
    // 1 / 1e-320 overflows f64, and NaN has no reciprocal.
    assert_eq!(Gain::new(1e-320).recip(), None);
    assert_eq!(Gain(f64::NAN).recip(), None);
    assert_eq!(Gain(-4.0) * Gain(-4.0).recip().unwrap(), Gain::UNITY);
}

#[test]
fn a_gain_has_no_range_so_a_cell_holds_any_float() {
    assert_eq!(<Gain as Unit>::from_raw(-3.0), Gain(-3.0));
    assert!(<Gain as Unit>::from_raw(f64::NAN).get().is_nan());
}

#[test]
fn minus_twenty_db_is_a_tenth_of_the_amplitude() {
    assert!((Db(-20.0).to_amplitude().get() - 0.1).abs() < 1e-16);
    assert_eq!(Db(20.0).to_amplitude(), Amplitude(10.0));
}

#[test]
fn a_tenth_of_the_amplitude_is_minus_twenty_db() {
    assert!((Db::from_amplitude(Amplitude(0.1)).get() + 20.0).abs() < 1e-12);
}

#[test]
fn half_power_is_minus_three_point_zero_one_db() {
    assert!((Db::from_power(0.5).get() + 3.010_299_956_639_812).abs() < 1e-12);
    assert_eq!(Db::from_power(1.0), Db::UNITY);
    assert_eq!(Db::from_power(100.0), Db(20.0));
}

#[test]
fn power_is_the_square_of_amplitude_in_db() {
    let amp = Amplitude(0.25);
    let via_power = Db::from_power(amp.get() * amp.get()).get();
    assert!((via_power - Db::from_amplitude(amp).get()).abs() < 1e-12);
}

#[test]
fn zero_power_is_negative_infinity_not_the_floor() {
    assert_eq!(Db::from_power(0.0).get(), f64::NEG_INFINITY);
}

/// A negative power or amplitude has no logarithm: the conversion is NaN,
/// never a finite figure a caller could mistake for a level.
#[test]
fn a_negative_power_or_amplitude_is_nan() {
    assert!(Db::from_power(-1.0).get().is_nan());
    assert!(Db::from_amplitude(Amplitude(-0.5)).get().is_nan());
}

/// The converters are the amplitude-decibel definition: 20 dB is a ratio of 10, a ratio of 100 is
/// 40 dB, a half is `20 log10 0.5`, silence is `-inf`, a negative ratio is NaN, and the pair
/// round-trips to `1e-12`.
#[test]
fn the_converters_are_the_amplitude_decibel_definition() {
    assert_eq!(Db(20.0).to_amplitude(), Amplitude(10.0));
    assert_eq!(Db(0.0).to_amplitude(), Amplitude::UNITY);
    assert_eq!(Db::from_amplitude(Amplitude(100.0)), Db(40.0));
    assert!((Db::from_amplitude(Amplitude(0.5)).get() + 6.020_599_913_279_624).abs() < 1e-12);
    assert!((Db::from_amplitude(Amplitude(2.0)).get() - 6.020_599_913_279_624).abs() < 1e-12);
    assert_eq!(
        Db::from_amplitude(Amplitude::SILENT).get(),
        f64::NEG_INFINITY
    );
    assert!(Db::from_amplitude(Amplitude(-1.0)).get().is_nan());
    for db in [-120.0, -60.0, -3.0, 0.0, 12.0] {
        let round = Db::from_amplitude(Db(db).to_amplitude()).get();
        assert!((round - db).abs() < 1e-12, "{db}");
    }
}

/// A kernel that runs in `f32` narrows a converter's `f64` once; the narrowed value is the `f32`
/// closed form to two ulps.
#[test]
fn a_decibel_narrows_to_the_f32_closed_form() {
    for db in [-60.0_f32, -6.0, -3.0, 0.0, 6.0, 12.0] {
        let narrowed = Db(f64::from(db)).to_amplitude().get() as f32;
        let closed = 10.0_f32.powf(db / 20.0);
        assert!(
            (narrowed - closed).abs() <= closed * f32::EPSILON * 2.0,
            "{db} dB: {narrowed} against {closed}"
        );
    }
    for amp in [0.001_f32, 0.25, 0.5, 2.0, 10.0] {
        let narrowed = Db::from_amplitude(Amplitude(f64::from(amp))).get() as f32;
        let closed = 20.0 * amp.log10();
        assert!(
            (narrowed - closed).abs() <= closed.abs() * f32::EPSILON * 2.0,
            "{amp}: {narrowed} against {closed}"
        );
    }
    for power in [0.001_f32, 0.5, 2.0, 100.0] {
        let narrowed = Db::from_power(f64::from(power)).get() as f32;
        let closed = 10.0 * power.log10();
        assert!(
            (narrowed - closed).abs() <= closed.abs() * f32::EPSILON * 2.0,
            "{power}: {narrowed} against {closed}"
        );
    }
}

/// +20 dB is exactly a factor of 10 and -6.0206 dB is a half.
#[test]
fn twenty_db_is_ten_and_minus_six_db_is_a_half() {
    assert_eq!(Db(20.0).to_amplitude().get(), 10.0);
    assert!((Db(-6.020_599_913_279_624).to_amplitude().get() - 0.5).abs() < 1e-12);
    assert_eq!(Db(0.0).to_amplitude().get(), 1.0);
}

#[test]
fn an_amplitude_lerp_is_its_ends_at_zero_and_one_and_the_mean_at_a_half() {
    let (a, b) = (Amplitude(0.25), Amplitude(1.75));
    assert_eq!(a.lerp(b, Normalized::new(0.0).unwrap()), a);
    assert_eq!(a.lerp(b, Normalized::new(1.0).unwrap()), b);
    assert_eq!(a.lerp(b, Normalized::new(0.5).unwrap()), Amplitude(1.0));
}
