//! `ParamRange`: exact figures of the linear map, the stepped rounding at halves, the range of one
//! value, and what each constructor refuses.

use core::num::NonZeroU32;

use tutti_param::{OutOfRange, ParamRange, RangeError};
use tutti_units::{Normalized, Pan, Phase, SampleRate};

fn n(x: f64) -> Normalized {
    Normalized::new(x).unwrap()
}

fn steps(count: u32) -> NonZeroU32 {
    NonZeroU32::new(count).unwrap()
}

/// A continuous range is linear: a quarter of the way from -12 to 0 is -9.
#[test]
fn a_continuous_range_maps_linearly_both_ways() {
    let gain = ParamRange::new(-12.0..=0.0).unwrap();
    assert_eq!(gain.unnormalize(n(0.0)), -12.0);
    assert_eq!(gain.unnormalize(n(0.25)), -9.0);
    assert_eq!(gain.unnormalize(n(1.0)), 0.0);
    assert_eq!(gain.normalize(-12.0).unwrap(), n(0.0));
    assert_eq!(gain.normalize(-9.0).unwrap(), n(0.25));
    assert_eq!(gain.normalize(0.0).unwrap(), n(1.0));
    assert_eq!((gain.start(), gain.end(), gain.steps()), (-12.0, 0.0, None));
    assert_eq!(gain.range(), -12.0..=0.0);
}

/// `normalize` refuses NaN and a value past either end, and never clamps.
#[test]
fn normalize_refuses_nan_and_what_is_outside() {
    let r = ParamRange::new(20.0..=20_000.0).unwrap();
    for bad in [
        f64::NAN,
        19.999,
        20_000.001,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ] {
        assert!(!r.contains(bad), "{bad}");
        let err = r.normalize(bad).unwrap_err();
        assert_eq!(err.0.to_bits(), bad.to_bits());
    }
    assert_eq!(r.normalize(5.0), Err(OutOfRange(5.0)));
    assert!(r.contains(20.0) && r.contains(20_000.0));
}

/// A stepped value goes to the nearest step, and a half goes away from zero: the later step.
#[test]
fn a_stepped_range_rounds_to_the_nearest_step_and_halves_go_up() {
    // Four steps over 0..=4: a step is one unit and a half-step is a half unit.
    let r = ParamRange::new(0.0..=4.0)
        .unwrap()
        .with_steps(steps(4))
        .unwrap();
    assert_eq!(r.normalize(1.0).unwrap(), n(0.25));
    assert_eq!(r.normalize(1.49).unwrap(), n(0.25));
    assert_eq!(r.normalize(1.5).unwrap(), n(0.5));
    assert_eq!(r.normalize(2.5).unwrap(), n(0.75));
    assert_eq!(r.normalize(3.5).unwrap(), n(1.0));
    // `n * steps = 1.5` is a half: step 2, plain 2.
    assert_eq!(r.unnormalize(n(0.375)), 2.0);
    assert_eq!(r.unnormalize(n(0.374)), 1.0);
    assert_eq!(r.unnormalize(n(0.125)), 1.0);
    assert_eq!(r.unnormalize(n(0.0)), 0.0);
    assert_eq!(r.unnormalize(n(1.0)), 4.0);
}

/// Each step is the number of a step: it normalizes to `i / steps` and comes back as itself.
#[test]
fn every_step_round_trips() {
    let r = ParamRange::new(-8.0..=8.0)
        .unwrap()
        .with_steps(steps(16))
        .unwrap();
    for i in 0..=16 {
        let plain = -8.0 + f64::from(i);
        let normalized = r.normalize(plain).unwrap();
        assert_eq!(normalized, n(f64::from(i) / 16.0), "step {i}");
        assert_eq!(r.unnormalize(normalized), plain, "step {i}");
    }
}

/// A range of one value gives 0 with no division, and that value for any normalized value.
#[test]
fn a_range_of_one_value_has_normalized_zero() {
    let r = ParamRange::new(5.0..=5.0).unwrap();
    assert_eq!(r.normalize(5.0).unwrap(), n(0.0));
    assert!(r.normalize(5.1).is_err());
    assert_eq!(r.unnormalize(n(0.0)), 5.0);
    assert_eq!(r.unnormalize(n(1.0)), 5.0);
    assert_eq!(r.unnormalize(n(0.5)), 5.0);
}

/// The distance between the ends may overflow `f64` only for a range that is refused; the
/// widest accepted range still maps inside itself.
#[test]
fn the_widest_range_maps_inside_itself() {
    assert!(matches!(
        ParamRange::new(-f64::MAX..=f64::MAX),
        Err(RangeError::NotFinite { .. })
    ));
    let wide = ParamRange::new(-f64::MAX / 2.0..=f64::MAX / 2.0).unwrap();
    assert_eq!(wide.unnormalize(n(0.5)), 0.0);
    assert_eq!(wide.unnormalize(n(1.0)), f64::MAX / 2.0);
}

/// What `new` and `with_steps` refuse, by name.
#[test]
fn the_constructors_refuse_a_bad_range() {
    assert!(matches!(
        ParamRange::new(f64::NAN..=1.0),
        Err(RangeError::NotFinite { .. })
    ));
    assert!(matches!(
        ParamRange::new(0.0..=f64::INFINITY),
        Err(RangeError::NotFinite { .. })
    ));
    assert!(matches!(
        ParamRange::new(1.0..=0.0),
        Err(RangeError::Inverted { start, end }) if (start, end) == (1.0, 0.0)
    ));
    let point = ParamRange::new(2.0..=2.0).unwrap();
    assert_eq!(
        point.with_steps(steps(3)),
        Err(RangeError::NoRoomForSteps { value: 2.0 })
    );
    // A step size that does not multiply back to the distance is refused: (0.1 / 11) * 11 is
    // not 0.1 in binary, while 1.0 over 3 and 0..=10 over 10 are exact.
    let tenth = ParamRange::new(0.0..=0.1).unwrap();
    assert_eq!(
        tenth.with_steps(steps(11)),
        Err(RangeError::InexactSteps {
            span: 0.1,
            steps: steps(11)
        })
    );
    let uneven = ParamRange::new(0.0..=1.0).unwrap();
    assert!(uneven.with_steps(steps(3)).is_ok());
    assert!(uneven.with_steps(steps(4)).is_ok());
    assert!(
        ParamRange::new(0.0..=10.0)
            .unwrap()
            .with_steps(steps(10))
            .is_ok()
    );
    assert!(
        RangeError::Inverted {
            start: 1.0,
            end: 0.0
        }
        .to_string()
        .contains("above")
    );
}

/// A range is built from a unit's ends, and a stepped parameter takes its step count.
#[test]
fn a_range_is_built_from_a_units_ends() {
    let pan = ParamRange::new(Pan::MIN.get()..=Pan::MAX.get()).unwrap();
    assert_eq!(pan, ParamRange::new(-1.0..=1.0).unwrap());
    assert_eq!(pan.normalize(0.0).unwrap(), n(0.5));
    let rate = ParamRange::new(SampleRate::MIN.get()..=SampleRate::MAX.get()).unwrap();
    assert_eq!((rate.start(), rate.end()), (f64::MIN_POSITIVE, f64::MAX));
    // An exclusive end is the largest value below it.
    assert_eq!(Phase::MAX.get(), 1.0_f64.next_down());
    let switch = ParamRange::new(0.0..=1.0)
        .unwrap()
        .with_steps(steps(1))
        .unwrap();
    assert_eq!(switch.steps(), NonZeroU32::new(1));
}

/// The serde form reads back through the checked constructors.
#[cfg(feature = "serde")]
#[test]
fn serde_round_trips_and_refuses_a_bad_range() {
    let r = ParamRange::new(0.0..=8.0)
        .unwrap()
        .with_steps(steps(4))
        .unwrap();
    let json = serde_json::to_string(&r).unwrap();
    assert_eq!(json, r#"{"start":0.0,"end":8.0,"steps":4}"#);
    assert_eq!(serde_json::from_str::<ParamRange>(&json).unwrap(), r);
    for bad in [
        r#"{"start":1.0,"end":0.0,"steps":null}"#,
        r#"{"start":2.0,"end":2.0,"steps":3}"#,
        r#"{"start":0.0,"end":1.0,"steps":0}"#,
    ] {
        assert!(serde_json::from_str::<ParamRange>(bad).is_err(), "{bad}");
    }
}

#[test]
fn normalize_clamped_brings_a_value_to_the_nearer_end_and_nan_to_zero() {
    let range = ParamRange::new(-10.0..=30.0).unwrap();
    for (plain, normalized) in [
        (-10.5, 0.0),
        (f64::NEG_INFINITY, 0.0),
        (-10.0, 0.0),
        (0.0, 0.25),
        (30.0, 1.0),
        (31.0, 1.0),
        (f64::INFINITY, 1.0),
        (f64::NAN, 0.0),
    ] {
        assert_eq!(range.normalize_clamped(plain).get(), normalized, "{plain}");
    }
    let stepped = range.with_steps(NonZeroU32::new(4).unwrap()).unwrap();
    assert_eq!(stepped.normalize_clamped(1.0).get(), 0.25);
    let one = ParamRange::new(2.0..=2.0).unwrap();
    assert_eq!(one.normalize_clamped(5.0).get(), 0.0);
}
