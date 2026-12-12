//! A crate that names `Serde` gets the impls whether or not it has a `serde` feature: the derive
//! writes no `cfg` of its own, and this crate has no such feature.

use tutti_units::Unit;

/// A float quantity that names `Serde`.
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[unit(Serde)]
struct Tone(f64);

/// A range-checked type that names `Serde`.
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[unit(range(error = TiltOutOfRange, min = -1.0, max = 1.0, neutral = 0.0), Serde)]
struct Tilt(f64);

/// Two attributes merge: `Serde` in the second is the same as in the first.
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[unit(Ordered)]
#[unit(Serde)]
struct Merged(f64);

#[test]
fn serde_is_written_without_a_serde_feature() {
    assert_eq!(serde_json::to_string(&Tone::new(1.5)).unwrap(), "1.5");
    assert_eq!(serde_json::from_str::<Tone>("2.5").unwrap(), Tone::new(2.5));
    assert!(serde_json::to_string(&Tone::new(f64::NAN)).is_err());
    assert_eq!(
        serde_json::from_str::<Tilt>("0.5").unwrap(),
        Tilt::new(0.5).unwrap()
    );
    assert!(serde_json::from_str::<Tilt>("1.5").is_err());
}

#[test]
fn several_attributes_merge() {
    assert_eq!(serde_json::to_string(&Merged::new(0.25)).unwrap(), "0.25");
    assert!(Merged::new(1.0) < Merged::new(2.0));
}
