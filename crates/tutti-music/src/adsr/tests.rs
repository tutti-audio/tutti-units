use super::*;

/// Equality is bitwise: `-0.0` differs from `0.0`, and a NaN stage equals
/// itself.
#[test]
fn equality_is_bitwise() {
    let a = Adsr::new(
        Seconds::new(0.0),
        Seconds::new(0.1),
        Amplitude::new(0.5),
        Seconds::new(0.2),
    );
    let neg = Adsr::new(
        Seconds::new(-0.0),
        Seconds::new(0.1),
        Amplitude::new(0.5),
        Seconds::new(0.2),
    );
    assert_ne!(a, neg);
    let nan = Adsr::new(
        Seconds::new(f64::NAN),
        Seconds::new(0.1),
        Amplitude::new(0.5),
        Seconds::new(0.2),
    );
    assert_eq!(nan, nan);
}

/// Equal envelopes hash equal, and one differing by a bit does not collide
/// with it in a set.
#[test]
fn equal_envelopes_hash_equal() {
    use core::hash::{Hash, Hasher};
    fn hash(a: &Adsr) -> u64 {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        a.hash(&mut h);
        h.finish()
    }
    let a = Adsr::default();
    assert_eq!(hash(&a), hash(&Adsr::default()));
    let b = Adsr {
        release: Seconds::new(0.2000001),
        ..a
    };
    assert_ne!(a, b);
    assert_ne!(hash(&a), hash(&b));
}

/// An envelope crosses as its four stages by name and reads back equal.
#[cfg(feature = "serde")]
#[test]
fn an_envelope_round_trips_serde() {
    let a = Adsr::default();
    let json = serde_json::to_string(&a).unwrap();
    assert_eq!(
        json,
        r#"{"attack":0.01,"decay":0.1,"sustain":0.7,"release":0.2}"#
    );
    assert_eq!(serde_json::from_str::<Adsr>(&json).unwrap(), a);
}

/// The default is 10 ms attack, 100 ms decay, 0.7 sustain, 200 ms release.
#[test]
fn the_default_holds_its_stages() {
    let d = Adsr::default();
    assert_eq!(d.attack, Seconds::new(0.01));
    assert_eq!(d.decay, Seconds::new(0.1));
    assert_eq!(d.sustain, Amplitude::new(0.7));
    assert_eq!(d.release, Seconds::new(0.2));
}
