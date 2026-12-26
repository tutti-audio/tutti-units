use super::*;

/// **The next change is strictly after the beat**: a change on the beat itself is the one
/// in force, so it is not "after"; past the last change there is none.
#[test]
fn change_after_is_the_first_change_strictly_after_the_beat() {
    let map = MeterMap::new([
        MeterChange::new(Beat::ZERO, TimeSignature::default()),
        MeterChange::new(Beat::new(8.0), seven_eight()),
        MeterChange::new(Beat::new(15.0), TimeSignature::default()),
    ])
    .unwrap();
    assert_eq!(map.change_after(Beat::ZERO), Some(Beat::new(8.0)));
    assert_eq!(map.change_after(Beat::new(7.5)), Some(Beat::new(8.0)));
    assert_eq!(
        map.change_after(Beat::new(8.0)),
        Some(Beat::new(15.0)),
        "one on the beat is in force"
    );
    assert_eq!(
        map.change_after(Beat::new(15.0)),
        None,
        "the last stays for good"
    );
}

/// 7/8 — the meter that exposes every "numerator is the bar length" bug.
fn seven_eight() -> TimeSignature {
    TimeSignature::from_numbers(7, 8).unwrap()
}

/// A position a hair before a bar line is in the bar before it, at its
/// last beat: the remainder never reaches the unit it is a remainder of.
#[test]
fn a_position_just_before_a_bar_line_stays_in_the_bar_before() {
    let sig = TimeSignature::default();
    for tiny in [1e-20, 1e-17, 1e-16] {
        let p = sig.bar_at(Beat::new(-tiny));
        assert_eq!(p.bar, BarNumber::new(0), "{tiny:e}");
        assert_eq!(p.beat_in_bar, BeatsPerBar::new(4).unwrap(), "{tiny:e}");
        assert!(
            p.fraction >= BeatDuration::ZERO && p.fraction < sig.beat_length(),
            "{tiny:e}: {:?}",
            p.fraction
        );
    }
    // The same just before a later bar line, and in a compound meter.
    let p = seven_eight().bar_at(Beat::new(3.5 - 1e-15));
    assert_eq!(
        (p.bar, p.beat_in_bar),
        (BarNumber::new(1), BeatsPerBar::new(7).unwrap())
    );
    assert!(p.fraction < seven_eight().beat_length());
    // A position a hair under a beat line (a quotient that rounds up).
    let p = sig.bar_at(Beat::new(3.0 - 1e-16));
    assert!(p.fraction >= BeatDuration::ZERO && p.fraction < BeatDuration::new(1.0));
}

/// The `rem < 0` arm is reached by `-5e-324`: `v / 4` underflows to
/// `-0.0`, so the quotient is `-0` and the remainder is `v` itself.
#[test]
fn the_smallest_negative_position_is_the_last_instant_of_the_bar_before() {
    let sig = TimeSignature::default();
    let p = sig.bar_at(Beat::new(-5e-324));
    assert_eq!(p.bar, BarNumber::new(0));
    assert_eq!(p.beat_in_bar, BeatsPerBar::new(4).unwrap());
    assert!(p.fraction >= BeatDuration::ZERO && p.fraction < sig.beat_length());
}

#[test]
fn bar_length_handles_compound_meter() {
    assert_eq!(
        TimeSignature::default().bar_length(),
        BeatDuration::new(4.0)
    );
    assert_eq!(seven_eight().bar_length(), BeatDuration::new(3.5));
    assert_eq!(
        TimeSignature::from_numbers(3, 4).unwrap().bar_length(),
        BeatDuration::new(3.0)
    );
}

#[test]
fn beat_length_is_the_notated_beat() {
    assert_eq!(
        TimeSignature::default().beat_length(),
        BeatDuration::new(1.0)
    );
    assert_eq!(seven_eight().beat_length(), BeatDuration::new(0.5));
}

#[test]
fn signature_components_do_not_transpose() {
    // The whole reason the two halves are distinct types: transposing them
    // is a different meter, and with `u32` on both sides the swap would have
    // compiled silently.
    //
    // Uses a legal power-of-two denominator on both sides, so this compares
    // 7/8 against 8/8 rather than 7/8 against a coerced 8/8 — the first
    // version picked a rounded 7, which is 8, making the
    // assertion hold for a reason unrelated to its name.
    let seven_eight = TimeSignature::from_numbers(7, 8).unwrap();
    let eight_eighths = TimeSignature::from_numbers(8, 8).unwrap();
    assert_eq!(seven_eight.bar_length(), BeatDuration::new(3.5));
    assert_eq!(eight_eighths.bar_length(), BeatDuration::new(4.0));
    assert_ne!(seven_eight.bar_length(), eight_eighths.bar_length());
}

#[test]
fn constant_meter_counts_bars_from_one() {
    let m = TimeSignature::default();
    let at = |b: f64| m.bar_at(Beat::new(b));

    assert_eq!(at(0.0).bar, BarNumber::new(1));
    assert_eq!(at(0.0).beat_in_bar, BeatsPerBar::new(1).unwrap());
    assert!(at(0.0).is_downbeat());

    assert_eq!(at(2.5).bar, BarNumber::new(1));
    assert_eq!(at(2.5).beat_in_bar, BeatsPerBar::new(3).unwrap());
    assert_eq!(at(2.5).fraction, BeatDuration::new(0.5));
    assert!(!at(2.5).is_downbeat());

    assert_eq!(at(4.0).bar, BarNumber::new(2));
    assert_eq!(at(4.0).beat_in_bar, BeatsPerBar::new(1).unwrap());
    assert!(at(4.0).is_downbeat());
}

#[test]
fn constant_meter_handles_compound_bars() {
    // A 7/8 bar is 3.5 quarter notes, and the notated beat is an eighth.
    let m = seven_eight();
    assert_eq!(m.bar_at(Beat::ZERO).bar, BarNumber::new(1));
    assert_eq!(m.bar_at(Beat::new(3.0)).bar, BarNumber::new(1));
    assert_eq!(
        m.bar_at(Beat::new(3.0)).beat_in_bar,
        BeatsPerBar::new(7).unwrap()
    );
    // The second bar starts at 3.5 quarters, not at 7.
    assert_eq!(m.bar_at(Beat::new(3.5)).bar, BarNumber::new(2));
    assert!(m.bar_at(Beat::new(3.5)).is_downbeat());
}

#[test]
fn negative_positions_floor_into_preroll() {
    // Pre-roll: one quarter note before the start of bar 1 is the last beat
    // of bar 0 — NOT bar 0 beat -1, which is what truncating division gives.
    let m = TimeSignature::default();
    assert_eq!(m.bar_at(Beat::new(-1.0)).bar, BarNumber::new(0));
    assert_eq!(
        m.bar_at(Beat::new(-1.0)).beat_in_bar,
        BeatsPerBar::new(4).unwrap()
    );
    assert_eq!(m.bar_at(Beat::new(-4.0)).bar, BarNumber::new(0));
    assert_eq!(
        m.bar_at(Beat::new(-4.0)).beat_in_bar,
        BeatsPerBar::new(1).unwrap()
    );
    assert!(m.bar_at(Beat::new(-4.0)).is_downbeat());
    assert_eq!(m.bar_at(Beat::new(-5.0)).bar, BarNumber::new(-1));
}

#[test]
fn bar_start_inverts_bar_at() {
    let m = seven_eight();
    for bar in [-2i64, 0, 1, 2, 7, 40] {
        let bar = BarNumber::new(bar);
        let start = m.bar_start(bar);
        let round_trip = m.bar_at(start);
        assert_eq!(round_trip.bar, bar, "bar_start/bar_at disagree at {bar}");
        assert!(round_trip.is_downbeat());
        assert_eq!(round_trip.bar_start, start);
    }
}

/// Every bar start is its own bar's downbeat, also when a meter change sits
/// at a beat that is not a dyadic fraction (`0.1`, `1/3`), where the division
/// in `bar_at` rounds a hair under the bar line.
#[test]
fn a_bar_start_is_the_downbeat_of_its_own_bar_at_any_change_beat() {
    let sixty_fourth = TimeSignature::from_numbers(1, 64).unwrap();
    let three_four = TimeSignature::from_numbers(3, 4).unwrap();
    let signatures = [
        TimeSignature::default(),
        seven_eight(),
        three_four,
        sixty_fourth,
    ];
    for origin in [0.1, 0.3, 1.0 / 3.0, 4.1, 64.1, 1000.7] {
        for second in signatures {
            let map = MeterMap::new([
                MeterChange::new(Beat::ZERO, TimeSignature::default()),
                MeterChange::new(Beat::new(origin), second),
            ])
            .unwrap();
            for bar in 1..=400 {
                let bar = BarNumber::new(bar);
                let start = map.bar_start(bar);
                let at = map.bar_at(start);
                assert_eq!(at.bar, bar, "{second} @ {origin}: bar {bar} at {start:?}");
                assert!(at.is_downbeat(), "{second} @ {origin}: bar {bar}");
                assert_eq!(at.bar_start, start, "{second} @ {origin}: bar {bar}");
            }
        }
    }
}

/// A position just under a change belongs to a bar of the segment before it.
/// The edge is a change one step above where the segment before it would
/// start a bar: that bar start is under the change, so it is in the earlier
/// segment, but the change begins the next bar number.
#[test]
fn a_position_just_under_a_change_stays_in_the_segment_before() {
    let sixty_fourth = TimeSignature::from_numbers(1, 64).unwrap();
    for first in [0.1, 1.0 / 3.0, 4.1] {
        for signature in [sixty_fourth, seven_eight(), TimeSignature::default()] {
            for bars in [1i64, 3, 7, 40] {
                let rounded_start = first + signature.bar_length().get() * bars as f64;
                let second = rounded_start.next_up();
                let map = MeterMap::new([
                    MeterChange::new(Beat::ZERO, TimeSignature::default()),
                    MeterChange::new(Beat::new(first), signature),
                    MeterChange::new(Beat::new(second), TimeSignature::default()),
                ])
                .unwrap();
                let at_change = map.bar_at(Beat::new(second));
                let under = map.bar_at(Beat::new(rounded_start));
                assert!(
                    under.bar < at_change.bar,
                    "{signature} @ {first}, {bars} bars: {rounded_start} is bar {} and the change bar {}",
                    under.bar,
                    at_change.bar
                );
                assert_eq!(under.signature, signature);
                assert!(at_change.is_downbeat());
            }
        }
    }
}

/// The reported cases: 4/4 changing to 4/4 at beat 0.1, and 1/64 there.
#[test]
fn bars_after_a_change_at_beat_0_1_start_where_bar_start_says() {
    let four_four = MeterMap::new([
        MeterChange::new(Beat::ZERO, TimeSignature::default()),
        MeterChange::new(Beat::new(0.1), TimeSignature::default()),
    ])
    .unwrap();
    assert_eq!(
        four_four.bar_at(four_four.bar_start(BarNumber::new(3))).bar,
        BarNumber::new(3)
    );
    assert_eq!(
        four_four
            .bar_at(four_four.bar_start(BarNumber::new(18)))
            .bar,
        BarNumber::new(18)
    );
    let sixty_fourth = MeterMap::new([
        MeterChange::new(Beat::ZERO, TimeSignature::default()),
        MeterChange::new(Beat::new(0.1), TimeSignature::from_numbers(1, 64).unwrap()),
    ])
    .unwrap();
    assert_eq!(
        sixty_fourth
            .bar_at(sixty_fourth.bar_start(BarNumber::new(5)))
            .bar,
        BarNumber::new(5)
    );
}

#[test]
fn map_defaults_to_constant_four_four() {
    let map = MeterMap::default();
    assert_eq!(map.changes().len(), 1);
    assert_eq!(
        map.signature_at(Beat::new(1000.0)),
        TimeSignature::default()
    );
    // A default map must agree with the bare signature everywhere.
    let plain = TimeSignature::default();
    for b in [-3.5, 0.0, 1.0, 4.0, 17.25] {
        assert_eq!(map.bar_at(Beat::new(b)), plain.bar_at(Beat::new(b)));
        assert_eq!(map.signature_at(Beat::new(b)), plain);
    }
}

#[test]
fn map_with_one_change_matches_the_bare_signature() {
    // The single-entry map the `SetTimeSignature` sugar builds.
    let map = MeterMap::new([MeterChange::new(Beat::ZERO, seven_eight())]).unwrap();
    let plain = seven_eight();
    for b in [0.0, 1.75, 3.5, 10.0] {
        assert_eq!(map.bar_at(Beat::new(b)), plain.bar_at(Beat::new(b)));
        assert_eq!(
            map.bar_start(BarNumber::new(3)),
            plain.bar_start(BarNumber::new(3))
        );
    }
}

#[test]
fn map_numbers_bars_continuously_across_a_change() {
    // 4/4 for 2 bars (8 quarters), then 3/4.
    let map = MeterMap::new([
        MeterChange::new(Beat::ZERO, TimeSignature::default()),
        MeterChange::new(Beat::new(8.0), TimeSignature::from_numbers(3, 4).unwrap()),
    ])
    .unwrap();

    assert_eq!(map.bar_at(Beat::ZERO).bar, BarNumber::new(1));
    assert_eq!(map.bar_at(Beat::new(4.0)).bar, BarNumber::new(2));
    // The change lands exactly on bar 3's downbeat; numbering must not skip
    // or repeat.
    assert_eq!(map.bar_at(Beat::new(8.0)).bar, BarNumber::new(3));
    assert!(map.bar_at(Beat::new(8.0)).is_downbeat());
    assert_eq!(
        map.signature_at(Beat::new(8.0)).bar_length(),
        BeatDuration::new(3.0)
    );
    // Then 3-quarter bars.
    assert_eq!(map.bar_at(Beat::new(11.0)).bar, BarNumber::new(4));
    assert_eq!(map.bar_at(Beat::new(14.0)).bar, BarNumber::new(5));
}

#[test]
fn map_bar_start_inverts_bar_at_across_changes() {
    let map = MeterMap::new([
        MeterChange::new(Beat::ZERO, seven_eight()),
        MeterChange::new(Beat::new(14.0), TimeSignature::default()),
        MeterChange::new(Beat::new(30.0), TimeSignature::from_numbers(5, 8).unwrap()),
    ])
    .unwrap();

    for bar in 1..=20i64 {
        let bar = BarNumber::new(bar);
        let start = map.bar_start(bar);
        let back = map.bar_at(start);
        assert_eq!(
            back.bar, bar,
            "round trip failed at {bar} (start {start:?})"
        );
        assert!(back.is_downbeat(), "bar {bar} start is not a downbeat");
    }
}

/// A list that is not in beat order is refused with where it goes wrong, not sorted.
#[test]
fn map_refuses_an_unsorted_list() {
    let refused = MeterMap::new([
        MeterChange::new(Beat::ZERO, TimeSignature::default()),
        MeterChange::new(Beat::new(16.0), seven_eight()),
        MeterChange::new(Beat::new(4.0), TimeSignature::default()),
    ]);
    assert_eq!(
        refused,
        Err(MeterMapError::Unsorted {
            index: 2,
            previous: Beat::new(16.0),
            beat: Beat::new(4.0),
        })
    );
}

/// A list with no change at beat 0 is refused, whether it is empty, starts later or starts
/// before the origin: no default signature is made up.
#[test]
fn map_refuses_a_list_with_no_change_at_the_origin() {
    assert_eq!(
        MeterMap::new([]),
        Err(MeterMapError::NoChangeAtOrigin { first: None })
    );
    for first in [4.0, -4.0] {
        assert_eq!(
            MeterMap::new([
                MeterChange::new(Beat::new(first), TimeSignature::default()),
                MeterChange::new(Beat::new(16.0), seven_eight()),
            ]),
            Err(MeterMapError::NoChangeAtOrigin {
                first: Some(Beat::new(first))
            }),
            "first change at {first}"
        );
    }
}

/// Two changes at one beat are refused, whichever signatures they hold: no "last one wins".
#[test]
fn map_refuses_two_changes_at_one_beat() {
    for second in [TimeSignature::default(), seven_eight()] {
        assert_eq!(
            MeterMap::new([
                MeterChange::new(Beat::ZERO, TimeSignature::default()),
                MeterChange::new(Beat::ZERO, second),
            ]),
            Err(MeterMapError::Duplicate {
                index: 1,
                beat: Beat::ZERO
            })
        );
    }
}

/// A list in beat order with a change at beat 0 is the map, its changes as given and its bars
/// numbered across them.
#[test]
fn map_accepts_a_sorted_list_from_the_origin_and_keeps_it() {
    let changes = [
        MeterChange::new(Beat::ZERO, TimeSignature::default()),
        MeterChange::new(Beat::new(8.0), seven_eight()),
        MeterChange::new(Beat::new(15.0), TimeSignature::default()),
    ];
    let map = MeterMap::new(changes).unwrap();
    assert_eq!(map.changes(), changes);
    assert_eq!(
        map.signature_at(Beat::new(-100.0)),
        TimeSignature::default()
    );
    // 4/4 for two bars, 7/8 for two (8 to 15), then 4/4 from bar 5.
    assert_eq!(
        map.bar_numbers(),
        [BarNumber::new(1), BarNumber::new(3), BarNumber::new(5)]
    );
}

/// The refusal says which change and why, in words a person can act on.
#[test]
fn a_meter_map_refusal_reads_as_what_is_wrong() {
    let text = MeterMapError::Unsorted {
        index: 2,
        previous: Beat::new(16.0),
        beat: Beat::new(4.0),
    }
    .to_string();
    assert_eq!(
        text,
        "the meter change at index 2 (beat 4) comes before the one ahead of it (beat 16)"
    );
    assert_eq!(
        MeterMapError::NoChangeAtOrigin { first: None }.to_string(),
        "the first meter change must be at beat 0, not an empty list"
    );
    assert_eq!(
        MeterMapError::NoChangeAtOrigin {
            first: Some(Beat::new(4.0))
        }
        .to_string(),
        "the first meter change must be at beat 0, not beat 4"
    );
}

#[test]
fn map_starts_a_new_bar_at_an_off_grid_change() {
    // 4/4, then a change partway into a bar. However short the leading
    // fragment, it still counts as one bar, so the change always begins
    // bar 2 — and bar 1 has exactly one downbeat.
    //
    // Swept rather than fixed at a single offset: 2.0 is the one value a
    // `.round()`-based bar count gets right by accident, so a test pinned
    // there passes over the bug every other offset exposes.
    for offset in [0.5, 1.0, 2.0, 3.0, 3.5] {
        let map = MeterMap::new([
            MeterChange::new(Beat::ZERO, TimeSignature::default()),
            MeterChange::new(
                Beat::new(offset),
                TimeSignature::from_numbers(3, 4).unwrap(),
            ),
        ])
        .unwrap();
        assert_eq!(
            map.bar_at(Beat::ZERO).bar,
            BarNumber::new(1),
            "origin must be bar 1 (change at {offset})"
        );
        assert_eq!(
            map.bar_at(Beat::new(offset)).bar,
            BarNumber::new(2),
            "the change must begin a new bar (change at {offset})"
        );
        assert!(map.bar_at(Beat::new(offset)).is_downbeat());
        // Bar 1 has exactly one downbeat: the origin, not the change.
        assert_eq!(map.bar_start(BarNumber::new(1)), Beat::ZERO);
        assert_eq!(map.bar_start(BarNumber::new(2)), Beat::new(offset));
        // And the following 3/4 bar lands one bar-length later.
        assert_eq!(
            map.bar_at(Beat::new(offset + 3.0)).bar,
            BarNumber::new(3),
            "3/4 bar after the change (change at {offset})"
        );
    }
}

/// A segment that *is* an exact multiple of its bar length must not gain a
/// spurious extra bar from the round-up — the case `BAR_COUNT_EPSILON` exists
/// for.
#[test]
fn map_does_not_over_count_an_exact_segment() {
    let map = MeterMap::new([
        MeterChange::new(Beat::ZERO, TimeSignature::default()),
        // Exactly four 4/4 bars.
        MeterChange::new(Beat::new(16.0), TimeSignature::from_numbers(3, 4).unwrap()),
    ])
    .unwrap();
    assert_eq!(map.bar_at(Beat::new(16.0)).bar, BarNumber::new(5));
    assert_eq!(map.bar_start(BarNumber::new(5)), Beat::new(16.0));
    // No gap: bar 4 is the last 4/4 bar and starts at 12.
    assert_eq!(map.bar_start(BarNumber::new(4)), Beat::new(12.0));
}

/// Deserialization must route through the validating constructors.
///
/// A derived `Deserialize` writes the private field directly, so a document
/// claiming `0/0` would produce a value the type says is impossible and make
/// `bar_length` `NaN` — on the audio thread, via the metronome.
///
/// A hostile value is refused, not coerced: the document does not load.
#[cfg(feature = "serde")]
#[test]
fn deserialization_refuses_hostile_values() {
    for doc in [
        r#"{"beats_per_bar":0,"note_value":0}"#,
        r#"{"beats_per_bar":9999,"note_value":9999}"#,
        r#"{"beats_per_bar":4,"note_value":5}"#,
        r#"{"beats_per_bar":0,"note_value":4}"#,
    ] {
        assert!(serde_json::from_str::<TimeSignature>(doc).is_err(), "{doc}");
    }

    // And the round trip still holds for legal values.
    let json = r#"{"beats_per_bar":7,"note_value":8}"#;
    assert_eq!(serde_json::to_string(&seven_eight()).unwrap(), json);
    assert_eq!(
        serde_json::from_str::<TimeSignature>(json).unwrap(),
        seven_eight()
    );
}

/// Beat 9.25 in 7/8 (a bar is 3.5 quarters, a beat 0.5) is in bar 3, which starts at 7, on its fifth
/// beat and a quarter past it.
#[cfg(feature = "serde")]
#[test]
fn a_bar_position_is_its_fields_on_the_wire() {
    let at = seven_eight().bar_at(Beat::new(9.25));
    let json = r#"{"bar":3,"beat_in_bar":5,"bar_start":7.0,"fraction":0.25,"signature":{"beats_per_bar":7,"note_value":8}}"#;
    assert_eq!(serde_json::to_string(&at).unwrap(), json);
    assert_eq!(serde_json::from_str::<BarPosition>(json).unwrap(), at);
}

/// A non-finite beat is refused, not dropped: it would make comparison non-transitive and break
/// `PartialEq` reflexivity, which would silently defeat the projection's change gate. It is named
/// before any ordering fault, so a NaN is never compared.
#[test]
fn map_refuses_non_finite_beats() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let refused = MeterMap::new([
            MeterChange::new(Beat::ZERO, TimeSignature::default()),
            MeterChange::new(Beat::new(bad), seven_eight()),
            MeterChange::new(Beat::new(8.0), seven_eight()),
        ]);
        let Err(MeterMapError::NotFinite { index: 1, beat }) = refused else {
            panic!("{bad}: {refused:?}");
        };
        assert_eq!(beat.get().to_bits(), bad.to_bits());
    }
}

/// A change cannot be put where no change can be: before the origin or not at a finite beat.
#[test]
fn with_change_at_refuses_a_beat_a_change_cannot_take() {
    let map = MeterMap::default();
    assert_eq!(
        map.with_change_at(Beat::new(-4.0), seven_eight()),
        Err(MeterMapError::NoChangeAtOrigin {
            first: Some(Beat::new(-4.0))
        })
    );
    assert!(matches!(
        map.with_change_at(Beat::new(f64::NAN), seven_eight()),
        Err(MeterMapError::NotFinite { index: 0, .. })
    ));
}

#[test]
fn display_reads_as_music() {
    assert_eq!(seven_eight().to_string(), "7/8");
    assert_eq!(TimeSignature::default().to_string(), "4/4");
}

/// A multi-change map survives the round trip, cache included.
///
/// `starts` is not on the wire, so this also asserts it is *re-derived*
/// correctly rather than merely restored.
#[cfg(feature = "serde")]
#[test]
fn map_round_trips_and_rederives_its_cache() {
    let map = MeterMap::new([
        MeterChange::new(Beat::ZERO, TimeSignature::default()),
        MeterChange::new(Beat::new(8.0), seven_eight()),
        MeterChange::new(Beat::new(22.0), TimeSignature::from_numbers(3, 4).unwrap()),
    ])
    .unwrap();

    let back: MeterMap = serde_json::from_str(&serde_json::to_string(&map).unwrap()).unwrap();
    assert_eq!(back, map);
    assert_eq!(
        back.bar_numbers(),
        map.bar_numbers(),
        "the derived cache must come back identical"
    );
    // And it answers lookups the same, which is what the cache is for.
    assert_eq!(
        back.bar_at(Beat::new(22.0)).bar,
        map.bar_at(Beat::new(22.0)).bar
    );
}

/// The wire form is the change list *and nothing else*.
///
/// Pinned so that emitting the derived cache — by adding
/// `#[derive(Serialize)]`, or by serializing the pair — fails here instead of
/// silently putting it in every saved document, where it could contradict
/// `changes`.
///
/// Asserted by **parsing back as `Vec<MeterChange>`**, not by substring. A
/// substring check is too weak: serializing `(&changes, &starts)` emits
/// `[[{..},{..}],[1,3]]`, which still starts with `[` and contains no
/// `"starts"` key, so it slips past both. Round-tripping through the exact
/// expected type is what makes the extra element a failure.
#[cfg(feature = "serde")]
#[test]
fn the_derived_cache_is_not_on_the_wire() {
    let changes = [
        MeterChange::new(Beat::ZERO, TimeSignature::default()),
        MeterChange::new(Beat::new(8.0), seven_eight()),
    ];
    let json = serde_json::to_string(&MeterMap::new(changes).unwrap()).unwrap();

    let wire: Vec<MeterChange> = serde_json::from_str(&json)
        .unwrap_or_else(|e| panic!("wire form must be exactly the change list: {e} in {json}"));
    assert_eq!(wire, changes, "got {json}");
}

/// Deserialization routes through `new()`, so a hostile file inherits every
/// invariant instead of bypassing them — the same argument
/// [`deserialization_refuses_hostile_values`] makes one level down.
///
/// Each fault is refused with the text of its [`MeterMapError`]: unsorted, repeated at a
/// beat, missing an origin change, empty. A derived `Deserialize` would accept all of them
/// verbatim.
///
/// The non-finite case is deliberately absent. JSON has no literal for it and
/// `serde_json` rejects `1e999` as "number out of range", so a NaN beat
/// cannot arrive through this format at all — and the only dev-dependency
/// here is `serde_json`, so there is no binary format on hand that could
/// carry one. What covers it is structural rather than a test: the impl's
/// sole path is `MeterMap::new`, whose refusal is pinned by
/// [`map_refuses_non_finite_beats`].
#[cfg(feature = "serde")]
#[test]
fn map_deserialization_refuses_a_hostile_file() {
    let four = r#""signature": {"beats_per_bar": 4, "note_value": 4}"#;
    let seven = r#""signature": {"beats_per_bar": 7, "note_value": 8}"#;
    for (doc, text) in [
        (
            format!(
                r#"[{{"beat": 0.0, {four}}}, {{"beat": 16.0, {four}}}, {{"beat": 8.0, {seven}}}]"#
            ),
            "comes before the one ahead of it",
        ),
        (
            format!(
                r#"[{{"beat": 0.0, {four}}}, {{"beat": 8.0, {four}}}, {{"beat": 8.0, {seven}}}]"#
            ),
            "repeats beat 8",
        ),
        (
            format!(r#"[{{"beat": 8.0, {four}}}]"#),
            "must be at beat 0, not beat 8",
        ),
        ("[]".to_string(), "not an empty list"),
    ] {
        let refused = serde_json::from_str::<MeterMap>(&doc)
            .unwrap_err()
            .to_string();
        assert!(refused.contains(text), "{doc}: {refused}");
    }
}

/// A signature the file states as `0/0` is refused, not taken literally and
/// not repaired: nested inside a map, so this covers the path a document
/// actually uses. A legal one beside it still loads.
#[cfg(feature = "serde")]
#[test]
fn map_deserialization_refuses_nested_signatures() {
    for doc in [
        r#"[{"beat": 0.0, "signature": {"beats_per_bar": 0, "note_value": 0}}]"#,
        r#"[{"beat": 0.0, "signature": {"beats_per_bar": 4, "note_value": 5}}]"#,
    ] {
        assert!(serde_json::from_str::<MeterMap>(doc).is_err(), "{doc}");
    }
    let map: MeterMap = serde_json::from_str(
        r#"[{"beat": 0.0, "signature": {"beats_per_bar": 7, "note_value": 8}}]"#,
    )
    .unwrap();
    let sig = map.signature_at(Beat::ZERO);
    assert_eq!(sig, seven_eight());
    assert!(
        sig.bar_length().get().is_finite(),
        "a NaN bar length would reach the metronome on the audio thread"
    );
}

/// With a 4/4 change then 3/4 from beat 7/3 (bar 2 starts there, the short
/// first bar counting), the next bar line from any beat is `7/3 + 3k` or
/// 7/3, the same beat `bar_start` gives for the next bar, and a bar line
/// is its own next bar line at a change beat that is not dyadic.
#[test]
fn next_bar_line_agrees_with_bar_at_and_bar_start_after_a_change_at_seven_thirds() {
    let at = 7.0 / 3.0;
    let map = MeterMap::new([
        MeterChange::new(Beat::ZERO, TimeSignature::from_numbers(4, 4).unwrap()),
        MeterChange::new(Beat::new(at), TimeSignature::from_numbers(3, 4).unwrap()),
    ])
    .unwrap();
    assert_eq!(map.next_bar_line(Beat::ZERO), Beat::ZERO);
    assert_eq!(map.next_bar_line(Beat::new(0.5)), Beat::new(at));
    assert_eq!(
        map.next_bar_line(Beat::new(at)),
        Beat::new(at),
        "the change's own bar"
    );
    for k in 0..200u32 {
        let line = Beat::new(at + 3.0 * f64::from(k));
        assert_eq!(map.bar_start(BarNumber::new(2 + i64::from(k))), line);
        assert_eq!(map.next_bar_line(line), line, "bar line {k}");
        let mid = Beat::new(line.get() + 1.5);
        let next = Beat::new(at + 3.0 * f64::from(k + 1));
        assert_eq!(map.next_bar_line(mid), next, "mid-bar {k}");
        let position = map.bar_at(mid);
        assert_eq!(map.bar_start(position.bar + BarCount::new(1)), next);
    }
}

/// 4/4: mid-bar goes to the next bar line, a downbeat is its own.
#[test]
fn next_bar_line_is_at_or_after_the_beat() {
    let m = MeterMap::default();
    assert_eq!(m.next_bar_line(Beat::new(1.3)), Beat::new(4.0));
    assert_eq!(m.next_bar_line(Beat::new(4.0)), Beat::new(4.0));
    assert_eq!(m.next_bar_line(Beat::new(7.99)), Beat::new(8.0));
    let three_four = MeterMap::new([
        MeterChange::new(Beat::ZERO, TimeSignature::from_numbers(4, 4).unwrap()),
        MeterChange::new(Beat::new(4.0), TimeSignature::from_numbers(3, 4).unwrap()),
    ])
    .unwrap();
    assert_eq!(three_four.next_bar_line(Beat::new(5.0)), Beat::new(7.0));
}

/// A change keeps the meter before its bar line, drops what came after,
/// and a repeat of the meter in force is no change.
#[test]
fn with_change_at_truncates_and_a_repeat_is_nothing() {
    let project = MeterMap::new([
        MeterChange::new(Beat::ZERO, TimeSignature::from_numbers(4, 4).unwrap()),
        MeterChange::new(Beat::new(16.0), TimeSignature::from_numbers(5, 4).unwrap()),
    ])
    .unwrap();
    let new = project
        .with_change_at(Beat::new(8.0), TimeSignature::from_numbers(3, 4).unwrap())
        .unwrap()
        .unwrap();
    assert_eq!(
        new.changes(),
        [
            MeterChange::new(Beat::ZERO, TimeSignature::from_numbers(4, 4).unwrap()),
            MeterChange::new(Beat::new(8.0), TimeSignature::from_numbers(3, 4).unwrap()),
        ]
    );
    assert!(
        MeterMap::default()
            .with_change_at(Beat::new(8.0), TimeSignature::from_numbers(4, 4).unwrap())
            .unwrap()
            .is_none()
    );
    assert!(
        project
            .with_change_at(Beat::new(8.0), TimeSignature::from_numbers(4, 4).unwrap())
            .unwrap()
            .is_some(),
        "the change after it is dropped"
    );
}

/// A change at a bar line replaces the change already there, and bar 2
/// stays where the old meter put it.
#[test]
fn with_change_at_a_change_beat_replaces_it() {
    let project = MeterMap::new([
        MeterChange::new(Beat::ZERO, TimeSignature::from_numbers(4, 4).unwrap()),
        MeterChange::new(Beat::new(4.0), TimeSignature::from_numbers(3, 4).unwrap()),
    ])
    .unwrap();
    let new = project
        .with_change_at(Beat::new(4.0), TimeSignature::from_numbers(5, 4).unwrap())
        .unwrap()
        .unwrap();
    assert_eq!(
        new.signature_at(Beat::new(4.0)),
        TimeSignature::from_numbers(5, 4).unwrap()
    );
    assert_eq!(new.bar_start(BarNumber::new(2)), Beat::new(4.0));
    assert_eq!(new.bar_start(BarNumber::new(3)), Beat::new(9.0));
}

/// **`bar_at` is total over every beat**: a beat past the `i64` bar range, or an infinite one,
/// saturates at the last bar on its side, with the offset inside the bar; a NaN beat reads the
/// origin. None panics or wraps, whatever the build profile.
#[test]
fn bar_at_saturates_at_the_ends_of_the_bar_range_and_reads_nan_as_the_origin() {
    let signature = TimeSignature::default();
    let map = MeterMap::new([
        MeterChange::new(Beat::ZERO, signature),
        MeterChange::new(Beat::new(8.0), seven_eight()),
    ])
    .unwrap();
    for raw in [
        f64::INFINITY,
        f64::MAX,
        1e300,
        1e19,
        f64::NEG_INFINITY,
        f64::MIN,
        -1e300,
        -1e19,
    ] {
        let beat = Beat::new(raw);
        for position in [signature.bar_at(beat), map.bar_at(beat)] {
            assert!(
                position.fraction >= BeatDuration::ZERO
                    && position.fraction < position.beat_length(),
                "{raw}: fraction {:?}",
                position.fraction
            );
            assert!(
                (1..=position.signature.beats_per_bar().get())
                    .contains(&position.beat_in_bar.get()),
                "{raw}: beat {:?}",
                position.beat_in_bar
            );
        }
    }
    for beat in [f64::INFINITY, f64::MAX, 1e300] {
        assert_eq!(signature.bar_at(Beat::new(beat)).bar.get(), i64::MAX);
        assert_eq!(map.bar_at(Beat::new(beat)).bar.get(), i64::MAX);
    }
    for beat in [f64::NEG_INFINITY, f64::MIN, -1e300] {
        // Bar 1 is the origin, so the first bar below the `i64` range is `MIN + 1`.
        assert_eq!(signature.bar_at(Beat::new(beat)).bar.get(), i64::MIN + 1);
        assert_eq!(map.bar_at(Beat::new(beat)).bar.get(), i64::MIN + 1);
    }
    assert_eq!(
        signature.bar_at(Beat::new(f64::NAN)),
        signature.bar_at(Beat::ZERO)
    );
    assert_eq!(map.bar_at(Beat::new(f64::NAN)), map.bar_at(Beat::ZERO));
}

fn map_of(changes: &[(f64, u32, u32)]) -> MeterMap {
    MeterMap::new(changes.iter().map(|&(beat, top, bottom)| {
        MeterChange::new(
            Beat::new(beat),
            TimeSignature::from_numbers(top, bottom).unwrap(),
        )
    }))
    .unwrap()
}

/// On the line `bar_start(bar)`, one `f64` before it and one after it, for each bar of `bars`.
fn assert_lines_are_exact(map: &MeterMap, bars: core::ops::Range<i64>) {
    for n in bars {
        let line = map.bar_start(BarNumber::new(n));
        let next = map.bar_start(BarNumber::new(n + 1));
        let before = Beat::new(line.get().next_down());
        let after = Beat::new(line.get().next_up());
        assert!(line < next, "bar {n}");
        assert_eq!(map.next_bar_line(before), line, "before bar {n}");
        assert_eq!(map.next_bar_line(line), line, "on bar {n}");
        assert_eq!(map.next_bar_line(after), next, "after bar {n}");
        assert!(map.bar_at(line).is_downbeat(), "on bar {n}");
        assert!(!map.bar_at(before).is_downbeat(), "before bar {n}");
        assert!(!map.bar_at(after).is_downbeat(), "after bar {n}");
    }
}

#[test]
fn a_bar_line_is_itself_and_the_next_f64_is_past_it() {
    assert_lines_are_exact(&map_of(&[(0.0, 4, 4)]), -3..20);
    assert_lines_are_exact(&map_of(&[(0.0, 4, 4), (8.0, 7, 8)]), -3..20);
    // A change that cuts a bar short, and one at a beat that is no dyadic fraction.
    assert_lines_are_exact(&map_of(&[(0.0, 4, 4), (6.0, 3, 4)]), -3..20);
    assert_lines_are_exact(&map_of(&[(0.0, 4, 4), (7.0 / 3.0, 7, 8)]), -3..40);
    assert_lines_are_exact(&map_of(&[(0.0, 3, 4), (0.1, 5, 16), (4.1, 4, 4)]), -3..20);
}

#[test]
fn bar_lines_are_exact_at_large_beats() {
    // 2^32 beats is 2^30 bars of 4/4: the change is on a line.
    let change = 4_294_967_296.0;
    let map = map_of(&[(0.0, 4, 4), (change, 7, 8)]);
    let first = (1_i64 << 30) + 1;
    assert_eq!(map.bar_start(BarNumber::new(first)), Beat::new(change));
    assert_lines_are_exact(&map, first - 8..first + 40);
    // Near beat 2^40 the `f64`s are 2^-12 apart.
    let far = first + (1_i64 << 38);
    assert_lines_are_exact(&map, far..far + 40);
}

#[test]
fn a_bar_line_closer_than_a_thousandth_after_another_is_found() {
    let map = map_of(&[(0.0, 4, 4), (4.0005, 3, 4)]);
    assert_eq!(
        map.next_bar_line(Beat::new(4.0_f64.next_up())),
        Beat::new(4.0005)
    );
    assert_eq!(map.next_bar_line(Beat::new(4.0004)), Beat::new(4.0005));
}

#[test]
fn next_bar_line_of_a_nan_beat_is_beat_0() {
    let map = map_of(&[(0.0, 4, 4)]);
    assert_eq!(map.next_bar_line(Beat::new(f64::NAN)), Beat::ZERO);
}

#[test]
fn next_bar_line_past_the_last_bar_number_gives_a_line_not_after_the_beat() {
    let map = map_of(&[(0.0, 4, 4), (8.0, 7, 8)]);
    for beat in [1e300, f64::MAX, f64::INFINITY] {
        let line = map.next_bar_line(Beat::new(beat));
        assert!(
            line.get().is_finite() && line.get() <= beat,
            "{beat}: {line:?}"
        );
    }
    assert!(map.next_bar_line(Beat::new(-1e300)).get() >= -1e300);
}

/// A signature set with one of its bar lines has its bars on every line a bar length from it, whichever is
/// given, and is the map a list of changes makes.
#[test]
fn set_signature_puts_the_bar_lines_where_the_given_one_is() {
    let three_four = TimeSignature::from_numbers(3, 4).unwrap();
    let mut on_zero = MeterMap::new([
        MeterChange::new(Beat::ZERO, TimeSignature::default()),
        MeterChange::new(Beat::new(8.0), seven_eight()),
        MeterChange::new(Beat::new(15.0), TimeSignature::default()),
    ])
    .unwrap();
    on_zero.set_signature(three_four, Beat::new(12.0)).unwrap();
    let plain = MeterMap::new([MeterChange::new(Beat::ZERO, three_four)]).unwrap();
    assert_eq!(on_zero, plain);

    let short = MeterMap::new([
        MeterChange::new(Beat::ZERO, three_four),
        MeterChange::new(Beat::new(1.0), three_four),
    ])
    .unwrap();
    for line in [-2.0, 1.0, 4.0, 301.0] {
        let mut map = MeterMap::default();
        map.set_signature(three_four, Beat::new(line)).unwrap();
        assert_eq!(map, short, "the bar line on beat {line}");
    }
}

/// A bar line a rounding step off a multiple of the bar length is that multiple: no sliver of a bar.
#[test]
fn set_signature_takes_a_line_within_rounding_of_a_whole_bar_as_whole() {
    let plain = MeterMap::new([MeterChange::new(Beat::ZERO, seven_eight())]).unwrap();
    for line in [35.0_f64.next_down(), 35.0, 35.0_f64.next_up()] {
        let mut map = MeterMap::default();
        map.set_signature(seven_eight(), Beat::new(line)).unwrap();
        assert_eq!(map, plain, "the bar line on beat {line}");
    }
}

/// A bar line that is no beat is refused and leaves the map as it was.
#[test]
fn set_signature_refuses_a_line_that_is_not_finite() {
    for line in [f64::NAN, f64::INFINITY] {
        let mut map = MeterMap::default();
        let refused = map.set_signature(seven_eight(), Beat::new(line));
        assert!(matches!(refused, Err(MeterMapError::NotFinite { .. })));
        assert_eq!(map, MeterMap::default());
    }
}

/// After the first call the map has room for any signature and line: the calls after it stay in the same
/// memory.
#[test]
fn set_signature_uses_the_memory_the_map_has() {
    let mut map = MeterMap::default();
    map.set_signature(seven_eight(), Beat::ZERO).unwrap();
    let memory = (map.changes.as_ptr(), map.starts.as_ptr());
    for line in 0..20 {
        map.set_signature(TimeSignature::default(), Beat::new(f64::from(line)))
            .unwrap();
        assert_eq!((map.changes.as_ptr(), map.starts.as_ptr()), memory);
    }
}
