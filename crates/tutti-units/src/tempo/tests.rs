use super::*;

/// The affine discipline: subtracting two positions yields a *displacement*,
/// and only a displacement can be added back to a position.
#[test]
fn beat_and_beat_duration_form_an_affine_pair() {
    let a = Beat(4.0);
    let b = Beat(6.5);

    let span: BeatDuration = b - a;
    assert_eq!(span, BeatDuration(2.5));

    assert_eq!(a + span, b);
    assert_eq!(b - span, a);

    let mut cursor = Beat(0.0);
    cursor += BeatDuration(0.25);
    assert_eq!(cursor, Beat(0.25));
}

#[test]
fn beat_duration_to_seconds_is_the_readout_conversion() {
    // At 120 BPM a beat is half a second.
    assert_eq!(
        BeatDuration(1.0).to_seconds(Bpm::new(120.0).unwrap()),
        Seconds::new(0.5)
    );
    assert_eq!(
        BeatDuration(4.0).to_seconds(Bpm::new(120.0).unwrap()),
        Seconds::new(2.0)
    );
    assert_eq!(
        BeatDuration(1.0).to_seconds(Bpm::new(60.0).unwrap()),
        Seconds::new(1.0)
    );
    // The slowest tempo a `Bpm` holds (zero is not one) yields zero rather
    // than inf.
    assert_eq!(
        BeatDuration(1.0).to_seconds(Bpm::new(f64::MIN_POSITIVE).unwrap()),
        Seconds::new(0.0)
    );
}

#[test]
fn beat_splits_into_floor_and_fraction() {
    let b = Beat(4.75);
    assert_eq!(b.floor(), Beat(4.0));
    assert_eq!(b.fract(), BeatDuration(0.75));
    // The two halves recombine, and are visibly different kinds of thing.
    assert_eq!(b.floor() + b.fract(), b);
}

#[test]
fn cycles_in_reads_the_divisor_as_a_span_not_a_frequency() {
    // The reciprocal that shipped twice: a *longer* span is a *slower*
    // source. Under the Hz reading, 2.0 would be twice as fast and land on
    // cycle 8 here.
    assert_eq!(Beat(4.0).to_cycles(BeatsPerCycle::new(2.0).unwrap()), 2.0);
    assert_eq!(Beat(4.0).to_cycles(BeatsPerCycle::new(0.5).unwrap()), 8.0);

    // Un-wrapped: the integer part is the cycle index a stepped shape
    // addresses itself by, the fraction is the phase.
    let c = Beat(5.0).to_cycles(BeatsPerCycle::new(2.0).unwrap());
    assert_eq!(c.floor(), 2.0);
    assert_eq!(c.fract(), 0.5);
}

#[test]
fn cycles_in_is_computed_in_f64() {
    // Dividing `beat as f32` by an f32 span is exact for power-of-two spans
    // and drifts on everything else.
    let beat = Beat(1_000_000.0);
    let span = BeatsPerCycle::new(3.0).unwrap();
    let wide = beat.to_cycles(span);
    let narrowed = ((beat.get() as f32) / (span.get() as f32)) as f64;
    assert!(
        (wide.fract() - narrowed.fract()).abs() > 0.01,
        "the narrowing this method exists to avoid should be measurable here"
    );
    assert_eq!(wide, 1_000_000.0 / 3.0);
}

#[test]
fn beat_duration_ratio_counts_how_many_fit() {
    // "how many samples fit in this beat span" — the dimensional analysis
    // a rate type would otherwise be invented for.
    let span = BeatDuration(1.0);
    let per_sample = BeatDuration(0.25);
    let n: f64 = span / per_sample;
    assert_eq!(n, 4.0);
}

#[test]
fn rem_euclid_wraps_negative_overshoot_inside_the_span() {
    let len = BeatDuration(4.0);
    // Plain `%` keeps the dividend's sign, landing outside the span.
    assert_eq!(BeatDuration(-1.0) % len, BeatDuration(-1.0));
    // `rem_euclid` is the wrapping-safe form.
    assert_eq!(BeatDuration(-1.0).rem_euclid(len), BeatDuration(3.0));
}

#[test]
fn bpm_differs_from_ignores_ulp_noise() {
    let a = Bpm::new(120.0).unwrap();
    assert!(!a.is_apart_by_more_than(Bpm::new(120.000_000_1).unwrap(), Bpm::new(0.001).unwrap()));
    assert!(a.is_apart_by_more_than(Bpm::new(140.0).unwrap(), Bpm::new(0.001).unwrap()));
}

/// **A beat of half a second is exactly 120 bpm, and a beat of no length has no tempo.**
#[test]
fn a_beat_period_is_sixty_over_its_seconds() {
    assert_eq!(
        Bpm::from_beat_period(Seconds::new(0.5)),
        Some(Bpm::new(120.0).unwrap())
    );
    assert_eq!(
        Bpm::from_beat_period(Seconds::new(2.0)),
        Some(Bpm::new(30.0).unwrap())
    );
    for bad in [0.0, -0.5, f64::NAN, f64::INFINITY] {
        let tempo = Bpm::from_beat_period(Seconds::new(bad));
        // An infinite period is a tempo of zero, which is none either.
        assert_eq!(tempo, None, "{bad}");
    }
    // 60 over a period below 60 / MAX overflows to infinity: outside `Bpm`'s range.
    assert_eq!(Bpm::from_beat_period(Seconds::new(1e-308)), None);
    // The largest finite period still has a finite, positive tempo.
    assert_eq!(
        Bpm::from_beat_period(Seconds::new(f64::MAX)),
        Some(Bpm::new(60.0 / f64::MAX).unwrap())
    );
}

/// **At 120 bpm a beat lasts exactly half a second, and the period leads back
/// to its tempo.**
#[test]
fn a_tempos_beat_period_is_sixty_over_its_bpm() {
    assert_eq!(Bpm::new(120.0).unwrap().to_beat_period(), Seconds::new(0.5));
    assert_eq!(Bpm::new(30.0).unwrap().to_beat_period(), Seconds::new(2.0));
    for bpm in [30.0, 60.0, 120.0, 240.0] {
        let tempo = Bpm::new(bpm).unwrap();
        assert_eq!(
            Bpm::from_beat_period(tempo.to_beat_period()),
            Some(tempo),
            "{bpm}"
        );
    }
}

/// **The beats over a span are the tempo times the span over 60.**
///
/// 2 s at 90 bpm is 180 / 60 = 3 beats, and one beat period at any tempo is
/// one beat; each product here is exact in binary.
#[test]
fn the_beats_in_a_span_are_bpm_times_seconds_over_sixty() {
    assert_eq!(
        Bpm::new(90.0).unwrap().to_beats(Seconds::new(2.0)),
        BeatDuration::new(3.0)
    );
    assert_eq!(
        Bpm::new(120.0).unwrap().to_beats(Seconds::new(0.25)),
        BeatDuration::new(0.5)
    );
    assert_eq!(
        Bpm::new(120.0).unwrap().to_beats(Seconds::new(-1.0)),
        BeatDuration::new(-2.0)
    );
    for tempo in [30.0, 60.0, 120.0, 240.0] {
        let tempo = Bpm::new(tempo).unwrap();
        assert_eq!(
            tempo.to_beats(tempo.to_beat_period()),
            BeatDuration::new(1.0)
        );
    }
}

/// `Beat::finite` refuses NaN and the infinities and keeps any finite value.
#[test]
fn a_beat_from_outside_must_be_finite() {
    for raw in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(Beat::finite(raw), None, "{raw}");
    }
    for raw in [0.0, -2.5, 1e9] {
        assert_eq!(Beat::finite(raw).map(Beat::get), Some(raw));
    }
}

/// One beat at 120 BPM and 48 kHz spans 48 000 × 60 / 120 = 24 000 frames, and
/// the converters scale by exactly that: half a beat back is 12 000 frames
/// back, 6 000 frames is a quarter beat, and one frame is 1/24 000 of a beat.
#[test]
fn frames_per_beat_converts_beats_and_frames_at_rate_times_sixty_over_tempo() {
    let fpb = Bpm::new(120.0)
        .unwrap()
        .to_frames_per_beat(SampleRate::new(48_000.0).unwrap())
        .expect("a finite count");
    assert_eq!(fpb.get(), 24_000.0);
    assert_eq!(fpb.to_frames(BeatDuration(-0.5)), -12_000.0);
    assert_eq!(fpb.to_beats(6_000.0), BeatDuration(0.25));
    assert_eq!(fpb.to_beats(1.0), BeatDuration(1.0 / 24_000.0));
}

/// A tempo so slow that 60 over it overflows has no finite count of frames per
/// beat: the clock does not move.
#[test]
fn the_slowest_tempo_has_no_frames_per_beat() {
    let rate = SampleRate::new(48_000.0).unwrap();
    assert_eq!(
        Bpm::new(f64::MIN_POSITIVE)
            .unwrap()
            .to_frames_per_beat(rate),
        None
    );
}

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

/// `BeatDuration::ZERO` is the span between a position and itself and the identity of addition.
#[test]
fn beat_duration_zero_is_the_span_between_a_beat_and_itself() {
    let at = Beat::new(3.25);
    assert_eq!(at - at, BeatDuration::ZERO);
    let span = BeatDuration::new(1.5);
    assert_eq!(span + BeatDuration::ZERO, span);
    assert_eq!(BeatDuration::ZERO.get().to_bits(), 0.0f64.to_bits());
}
