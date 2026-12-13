use super::*;

/// Without serde the same refusals hold through `new` and `TryFrom`.
#[test]
fn bipolar_refuses_what_is_outside_minus_one_to_one() {
    for bad in [-1.001, 1.001, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(Bipolar::new(bad), None, "{bad}");
        assert!(Bipolar::try_from(bad).is_err(), "{bad}");
        assert!(
            std::panic::catch_unwind(|| Bipolar::new(bad).unwrap()).is_err(),
            "{bad}"
        );
    }
    for ok in [-1.0, -0.0, 0.0, 0.5, 1.0] {
        assert_eq!(Bipolar::new(ok).map(Bipolar::get), Some(ok));
        assert_eq!(f64::from(Bipolar::try_from(ok).unwrap()), ok);
    }
}

/// The ends order and negate into each other; only `clamped` (and a cell's
/// `Unit::from_raw`) saturates, and NaN is the middle.
#[test]
fn bipolar_orders_negates_and_saturates_only_by_name() {
    assert!(Bipolar::MIN < Bipolar::NEUTRAL && Bipolar::NEUTRAL < Bipolar::MAX);
    assert_eq!(-Bipolar::MAX, Bipolar::MIN);
    assert_eq!(
        Bipolar::new(0.25).unwrap().min(Bipolar::new(-0.5).unwrap()),
        Bipolar::new(-0.5).unwrap()
    );
    assert_eq!(
        Bipolar::new(0.25).unwrap().max(Bipolar::new(-0.5).unwrap()),
        Bipolar::new(0.25).unwrap()
    );
    assert_eq!(
        Bipolar::new(0.75)
            .unwrap()
            .clamp(Bipolar::new(-0.5).unwrap(), Bipolar::new(0.5).unwrap()),
        Bipolar::new(0.5).unwrap()
    );
    assert_eq!(Bipolar::clamped(-2.0), Bipolar::MIN);
    assert_eq!(Bipolar::clamped(2.0), Bipolar::MAX);
    assert_eq!(Bipolar::clamped(f64::NAN), Bipolar::NEUTRAL);
    assert_eq!(Bipolar::clamped(f64::INFINITY), Bipolar::MAX);
    assert_eq!(Bipolar::clamped(f64::NEG_INFINITY), Bipolar::MIN);
    assert_eq!(<Bipolar as Unit>::from_raw(9.0), Bipolar::MAX);
    assert_eq!(<Bipolar as Unit>::from_raw(-0.5).get(), -0.5);
    assert_eq!(<Bipolar as Quantity>::get(Bipolar::new(0.5).unwrap()), 0.5);
}

/// Velocity scales by a *named* method, and the scale clamps.
///
/// `scaled` exists because a "soften the take" edit is real, and without a
/// replacement for the omitted `Mul<f64>` every call site would escape to
/// `Velocity(v.get() * 0.8)` — which does not clamp, and which is how a
/// velocity leaves `0..1` and reaches the 16-bit widening out of range.
#[test]
fn velocity_scales_by_name_and_stays_in_range() {
    assert_eq!(Velocity(0.8).scaled(0.5), Velocity(0.4));
    assert_eq!(Velocity(0.8).scaled(4.0), Velocity::MAX);
    assert_eq!(Velocity(0.8).scaled(-1.0), Velocity::SILENT);
    assert_eq!(Velocity::clamped(1.7), Velocity::MAX);
    // A NaN product (`0 * inf`) is the softest velocity, not a NaN velocity.
    assert_eq!(Velocity(0.0).scaled(f64::INFINITY), Velocity::SILENT);
    assert_eq!(Velocity(0.8).scaled(f64::NAN), Velocity::SILENT);
    assert_eq!(Velocity(0.8).scaled(f64::INFINITY), Velocity::MAX);
}

/// The MIDI 2.0 center code is mezzo-forte, not "half as loud".
///
/// Pinned because `CENTER` looks like an arbitrary 0.5 until you know it is
/// the value `0x8000` widens from — the one point the spec's Min-Center-Max
/// scaler is required to preserve exactly.
#[test]
fn the_center_velocity_is_the_midi_center_code() {
    assert_eq!(Velocity::CENTER, Velocity(0.5));
    assert!(Velocity::SILENT < Velocity::CENTER);
    assert!(Velocity::CENTER < Velocity::MAX);
}

/// FNV-1a 32 of the published test vectors, before the fold.
fn fnv1a32(name: &str) -> u32 {
    name.bytes().fold(0x811c_9dc5_u32, |hash, byte| {
        (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193)
    })
}

/// The reference FNV-1a vectors (Landon Curt Noll's test suite) pin the hash `ParamId::from_name`
/// folds.
#[test]
fn param_id_of_folds_the_published_fnv1a_vectors() {
    for (name, hash) in [
        ("", 0x811c_9dc5_u32),
        ("a", 0xe40c_292c),
        ("foo", 0xa9f3_7ed7),
        ("foobar", 0xbf9c_f968),
    ] {
        assert_eq!(fnv1a32(name), hash, "{name:?}");
        let folded = (hash >> 24) ^ (hash & 0x00ff_ffff);
        assert_eq!(ParamId::from_name(name).get(), folded << 8, "{name:?}");
    }
}

/// The fold leaves 24 bits in the high bits and lane 0 below them, and every byte matters.
#[test]
fn param_id_of_leaves_lane_zero_and_depends_on_every_byte() {
    for name in ["", "a", "cutoff", "résonance", "gain"] {
        assert_eq!(ParamId::from_name(name).get() & 0xff, 0, "{name:?}");
    }
    assert_ne!(ParamId::from_name("cutoff"), ParamId::from_name("cutof"));
    assert_ne!(ParamId::from_name("ab"), ParamId::from_name("ba"));
}

/// `at` replaces the low 8 bits and keeps the hash, on any lane, from any lane.
#[test]
fn param_id_at_sets_only_the_lane() {
    let base = ParamId::from_name("gains");
    for lane in [0_u8, 1, 30, 254, 255] {
        let id = base.at(lane);
        assert_eq!(id.get() & 0xff, u32::from(lane));
        assert_eq!(id.get() >> 8, base.get() >> 8);
        assert_eq!(id.at(0), base);
        assert_eq!(id.at(9).get() & 0xff, 9);
    }
    // A format's id has lanes too: `at` is bit surgery, not a check on provenance.
    assert_eq!(ParamId::new(0x1234_5678).at(0x9a).get(), 0x1234_569a);
}

/// A pair collides exactly when its 24-bit hashes are equal, whatever the lanes.
#[test]
fn param_id_collides_compares_the_hash_not_the_lane() {
    let (a, b) = (ParamId::from_name("cutoff"), ParamId::from_name("gain"));
    assert!(!a.collides(b) && !b.collides(a));
    assert!(a.collides(a) && a.collides(a.at(200)) && a.at(1).collides(a.at(2)));
    // Two ids built from numbers: only the low byte differs.
    assert!(ParamId::new(0x00ab_cd01).collides(ParamId::new(0x00ab_cdff)));
    assert!(!ParamId::new(0x00ab_cd01).collides(ParamId::new(0x00ab_ce01)));
}

/// The folded hash is const-evaluable, so a declaration can assert on it.
#[test]
fn param_id_is_const_evaluable() {
    const A: ParamId = ParamId::from_name("a");
    const LANE: ParamId = A.at(5);
    const _: () = assert!(!A.collides(ParamId::from_name("b")));
    assert_eq!(LANE.get(), 0x0c29_c805);
}
