use super::*;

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
