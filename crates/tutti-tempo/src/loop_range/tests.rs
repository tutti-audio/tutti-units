use super::*;

/// A region crosses serde as its `(start, end)` pair and comes back equal.
#[cfg(feature = "serde")]
#[test]
fn a_loop_range_round_trips_serde_as_its_pair() {
    let range = LoopRange::new(Beat::new(2.0), Beat::new(6.5)).expect("a loop");
    let json = serde_json::to_string(&range).unwrap();
    assert_eq!(json, "[2.0,6.5]");
    assert_eq!(serde_json::from_str::<LoopRange>(&json).unwrap(), range);
}

/// A pair that is not a region is refused on the wire: reversed, empty, a
/// NaN bound (as `null`), and a pair of the wrong length.
#[cfg(feature = "serde")]
#[test]
fn a_pair_that_is_not_a_region_is_refused_on_the_wire() {
    for refused in [
        "[6.0,2.0]",
        "[3.0,3.0]",
        "[null,3.0]",
        "[1.0]",
        "[1.0,2.0,3.0]",
    ] {
        assert!(
            serde_json::from_str::<LoopRange>(refused).is_err(),
            "{refused} must not deserialize"
        );
    }
    let reversed = serde_json::from_str::<LoopRange>("[6.0,2.0]").unwrap_err();
    assert!(
        reversed.to_string().contains("after its start"),
        "{reversed}"
    );
}

/// A region is refused with the reason it is wrong: an end before the
/// start is `Reversed`, equal bounds `Empty`, a NaN or infinite bound
/// `NotFinite`; an ordered finite pair is the region, and `new` agrees with
/// `try_from` on every case.
#[test]
fn loop_range_try_from_names_the_reason() {
    let (a, b) = (Beat::new(2.0), Beat::new(6.0));
    assert_eq!(
        LoopRange::try_from(b..a),
        Err(TryFromLoopRangeError::Reversed { start: b, end: a })
    );
    assert_eq!(
        LoopRange::try_from(a..a),
        Err(TryFromLoopRangeError::Empty { at: a })
    );
    for (start, end) in [
        (Beat::new(f64::NAN), b),
        (a, Beat::new(f64::NAN)),
        (a, Beat::new(f64::INFINITY)),
        (Beat::new(f64::NEG_INFINITY), b),
    ] {
        assert!(
            matches!(
                LoopRange::try_from(start..end),
                Err(TryFromLoopRangeError::NotFinite { .. })
            ),
            "{start:?}..{end:?}"
        );
    }
    let ok = LoopRange::try_from(a..b).unwrap();
    assert_eq!((ok.start(), ok.end()), (a, b));
    for (start, end) in [(b, a), (a, a), (a, Beat::new(f64::NAN)), (a, b)] {
        assert_eq!(
            LoopRange::new(start, end),
            LoopRange::try_from(start..end).ok()
        );
    }
    assert!(
        TryFromLoopRangeError::Reversed { start: b, end: a }
            .to_string()
            .contains("after its start")
    );
}

/// Only a move that crosses the end wraps; a playhead already at or past
/// the end runs on, and one from before the start wraps at the end.
#[test]
fn loop_range_advance_wraps_only_a_crossing() {
    let r = LoopRange::new(Beat::new(4.0), Beat::new(8.0)).unwrap();
    assert_eq!(
        r.advance(Beat::new(7.5), Beat::new(8.5)),
        Beat::new(4.5),
        "crossed"
    );
    assert_eq!(
        r.advance(Beat::new(9.0), Beat::new(9.5)),
        Beat::new(9.5),
        "armed behind"
    );
    assert_eq!(
        r.advance(Beat::new(8.0), Beat::new(8.5)),
        Beat::new(8.5),
        "from the end"
    );
    assert_eq!(
        r.advance(Beat::new(2.0), Beat::new(8.25)),
        Beat::new(4.25),
        "from before"
    );
}

#[test]
fn loop_range_wrap_preserves_overshoot() {
    let r = LoopRange::new(Beat::new(4.0), Beat::new(8.0)).unwrap();

    // Inside the region: untouched.
    assert_eq!(r.wrap(Beat::new(6.0)), Beat::new(6.0));
    // One beat past the end wraps to one beat past the start.
    assert_eq!(r.wrap(Beat::new(9.0)), Beat::new(5.0));
    // Exactly at the end wraps to the start.
    assert_eq!(r.wrap(Beat::new(8.0)), Beat::new(4.0));
    // More than one length past still lands inside.
    let far = r.wrap(Beat::new(4.0 + 4.0 * 3.5));
    assert!(far.get() >= 4.0 && far.get() < 8.0, "got {far:?}");
}

/// A wrap that rounds up to the loop's end is clamped inside it: `end`
/// is not in the region, and a clock parked on it would take the loop
/// for one armed behind the playhead and stop wrapping.
#[test]
fn a_wrap_never_lands_on_the_end() {
    // Found by search: `end - start` rounds up, so `rem_euclid` of this
    // overshoot is a hair over the true length, and `start + rem` rounds
    // to `end` exactly.
    for (start, end, past) in [
        (31.514089410586077, 35.695114633845506, 186.21202267118494),
        (3.5544260744842737, 5.620754820044198, 30.416699766763283),
    ] {
        let r = LoopRange::new(Beat::new(start), Beat::new(end)).expect("non-empty");
        let wrapped = r.wrap(Beat::new(past));
        assert!(
            r.contains(wrapped),
            "{past} wrapped to {wrapped:?}, outside {r:?}"
        );
    }
    // Brute force over many near-end overshoots of a tiny loop.
    let tiny = LoopRange::new(Beat::new(0.5), Beat::new(0.5 + 1e-9)).expect("non-empty");
    for i in 0..100_000u64 {
        let b = Beat::new(0.5 + 1e-9 + i as f64 * 1.7e-12);
        assert!(tiny.contains(tiny.wrap(b)), "{b:?} wrapped outside");
    }
}
