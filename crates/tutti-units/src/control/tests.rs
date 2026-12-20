use super::*;
use crate::Quantity;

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
