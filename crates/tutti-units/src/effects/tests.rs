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
fn cross_coupled_feedback_is_bounded_as_a_pair() {
    // The bug a per-value range cannot catch: two coefficients that feed
    // the SAME recirculation, each individually legal, summing to 1.98.
    let (d, c) = Feedback::stable_pair(Feedback::MAX_STABLE, Feedback::MAX_STABLE);
    assert!(
        d.get() + c.get() <= Feedback::MAX_STABLE.get() * (1.0 + 4.0 * f64::EPSILON),
        "combined feedback {} still runs away",
        d.get() + c.get()
    );
    // Scaled together, so the balance between them survives.
    assert!((d.get() - c.get()).abs() < 1e-15);

    // A pair that is already stable passes through untouched.
    let (d, c) = Feedback::stable_pair(Feedback::new(0.5).unwrap(), Feedback::new(0.2).unwrap());
    assert_eq!(
        (d, c),
        (Feedback::new(0.5).unwrap(), Feedback::new(0.2).unwrap())
    );

    // Ratio preserved when scaling is needed.
    let (d, c) = Feedback::stable_pair(Feedback::new(0.8).unwrap(), Feedback::new(0.4).unwrap());
    assert!((d.get() / c.get() - 2.0).abs() < 1e-15);
}

#[test]
fn drive_is_not_a_gain() {
    // Shares `Amplitude`'s range but not its meaning: `Drive` is never
    // multiplied onto a sample, so it is deliberately not scalable.
    assert_eq!(Drive::UNITY, Drive(1.0));
    assert!(Drive(10.0) > Drive::UNITY);
}

/// `stable_pair` scales a too-large pair down together, keeping its ratio:
/// `0.99 · x / (d + c)` per coefficient, so the sum is the bound.
#[test]
fn stable_pair_keeps_the_ratio() {
    // 1e-15 absolute: a few f64 ulps at these magnitudes.
    let near = |got: (Feedback, Feedback), want: (f64, f64)| {
        assert!(
            (got.0.get() - want.0).abs() < 1e-15 && (got.1.get() - want.1).abs() < 1e-15,
            "got {got:?}, want {want:?}"
        );
    };
    let pair = |d, c| Feedback::stable_pair(Feedback::new(d).unwrap(), Feedback::new(c).unwrap());
    // Under the bound: untouched, and exactly so.
    assert_eq!(
        pair(0.5, 0.25),
        (Feedback::new(0.5).unwrap(), Feedback::new(0.25).unwrap())
    );
    // The ratio is kept: 0.99 · 0.9 / 1.8 each.
    near(pair(0.9, 0.9), (0.495, 0.495));
    // 0.99 · 0.9 / 1.35 and 0.99 · 0.45 / 1.35.
    near(pair(0.9, 0.45), (0.66, 0.33));
    // One coefficient at the bound and the other none: nothing to scale.
    assert_eq!(pair(0.99, 0.0), (Feedback::MAX_STABLE, Feedback::NEUTRAL));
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
