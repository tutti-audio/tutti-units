use super::*;

const SR: SampleRate = SampleRate::new(48_000.0).unwrap();

/// At 90 BPM / 48 kHz, 1 500 chunks of 64 frames
/// is beat 3 and 500 is beat 1, exactly, where an accumulated playhead
/// reads 2.999999999999891 and 1.0000000000000007.
#[test]
fn chunked_frames_land_on_the_beat_exactly() {
    let mut c = FrameClock::new(Beat::new(0.0), Bpm::new(90.0).unwrap(), SR);
    for _ in 0..500 {
        c.advance(Samples::new(64), None);
    }
    assert_eq!(c.beat(), Beat::new(1.0));
    for _ in 500..1_500 {
        c.advance(Samples::new(64), None);
    }
    assert_eq!(c.beat(), Beat::new(3.0));
}

/// Frame by frame and a block at a time land on the same bits, through
/// loop wraps (including a loop shorter than a block), a tempo change
/// and a seek.
#[test]
fn a_frame_at_a_time_is_a_block_at_a_time() {
    let loops = [
        None,
        LoopRange::new(Beat::new(0.25), Beat::new(1.0)),
        LoopRange::new(Beat::new(0.5), Beat::new(0.5007)),
        LoopRange::new(Beat::new(1.0 / 3.0), Beat::new(2.0 / 3.0)),
    ];
    for tempo in [90.0, 97.0, 120.0, 133.3] {
        for looping in loops {
            let mut one = FrameClock::new(Beat::new(0.1), Bpm::new(tempo).unwrap(), SR);
            let mut block = one;
            let sizes: [usize; 6] = [64, 300, 1, 1024, 77, 512];
            for (i, n) in sizes.iter().cycle().take(60).enumerate() {
                if i == 20 {
                    one.set_tempo(Bpm::new(tempo * 1.5).unwrap());
                    block.set_tempo(Bpm::new(tempo * 1.5).unwrap());
                }
                if i == 40 {
                    one.seek(Beat::new(0.3));
                    block.seek(Beat::new(0.3));
                }
                for _ in 0..*n {
                    one.advance(Samples::new(1), looping);
                }
                block.advance(Samples::new(*n), looping);
                assert_eq!(
                    one.beat().get().to_bits(),
                    block.beat().get().to_bits(),
                    "tempo {tempo}, loop {looping:?}, block {i}"
                );
                assert_eq!(one, block, "tempo {tempo}, loop {looping:?}, block {i}");
            }
        }
    }
}

/// A loop wraps on the first frame that reaches its end, to the start
/// exactly when the end is on a frame, and a loop armed behind the
/// playhead does not wrap.
#[test]
fn a_loop_wraps_on_its_frame() {
    // 4 beats at 90 BPM is 128 000 frames.
    let four = LoopRange::new(Beat::new(0.0), Beat::new(4.0));
    let mut c = FrameClock::new(Beat::new(0.0), Bpm::new(90.0).unwrap(), SR);
    c.advance(Samples::new(127_999), four);
    assert!(c.beat() < Beat::new(4.0));
    c.advance(Samples::new(1), four);
    assert_eq!(
        c.beat(),
        Beat::new(0.0),
        "on the loop's end frame: the start"
    );
    c.advance(Samples::new(96_000), four);
    assert_eq!(c.beat(), Beat::new(3.0), "the second pass is as exact");

    let behind = LoopRange::new(Beat::new(1.0), Beat::new(2.0));
    let mut c = FrameClock::new(Beat::new(3.0), Bpm::new(90.0).unwrap(), SR);
    c.advance(Samples::new(32_000), behind);
    assert_eq!(c.beat(), Beat::new(4.0), "armed behind: plays on");
}

/// `advance_to_wrap` stops on each wrap and reports the frames it rolled,
/// and rolls the rest when no wrap falls in them; its stops add up to
/// `advance`, bit for bit. 4 beats at 90 BPM is 128 000 frames; a loop
/// of a third of a frame wraps on every frame.
#[test]
fn advance_to_wrap_stops_on_each_wrap() {
    let four = LoopRange::new(Beat::new(0.0), Beat::new(4.0));
    let mut c = FrameClock::new(Beat::new(0.0), Bpm::new(90.0).unwrap(), SR);
    assert_eq!(
        c.advance_to_wrap(Samples::new(200_000), four),
        Some(Samples::new(128_000))
    );
    assert_eq!(
        c.beat(),
        Beat::new(0.0),
        "on the wrap's frame, at the start"
    );
    assert_eq!(c.advance_to_wrap(Samples::new(96_000), four), None);
    assert_eq!(c.beat(), Beat::new(3.0), "no wrap: every frame rolled");

    // A third of a frame at 90 BPM and 48 kHz.
    let tiny = LoopRange::new(Beat::new(1.0), Beat::new(1.0 + 1.0 / 96_000.0));
    let mut walked = FrameClock::new(Beat::new(1.0), Bpm::new(90.0).unwrap(), SR);
    let mut whole = walked;
    let mut stops = 0;
    let mut left = 64;
    while let Some(rolled) = walked.advance_to_wrap(Samples::new(left), tiny) {
        assert_eq!(rolled, Samples::new(1), "a wrap a frame");
        left -= rolled.get();
        stops += 1;
    }
    assert_eq!(stops, 64);
    whole.advance(Samples::new(64), tiny);
    assert_eq!(walked.beat(), whole.beat());
}

/// A wrap on the first frame after a block ends that block's roll: 4 beats
/// at 90 BPM is 128 000 frames, so a block of exactly that stops on the wrap
/// at the wrapped beat, and the next block has no wrap of its own.
#[test]
fn a_wrap_on_the_block_edge_ends_the_roll_and_leaves_none_for_the_next() {
    let four = LoopRange::new(Beat::new(0.0), Beat::new(4.0));
    let mut c = FrameClock::new(Beat::new(0.0), Bpm::new(90.0).unwrap(), SR);
    assert_eq!(
        c.advance_to_wrap(Samples::new(128_000), four),
        Some(Samples::new(128_000))
    );
    assert_eq!(c.beat(), Beat::new(0.0));
    assert_eq!(c.advance_to_wrap(Samples::new(512), four), None);

    let mut c = FrameClock::new(Beat::new(0.0), Bpm::new(90.0).unwrap(), SR);
    assert_eq!(c.advance_to_wrap(Samples::new(127_999), four), None);
}

/// After N blocks at any tempo and rate, the beat equals the closed form
/// `origin + frames × tempo / (60 × rate)` to the bit: correctly rounded
/// `*`, `/` and `+`, no libm, so the same on every target.
#[test]
fn a_long_run_is_the_closed_form() {
    // A small deterministic generator: no dependency, same on every run.
    let mut seed = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let (runs, blocks) = (50, 2_000);
    for _ in 0..runs {
        let tempo = 40.0 + (next() % 20_000) as f64 / 100.0;
        let rate =
            [22_050.0, 44_100.0, 48_000.0, 88_200.0, 96_000.0, 192_000.0][(next() % 6) as usize];
        let start = (next() % 1_000) as f64 / 7.0;
        let mut c = FrameClock::new(
            Beat::new(start),
            Bpm::new(tempo).unwrap(),
            SampleRate::new(rate).unwrap(),
        );
        let mut frames = 0u64;
        for _ in 0..blocks {
            let n = 1 + (next() % 1_024) as usize;
            c.advance(Samples::new(n), None);
            frames += n as u64;
        }
        let closed = start + (frames as f64 * tempo) / (60.0 * rate);
        assert_eq!(
            c.beat().get().to_bits(),
            closed.to_bits(),
            "{tempo} BPM at {rate} Hz from {start}, {frames} frames"
        );
    }
}

/// The wrap frame is the first frame whose beat reaches the end, exactly:
/// the frame before it is short of the end, whatever rounding the
/// estimate `ceil((end - beat) × frames_per_beat)` suffers.
#[test]
fn the_wrap_frame_is_the_first_to_reach_the_end() {
    let mut seed = 0x1234_5678_9abc_def1u64;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    for _ in 0..200_000 {
        let tempo = 40.0 + (next() % 20_000) as f64 / 100.0;
        let rate = [44_100.0, 48_000.0, 96_000.0][(next() % 3) as usize];
        let origin = (next() % 4_096) as f64 / 64.0;
        let mut c = FrameClock::new(
            Beat::new(origin),
            Bpm::new(tempo).unwrap(),
            SampleRate::new(rate).unwrap(),
        );
        c.advance(Samples::new((next() % 10_000) as usize), None);
        // An end that is itself a frame's beat on this segment, nudged by
        // up to an ulp: the case the estimate's rounding gets wrong.
        let k = 1 + next() % 100_000;
        let on = c.segment.beat_at(c.at + Samples::new(k as usize)).get();
        let end = Beat::new(f64::from_bits(
            (on.to_bits() as i64 + (next() % 3) as i64 - 1) as u64,
        ));
        if end <= c.beat() {
            continue;
        }
        let f = c
            .wrap_frame(end, Frame::new(u64::MAX))
            .expect("a rolling clock reaches it");
        assert!(c.segment.beat_at(f) >= end, "{tempo} {rate}: {f} short");
        assert!(
            f == c.at + Samples::new(1) || c.segment.beat_at(Frame::new(f.get() - 1)) < end,
            "{tempo} BPM at {rate} Hz: frame {f} is not the first to reach {end:?}"
        );
    }
}

/// A snapshot's origin rebuilds the clock it came from.
#[test]
fn a_snapshot_continues_the_clock() {
    let mut c = FrameClock::new(Beat::new(0.0), Bpm::new(97.0).unwrap(), SR);
    c.advance(Samples::new(10_000), None);
    c.set_tempo(Bpm::new(133.0).unwrap());
    c.advance(Samples::new(5_555), None);
    let mut again = FrameClock::from_origin(c.origin(), c.tempo());
    assert_eq!(again.beat(), c.beat());
    again.advance(Samples::new(777), None);
    c.advance(Samples::new(777), None);
    assert_eq!(again.beat().get().to_bits(), c.beat().get().to_bits());
}

/// The generation moves on at every discontinuity a reader cannot see
/// in the beat — a seek to the beat already there, a loop wrap that
/// lands on the beat it left — and at each other kind, and never while
/// the clock only rolls or is told what it already runs at.
#[test]
fn every_discontinuity_and_nothing_else_moves_the_generation() {
    let mut c = FrameClock::new(Beat::new(2.0), Bpm::new(120.0).unwrap(), SR);
    let g = |c: &FrameClock| c.generation();
    assert_eq!(g(&c), 0);
    c.advance(Samples::new(4_800), None);
    c.set_tempo(Bpm::new(120.0).unwrap());
    c.set_sample_rate(SR);
    assert_eq!(g(&c), 0, "rolling, and unchanged settings, are one line");

    let at = c.beat();
    c.seek(at);
    assert_eq!(c.beat(), at, "the same beat...");
    assert_eq!(g(&c), 1, "...on a new segment");

    c.set_tempo(Bpm::new(90.0).unwrap());
    assert_eq!(g(&c), 2);
    c.set_sample_rate(SampleRate::new(44_100.0).unwrap());
    assert_eq!(g(&c), 3);
    c.mark_play_start();
    assert_eq!(g(&c), 4);

    // A loop one beat long, rolled exactly one beat: it wraps and lands
    // on the beat it left.
    let mut l = FrameClock::new(Beat::new(4.0), Bpm::new(120.0).unwrap(), SR);
    let one_beat = Samples::new(24_000);
    l.advance(one_beat, LoopRange::new(Beat::new(4.0), Beat::new(5.0)));
    assert_eq!(l.beat(), Beat::new(4.0), "the wrap lands where it left");
    assert_eq!(l.generation(), 1, "but it jumped");
}
