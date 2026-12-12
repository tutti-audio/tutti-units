use super::*;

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

fn balance_at(b: f64) -> (f64, f64) {
    let (l, r) = Balance::from_raw(b).gains();
    (l.get(), r.get())
}

#[test]
fn balance_attenuates_the_far_side_linearly_and_keeps_centre_at_unity() {
    assert_eq!(balance_at(-1.0), (1.0, 0.0));
    assert_eq!(balance_at(-0.5), (1.0, 0.5));
    assert_eq!(balance_at(0.0), (1.0, 1.0));
    assert_eq!(balance_at(0.25), (0.75, 1.0));
    assert_eq!(balance_at(0.5), (0.5, 1.0));
    assert_eq!(balance_at(1.0), (0.0, 1.0));
    assert_eq!(
        Balance::NEUTRAL.gains(),
        (Amplitude::UNITY, Amplitude::UNITY)
    );
}

#[test]
fn balance_outside_its_range_holds_the_end_and_nan_reads_centre() {
    assert_eq!(balance_at(3.0), (0.0, 1.0));
    assert_eq!(balance_at(-3.0), (1.0, 0.0));
    assert_eq!(balance_at(f64::INFINITY), (0.0, 1.0));
    assert_eq!(balance_at(f64::NAN), (1.0, 1.0));
}

#[test]
fn balance_never_boosts_and_the_far_side_falls_monotonically() {
    for i in 0..=40 {
        let b = -1.0 + f64::from(i) * 0.05;
        let (l, r) = balance_at(b);
        assert!(
            (0.0..=1.0).contains(&l) && (0.0..=1.0).contains(&r),
            "{b}: ({l}, {r})"
        );
        assert!(l == 1.0 || r == 1.0, "{b}: the near side is unity");
    }
    for i in 1..=20 {
        let b = f64::from(i) * 0.05;
        assert!(
            balance_at(b).0 < balance_at(b - 0.05).0,
            "left falls as b rises past centre"
        );
        assert!(
            balance_at(-b).1 < balance_at(-b + 0.05).1,
            "right falls as b falls past centre"
        );
    }
}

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
