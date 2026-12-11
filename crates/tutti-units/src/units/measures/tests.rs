use super::*;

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
    assert_eq!(Velocity::new_clamped(1.7), Velocity::MAX);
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
