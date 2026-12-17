use super::*;

// What is deliberately *absent* is as load-bearing as what is present.
// These must not compile; the ledger is here so a future contributor does
// not "helpfully" add them.
//
// - `ModulationIndex - ModulationIndex` — the difference can be negative.
// - `ModulationIndex + ModulationIndex` — not yet used;
//   `ModulationIndex::new(a.get() + b.get())`.
// - `ModulationIndex * f64`, `/ f64` — `ModulationIndex::scaled` is the replacement.
// - `ModulationIndex::from(f64)` — `new` is the checked constructor; `from_raw` is
//   `clamped`.
// - `ModulationIndex - ModulationIndex` — the difference can be negative.
// - `ModulationIndex + ModulationIndex` — not yet used;
//   `ModulationIndex::new(a.get() + b.get())`.
// - `ModulationIndex * f64`, `/ f64` — `ModulationIndex::scaled` is the replacement.
// - `ModulationIndex::from(f64)` — `new` is the checked constructor; `from_raw` is
//   `clamped`.

#[test]
fn drive_is_not_a_gain() {
    // Shares `Amplitude`'s range but not its meaning: `Drive` is never
    // multiplied onto a sample, so it is deliberately not scalable.
    assert_eq!(Drive::UNITY, Drive(1.0));
    assert!(Drive(10.0) > Drive::UNITY);
}

/// **`scaled` refuses what `new` refuses**: a negative or NaN factor and an overflow.
#[test]
fn scaled_refuses_a_product_that_is_not_an_index() {
    assert_eq!(
        ModulationIndex::new(2.0).unwrap().scaled(1.5),
        Some(ModulationIndex::new(3.0).unwrap())
    );
    assert_eq!(
        ModulationIndex::new(2.0).unwrap().scaled(0.0),
        Some(ModulationIndex::NEUTRAL)
    );
    assert_eq!(ModulationIndex::new(2.0).unwrap().scaled(-1.0), None);
    assert_eq!(ModulationIndex::new(2.0).unwrap().scaled(f64::NAN), None);
    assert_eq!(ModulationIndex::new(f64::MAX).unwrap().scaled(2.0), None);
}

/// **`to_radians` keeps the value**: an index of `beta` is `beta` radians of peak deviation.
#[test]
fn to_radians_keeps_the_value() {
    assert_eq!(
        ModulationIndex::new(2.5).unwrap().to_radians(),
        Radians::new(2.5)
    );
    assert_eq!(ModulationIndex::NEUTRAL.to_radians(), Radians::ZERO);
}

/// The four ratios store `f64`: a figure past `f32` resolution survives construction, clamping
/// and `get`, and `Q::BUTTERWORTH` is the `f64` figure `1/sqrt(2)`.
#[test]
fn the_ratios_hold_full_f64_figures() {
    let fine = 1.0 + f64::EPSILON;
    assert_eq!(CompressionRatio::clamped(fine).get(), fine);
    assert_eq!(HoldFactor::new(fine).map(HoldFactor::get), Some(fine));
    assert_eq!(Q::clamped(fine).get(), fine);
    assert_eq!(Q::BUTTERWORTH.get(), core::f64::consts::FRAC_1_SQRT_2);
}

#[test]
fn the_three_ratios_have_disjoint_ranges() {
    // Which is why one `Ratio` could not serve all three: a legal value of
    // one is an illegal value of another.
    assert_eq!(CompressionRatio::clamped(0.5), CompressionRatio::UNITY);
    assert_eq!(CompressionRatio::clamped(4.0), CompressionRatio(4.0));

    // `Q` only has to stay above zero — it divides into the damping term.
    assert!(Q::clamped(0.0).get() > 0.0);
    assert!(Q::clamped(-5.0).get() > 0.0);
    assert_eq!(Q::clamped(10.0), Q(10.0));
    assert_eq!(Q::new(10.0), Some(Q(10.0)));
    assert_eq!(Q::new(0.0), None);

    // The sharp case: 1.0 means "mild bell" as a Q and "self-oscillating"
    // as a ladder resonance. Same number, different instrument.
    assert!(Q(1.0) > Q::BUTTERWORTH);
    assert_eq!(Resonance::new(1.0).unwrap(), Resonance::SELF_OSCILLATION);
}
