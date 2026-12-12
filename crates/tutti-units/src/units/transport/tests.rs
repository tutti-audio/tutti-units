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
fn sample_position_advances_by_a_frame_count_without_losing_the_fraction() {
    // The named replacement for the forbidden `SamplePosition + Samples`.
    // Exactness is the whole point: an interpolating reader sits between two
    // integer indices, and advancing must not quietly seat it on one.
    let entry = SamplePosition(1000.5);
    assert_eq!(
        entry.advanced_by(Samples::new(8192)),
        SamplePosition(9192.5)
    );
    assert_eq!(entry.advanced_by(Samples::new(0)), entry);
}

#[test]
fn sample_position_to_samples_names_its_rounding() {
    // The distinction that makes these two methods rather than one: a
    // preload window ending mid-frame must load THAT frame, so a window
    // sized by `floor` under-loads and the reader interpolates against data
    // it does not have.
    let mid_frame = SamplePosition(9192.5);
    assert_eq!(mid_frame.to_samples_floor(), Samples::new(9192));
    assert_eq!(mid_frame.to_samples_ceil(), Samples::new(9193));

    // Exact positions agree — the rounding only bites on the fraction.
    let exact = SamplePosition(9192.0);
    assert_eq!(exact.to_samples_floor(), exact.to_samples_ceil());

    // Ordering holds for every input, which is the invariant a caller
    // reasons with when it picks one.
    for raw in [0.0, 0.25, 1.0, 1.75, 48_000.5, 1e9 + 0.5] {
        let p = SamplePosition(raw);
        assert!(p.to_samples_ceil() >= p.to_samples_floor(), "{raw}");
    }
}

#[test]
fn sample_position_to_samples_collapses_nonsense_to_zero() {
    // Matches `Seconds::to_samples`'s convention rather than inventing a
    // second one: a negative or non-finite position has no frames behind it.
    assert_eq!(SamplePosition(-1.0).to_samples_floor(), Samples::ZERO);
    assert_eq!(SamplePosition(-1.0).to_samples_ceil(), Samples::ZERO);
    assert_eq!(SamplePosition(f64::NAN).to_samples_floor(), Samples::ZERO);
    assert_eq!(SamplePosition(f64::NAN).to_samples_ceil(), Samples::ZERO);
}

#[test]
fn sample_position_survives_a_long_file() {
    // The reason `SamplePosition` is f64: f32 holds integers exactly only to
    // 2^24, ~5.8 minutes at 48k. A loop point in an hour-long file must not
    // snap, and neither must a preload window computed against one.
    let hour_in = SamplePosition(48_000.0 * 3600.0);
    assert_eq!(
        hour_in.advanced_by(Samples::new(8192)).to_samples_floor(),
        Samples::new(172_800_000 + 8192)
    );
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
