use super::*;

#[cfg(feature = "serde")]
use crate::Seconds;
use crate::{
    Amplitude, Azimuth, Beat, BeatDuration, Cents, CompressionRatio, Db, Hz, Mix, Phase, Q,
    Radians, SamplePosition, Samples, Semitones, Velocity,
};

// Each domain's omitted operators are `compile_fail` examples beside the domain's
// types (an `Omitted...` item in its file), so adding an omitted operator fails a test.
//
// Every unit also lacks `From<raw>` and `From<Unit> for raw`; each domain lists that
// omission, and `new_and_get_are_the_one_way_between_a_unit_and_its_raw` below pins the
// replacement.

/// The replacement for the omitted `From<raw>` / `From<Unit> for raw`: `new`
/// and `get` agree with the `Unit` trait's `from_raw` and `Quantity::get`, one of each
/// per representation (float, and an integer count).
#[test]
fn new_and_get_are_the_one_way_between_a_unit_and_its_raw() {
    assert_eq!(Hz::new(440.0), Hz::from_raw(440.0));
    assert_eq!(Hz::new(440.0).get(), Quantity::get(Hz::new(440.0)));
    assert_eq!(Hz::new(440.0).get(), 440.0);
    assert_eq!(Db::new(-6.0).get(), -6.0);
    assert_eq!(Samples::new(512).get(), 512);
}

/// A conversion between two units is one named method, never a `From` beside it: 150 cents
/// are 1.5 semitones, a quarter cycle is a quarter turn of `TAU`, and the round trip is exact
/// at a whole octave.
#[test]
fn a_conversion_between_units_is_a_named_method() {
    assert_eq!(Cents::new(150.0).to_semitones(), Semitones::new(1.5));
    assert_eq!(Semitones::new(1.5).to_cents(), Cents::new(150.0));
    assert_eq!(
        Phase::new(0.25).unwrap().to_radians().get(),
        core::f64::consts::FRAC_PI_2
    );
    assert_eq!(Db::from_amplitude(Amplitude::new(0.1)).get().round(), -20.0);
    assert_eq!(Db::new(20.0).to_amplitude(), Amplitude::new(10.0));
    assert_eq!(
        Cents::new(1200.0).to_semitones().to_cents(),
        Cents::new(1200.0)
    );
}

#[test]
fn clamp_stays_in_the_unit_type() {
    assert_eq!(
        Hz::new(20_000.0).clamp(Hz::new(20.0), Hz::new(18_000.0)),
        Hz::new(18_000.0)
    );
    assert_eq!(Mix::DRY.clamp(Mix::DRY, Mix::WET), Mix::DRY);
}

/// The module's one non-finite rule, for every `clamped` (the checked units saturate
/// through `Unit::from_raw` instead, in their own range tests): NaN stays NaN, an infinity
/// lands on the bound on its side, and an unbounded side stays infinite.
#[test]
fn every_clamped_passes_nan_and_saturates_infinity() {
    fn check<U: Quantity>(name: &str, clamped: fn(f64) -> U, lo: f64, hi: f64) {
        assert!(clamped(f64::NAN).get().is_nan(), "{name}");
        assert_eq!(clamped(f64::INFINITY).get(), hi, "{name}");
        assert_eq!(clamped(f64::NEG_INFINITY).get(), lo, "{name}");
    }
    check("Velocity", Velocity::clamped, 0.0, 1.0);
    // The unbounded side stays infinite.
    check(
        "CompressionRatio",
        CompressionRatio::clamped,
        1.0,
        f64::INFINITY,
    );
    check("Q", Q::clamped, f64::MIN_POSITIVE, f64::INFINITY);
    // In-range values pass untouched.
    assert_eq!(CompressionRatio::clamped(4.0), CompressionRatio::new(4.0));
    assert_eq!(Q::clamped(0.7), Q::new(0.7));
}

/// Tiny negatives are within rounding of a whole cycle below zero, and the
/// documented half-open range holds for them.
#[test]
fn the_wraps_hold_their_half_open_range_at_the_seam() {
    let below_one = 1.0_f64.next_down();
    for v in [
        -1e-20_f64,
        -1e-300,
        -f64::MIN_POSITIVE,
        -2.7e-17,
        -5.5e-17,
        -1.1e-16,
    ] {
        let p = Phase::wrapped(v).unwrap();
        assert!((0.0..1.0).contains(&p.get()), "wrapped({v:e}) = {p}");
        assert_eq!(Some(p), Phase::new(below_one), "{v:e}");
    }
    // Ordinary inputs keep their exact figures.
    assert_eq!(Phase::wrapped(-0.25), Phase::new(0.75));
    assert_eq!(Phase::wrapped(0.0), Some(Phase::START));
    assert_eq!(Phase::wrapped(1.0), Some(Phase::START));
    assert_eq!(Phase::wrapped(2.0), Some(Phase::START));
    assert_eq!(Phase::wrapped(-1.0), Some(Phase::START));
    // NaN and the infinities are refused.
    for v in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(Phase::wrapped(v), None);
    }

    let top = 360.0_f64.next_down() - 180.0;
    for v in [
        (-180.0_f64).next_down(),
        -180.000_000_000_000_06,
        -180.000_000_000_000_1,
    ] {
        let a = Azimuth::new(v).wrap().get();
        assert!((-180.0..180.0).contains(&a), "{v} wrapped to {a}");
    }
    assert_eq!(
        Azimuth::new((-180.0_f64).next_down()).wrap(),
        Azimuth::new(top)
    );
    assert_eq!(Azimuth::new(190.0).wrap(), Azimuth::new(-170.0));
    assert_eq!(Azimuth::new(-190.0).wrap(), Azimuth::new(170.0));
    assert_eq!(Azimuth::new(180.0).wrap(), Azimuth::new(-180.0));
    assert_eq!(Azimuth::new(-180.0).wrap(), Azimuth::new(-180.0));
    assert!(Azimuth::new(f64::NAN).wrap().get().is_nan());
    assert!(Azimuth::new(f64::INFINITY).wrap().get().is_nan());

    assert!(Radians::new(f64::NAN).wrapped_signed().get().is_nan());
    assert!(Radians::new(f64::INFINITY).wrapped_signed().get().is_nan());

    let below_one = 1.0_f64.next_down();
    assert_eq!(Beat::new(-1e-20).fract(), BeatDuration::new(below_one));
    assert_eq!(SamplePosition::new(-1e-20).fract(), below_one);
    assert_eq!(Beat::new(2.25).fract(), BeatDuration::new(0.25));
    assert_eq!(Beat::new(-0.75).fract(), BeatDuration::new(0.25));
    assert_eq!(Beat::new(3.0).fract(), BeatDuration::ZERO);
    assert!(Beat::new(f64::NAN).fract().get().is_nan());
    assert!(Beat::new(f64::INFINITY).fract().get().is_nan());

    let four = BeatDuration::new(4.0);
    assert_eq!(
        BeatDuration::new(-1e-20).rem_euclid(four),
        BeatDuration::new(4.0_f64.next_down())
    );
    assert_eq!(
        BeatDuration::new(-1.0).rem_euclid(four),
        BeatDuration::new(3.0)
    );
    assert_eq!(
        BeatDuration::new(9.0).rem_euclid(four),
        BeatDuration::new(1.0)
    );
    assert_eq!(
        BeatDuration::new(-1e-20).rem_euclid(BeatDuration::new(-4.0)),
        BeatDuration::new(4.0_f64.next_down())
    );
    assert!(
        BeatDuration::new(1.0)
            .rem_euclid(BeatDuration::ZERO)
            .get()
            .is_nan()
    );
}

/// **A float unit serializes and deserializes refusing NaN, keeping an infinity and a finite raw
/// exactly.**
/// Read through serde's own `f64` deserializer, which carries every IEEE value (JSON
/// carries no NaN).
#[cfg(feature = "serde")]
#[test]
fn a_float_unit_serializes_and_deserializes_refusing_nan_and_keeping_an_infinity() {
    use serde::Deserialize;
    use serde::de::IntoDeserializer;
    use serde::de::value::{Error, F64Deserializer};
    let read = |raw: f64| Db::deserialize::<F64Deserializer<Error>>(raw.into_deserializer());
    assert!(read(f64::NAN).is_err());
    assert!(serde_json::to_string(&Db::new(f64::NAN)).is_err());
    assert_eq!(read(f64::NEG_INFINITY).unwrap().get(), f64::NEG_INFINITY);
    assert_eq!(read(-6.0).unwrap(), Db::new(-6.0));
    assert_eq!(
        serde_json::from_str::<Seconds>(&serde_json::to_string(&Seconds::new(1.5)).unwrap())
            .unwrap(),
        Seconds::new(1.5)
    );
}
