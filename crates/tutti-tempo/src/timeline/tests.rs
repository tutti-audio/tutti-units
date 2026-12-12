use super::*;

const SR: SampleRate = SampleRate::new(48_000.0).unwrap();

/// One frame's span of beats is `tempo / (60 * rate)`: 120 BPM at 48 kHz is exactly 1/24 000
/// beat per frame, and 90 BPM at 48 kHz is 1/32 000.
#[test]
fn one_frames_beats_are_tempo_over_sixty_over_rate() {
    let one_frame = |bpm: f64| {
        Bpm::new(bpm)
            .unwrap()
            .to_frames_per_beat(SR)
            .unwrap()
            .to_beats(1.0)
    };
    assert_eq!(one_frame(120.0), BeatDuration::new(2.0 / 48_000.0));
    assert_eq!(one_frame(90.0), BeatDuration::new(1.5 / 48_000.0));
}

/// At 90 BPM / 48 kHz, frame 96 000 is beat 3 and
/// frame 32 000 is beat 1, to the bit, and they convert back.
#[test]
fn a_frame_on_a_beat_is_that_beat_exactly() {
    let seg = TimelineSegment::new(Frame::ZERO, Beat::new(0.0), Bpm::new(90.0).unwrap(), SR);
    assert_eq!(seg.beat_at(Frame::new(96_000)), Beat::new(3.0));
    // Every whole beat, where the step `tempo / 60 / rate` rounded and
    // scaled misses some.
    let fast = TimelineSegment::new(Frame::ZERO, Beat::new(0.0), Bpm::new(140.0).unwrap(), SR);
    for k in 1..=2_000u64 {
        let frame = k * 60 * 48_000;
        if frame % 140 == 0 {
            assert_eq!(
                fast.beat_at(Frame::new(frame / 140)),
                Beat::new(k as f64),
                "beat {k}"
            );
        }
    }
    assert_eq!(seg.beat_at(Frame::new(32_000)), Beat::new(1.0));
    assert_eq!(seg.frame_of(Beat::new(3.0)), Some(Frame::new(96_000)));
    assert_eq!(seg.frame_of(Beat::new(1.0)), Some(Frame::new(32_000)));
    // From a later origin, the same frames by their distance.
    let later = TimelineSegment::new(
        Frame::new(1_000),
        Beat::new(0.5),
        Bpm::new(90.0).unwrap(),
        SR,
    );
    assert_eq!(later.beat_at(Frame::new(1_000 + 80_000)), Beat::new(3.0));
}

/// A beat a hair past a frame lands on it; one more than the tolerance
/// past lands on the next; a hair before lands on it too.
#[test]
fn a_beat_lands_on_the_first_frame_at_or_after_it() {
    let seg = TimelineSegment::new(Frame::ZERO, Beat::new(0.0), Bpm::new(90.0).unwrap(), SR);
    let ulp_past = Beat::new(f64::from_bits(1.0f64.to_bits() + 1));
    let ulp_before = Beat::new(f64::from_bits(1.0f64.to_bits() - 1));
    assert_eq!(seg.frame_of(ulp_past), Some(Frame::new(32_000)));
    assert_eq!(seg.frame_of(ulp_before), Some(Frame::new(32_000)));
    // A tenth of a frame past is the next frame.
    let tenth = Beat::new(1.0 + 0.1 / 32_000.0);
    assert_eq!(seg.frame_of(tenth), Some(Frame::new(32_001)));
    assert_eq!(first_frame_at_or_after(0.0), 0);
    assert_eq!(first_frame_at_or_after(1e-7), 0);
    assert_eq!(first_frame_at_or_after(2e-6), 1);
    assert_eq!(first_frame_at_or_after(-0.5), 0);
    assert_eq!(first_frame_at_or_after(-1.0), -1);
}

/// Tiled blocks place every beat in exactly one of them, including beats
/// between a block's last frame and its end.
#[test]
fn tiled_blocks_place_every_beat_once() {
    let fpb = 32_000.0;
    for &frames in &[0.0, 0.3, 63.0, 63.5, 63.9999999, 64.0, 64.0000001, 100.25] {
        let beat = Beat::new(frames / fpb);
        let mut hits = 0;
        for block in 0..4u64 {
            let start = block * 64;
            let seg = TimelineSegment::new(
                Frame::ZERO,
                TimelineSegment::new(Frame::ZERO, Beat::new(0.0), Bpm::new(90.0).unwrap(), SR)
                    .beat_at(Frame::new(start)),
                Bpm::new(90.0).unwrap(),
                SR,
            );
            if let Some(f) = seg.frame_of(beat)
                && f.get() < 64
            {
                hits += 1;
            }
            // `frame_of` from a later block's origin is `None` (before
            // its frame zero) for an earlier beat: never counted twice.
        }
        assert_eq!(hits, 1, "beat at {frames} frames");
    }
}

/// The slowest tempo a `Bpm` holds is infinitely many frames a beat (a
/// zero tempo cannot be built).
#[test]
fn a_segment_that_does_not_move_places_nothing() {
    let seg = TimelineSegment::new(
        Frame::ZERO,
        Beat::new(1.0),
        Bpm::new(f64::MIN_POSITIVE).unwrap(),
        SR,
    );
    assert_eq!(seg.frame_of(Beat::new(2.0)), None);
    assert!(!seg.reached_by(Frame::new(10), Beat::new(0.5)));
    assert_eq!(seg.beat_at(Frame::new(1_000)), Beat::new(1.0));
}

#[test]
fn reached_by_is_the_frame_rule() {
    let seg = TimelineSegment::new(Frame::new(100), Beat::new(3.0), Bpm::new(90.0).unwrap(), SR);
    // Behind the origin: reached.
    assert!(seg.reached_by(Frame::new(100), Beat::new(2.5)));
    // On it, and an ulp past it: reached.
    assert!(seg.reached_by(Frame::new(100), Beat::new(3.0)));
    assert!(seg.reached_by(
        Frame::new(100),
        Beat::new(f64::from_bits(3.0f64.to_bits() + 1))
    ));
    // A frame on: not yet at the origin, reached a frame later.
    let next = Beat::new(3.0 + 1.0 / 32_000.0);
    assert!(!seg.reached_by(Frame::new(100), next));
    assert!(seg.reached_by(Frame::new(101), next));
}
