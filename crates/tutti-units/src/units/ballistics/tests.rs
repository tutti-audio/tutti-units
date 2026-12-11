use super::*;

fn pair(attack: f64, release: f64) -> Ballistics {
    Ballistics::new(Seconds::new(attack), Seconds::new(release)).expect("a valid pair")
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

/// A document holds only a valid pair: a refused time fails to deserialize.
#[cfg(feature = "serde")]
#[test]
fn serde_round_trips_a_pair_and_refuses_a_negative_time() {
    let b = pair(0.01, 0.1);
    let json = serde_json::to_string(&b).unwrap();
    assert_eq!(serde_json::from_str::<Ballistics>(&json).unwrap(), b);
    assert!(serde_json::from_str::<Ballistics>("[-1.0, 0.1]").is_err());
}
