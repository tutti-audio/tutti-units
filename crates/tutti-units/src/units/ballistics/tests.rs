use super::*;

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
    assert_eq!(
        pair(0.1, 0.1).to_coefficient_over(true, Seconds::new(0.0)),
        0.0
    );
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
    assert_eq!(refused, TryFromBallisticsError((-1.0, 0.1)));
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
