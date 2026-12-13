use super::*;

// The omission ledger. What is deliberately *absent* is as load-bearing as
// what is present: these must not compile, and are written here so a future
// contributor does not "helpfully" add them.
//
// - `SampleSpan - SampleSpan` — a difference of two spans can be negative,
//   which is outside the range. `checked_sub` refuses it and `saturating_sub`
//   floors it at zero.
// - `SampleSpan * f64`, `SampleSpan / f64`, `-SampleSpan` — a negative or NaN
//   factor leaves the range. `scaled` refuses it.
// - `SampleSpan * SampleSpan` — frames squared is not a quantity.
// - `SampleSpan + Samples`, `From<Samples> for SampleSpan` — the count is
//   exact only to 2^53 frames, and a bare `+` would add an integer count and a
//   fractional span unnamed. `SampleSpan::from_samples` is the one spelling.
// - `From<SampleSpan> for Samples` — the conversion has a rounding choice, so
//   it is `to_samples_floor` (an index) or `to_samples_ceil` (a buffer size).
// - `SamplePosition - SamplePosition -> SampleSpan` — the earlier minus the
//   later is negative, and an operator cannot refuse. `checked_span_since` returns
//   `None` for it. (`SamplePosition - SamplePosition` stays a `SamplePosition`.)
// - `From<f64> for SampleSpan` — a bare float must not become a span unnamed
//   at the call site. Build with `new` (or `clamped`, `from_seconds`);
//   `From<SampleSpan> for f64` is the range-checked shape's, beside `TryFrom`.
// - `SampleSpan - SampleSpan` — a difference of two spans can be negative,
//   which is outside the range. `checked_sub` refuses it and `saturating_sub`
//   floors it at zero.
// - `SampleSpan * f64`, `SampleSpan / f64`, `-SampleSpan` — a negative or NaN
//   factor leaves the range. `scaled` refuses it.
// - `SampleSpan * SampleSpan` — frames squared is not a quantity.
// - `SampleSpan + Samples`, `From<Samples> for SampleSpan` — the count is
//   exact only to 2^53 frames, and a bare `+` would add an integer count and a
//   fractional span unnamed. `SampleSpan::from_samples` is the one spelling.
// - `From<SampleSpan> for Samples` — the conversion has a rounding choice, so
//   it is `to_samples_floor` (an index) or `to_samples_ceil` (a buffer size).
// - `SamplePosition - SamplePosition -> SampleSpan` — the earlier minus the
//   later is negative, and an operator cannot refuse. `checked_span_since` returns
//   `None` for it. (`SamplePosition - SamplePosition` stays a `SamplePosition`.)
// - `From<f64> for SampleSpan` — a bare float must not become a span unnamed
//   at the call site. Build with `new` (or `clamped`, `from_seconds`);
//   `From<SampleSpan> for f64` is the range-checked shape's, beside `TryFrom`.

const QUANTUM: f64 = 1.0 / ReadPosition::COUNTS_PER_FRAME;

/// 48 kHz: one second is 48 000 frames, 10.5 ms is 504, and a time that is
/// not a whole number of frames keeps its fraction.
#[test]
fn seconds_round_trip_through_a_span_at_a_rate() {
    let rate = SampleRate::HZ_48000;
    assert_eq!(
        SampleSpan::from_seconds(Seconds::new(1.0), rate).map(SampleSpan::get),
        Some(48_000.0)
    );
    assert_eq!(
        SampleSpan::new(504.0).unwrap().to_seconds(rate),
        Seconds::new(0.0105)
    );
    let one_and_a_half = SampleSpan::from_seconds(Seconds::new(1.5 / 48_000.0), rate).unwrap();
    assert!((one_and_a_half.get() - 1.5).abs() < 1e-12);
    for secs in [0.0, 0.0105, 0.25, 2.0] {
        let back = SampleSpan::from_seconds(Seconds::new(secs), rate)
            .unwrap()
            .to_seconds(rate);
        assert!((back.get() - secs).abs() < 1e-12, "{secs}");
    }
    let rate = SampleRate::HZ_44100;
    assert_eq!(
        SampleSpan::new(44_100.0).unwrap().to_seconds(rate),
        Seconds::new(1.0)
    );
}

#[test]
fn a_negative_or_nan_time_is_no_span() {
    let rate = SampleRate::HZ_48000;
    assert_eq!(SampleSpan::from_seconds(Seconds::new(-0.001), rate), None);
    assert_eq!(SampleSpan::from_seconds(Seconds::new(f64::NAN), rate), None);
    assert_eq!(
        SampleSpan::from_seconds(Seconds::new(f64::INFINITY), rate),
        None
    );
}

#[test]
fn floor_and_ceil_land_on_the_frames_around_the_span() {
    let span = SampleSpan::new(504.25).unwrap();
    assert_eq!(span.to_samples_floor(), Samples::new(504));
    assert_eq!(span.to_samples_ceil(), Samples::new(505));
    assert_eq!(span.fract(), 0.25);

    // A whole span is its own floor and ceil, with no fraction.
    let whole = SampleSpan::new(504.0).unwrap();
    assert_eq!(whole.to_samples_floor(), Samples::new(504));
    assert_eq!(whole.to_samples_ceil(), Samples::new(504));
    assert_eq!(whole.fract(), 0.0);

    assert_eq!(SampleSpan::NEUTRAL.to_samples_ceil(), Samples::ZERO);
    // The largest span saturates rather than wrapping.
    assert_eq!(
        SampleSpan::new(f64::MAX).unwrap().to_samples_floor(),
        Samples::new(usize::MAX)
    );
    // Just under a frame: the ceiling is the frame, the floor none.
    let under = SampleSpan::new(1.0_f64.next_down()).unwrap();
    assert_eq!(under.to_samples_floor(), Samples::ZERO);
    assert_eq!(under.to_samples_ceil(), Samples::new(1));
    assert!(under.fract() < 1.0);
}

#[test]
fn a_count_is_a_span_of_that_many_frames() {
    assert_eq!(SampleSpan::from_samples(Samples::new(512)).get(), 512.0);
    assert_eq!(
        SampleSpan::from_samples(Samples::new(512)).to_samples_floor(),
        Samples::new(512)
    );
    assert_eq!(SampleSpan::from_samples(Samples::ZERO), SampleSpan::NEUTRAL);
}

#[test]
fn spans_add_and_scale_and_subtract_by_name() {
    let a = SampleSpan::new(100.5).unwrap();
    let b = SampleSpan::new(20.0).unwrap();
    assert_eq!(a + b, SampleSpan::new(120.5).unwrap());
    let mut c = a;
    c += b;
    assert_eq!(c, SampleSpan::new(120.5).unwrap());
    // The sum stays in range.
    assert_eq!(
        SampleSpan::new(f64::MAX).unwrap() + SampleSpan::new(f64::MAX).unwrap(),
        SampleSpan::new(f64::MAX).unwrap()
    );

    assert_eq!(a.checked_sub(b), Some(SampleSpan::new(80.5).unwrap()));
    assert_eq!(b.checked_sub(a), None);
    assert_eq!(a.saturating_sub(b), SampleSpan::new(80.5).unwrap());
    assert_eq!(b.saturating_sub(a), SampleSpan::NEUTRAL);

    assert_eq!(b.scaled(0.5), Some(SampleSpan::new(10.0).unwrap()));
    assert_eq!(b.scaled(0.0), Some(SampleSpan::NEUTRAL));
    assert_eq!(b.scaled(-1.0), None);
    // Nothing scaled by a negative factor is still nothing, with a positive zero.
    assert!(
        SampleSpan::NEUTRAL
            .scaled(-1.0)
            .unwrap()
            .get()
            .is_sign_positive()
    );
    assert_eq!(b.scaled(f64::NAN), None);
    assert_eq!(SampleSpan::new(f64::MAX).unwrap().scaled(2.0), None);

    assert_eq!(a / b, 5.025);
    assert!(b < a);
}

/// A position moved by a span is a position; the span between two positions is
/// the later minus the earlier, and the reverse is refused.
#[test]
fn a_span_and_a_position_form_an_affine_pair() {
    let write = SamplePosition::new(1_000.25);
    let delay = SampleSpan::new(504.5).unwrap();
    let read = write - delay;
    assert_eq!(read, SamplePosition::new(495.75));
    assert_eq!(read + delay, write);
    assert_eq!(write.checked_span_since(read), Some(delay));
    assert_eq!(read.checked_span_since(write), None);
    assert_eq!(write.checked_span_since(write), Some(SampleSpan::NEUTRAL));
    assert_eq!(SamplePosition::new(f64::NAN).checked_span_since(read), None);

    let mut cursor = SamplePosition::new(10.0);
    cursor += SampleSpan::new(2.5).unwrap();
    assert_eq!(cursor, SamplePosition::new(12.5));
    cursor -= SampleSpan::new(0.5).unwrap();
    assert_eq!(cursor, SamplePosition::new(12.0));
}

#[test]
fn a_negative_zero_duration_converts_to_a_positive_zero_span() {
    let none = SampleSpan::from_seconds(Seconds::new(-0.0), SampleRate::HZ_48000).unwrap();
    assert!(none.get().is_sign_positive());
}

#[test]
fn a_read_position_of_whole_frames_is_the_count_shifted_up_32_bits() {
    assert_eq!(
        ReadPosition::from_samples(Samples::ZERO),
        ReadPosition::ZERO
    );
    assert_eq!(
        ReadPosition::from_samples(Samples::new(1)).get(),
        1_u64 << 32
    );
    assert_eq!(
        ReadPosition::from_samples(Samples::new(1_920_000)).get(),
        1_920_000_u64 << 32
    );
    assert_eq!(
        ReadPosition::from_samples(Samples::new(1_920_000)).frames(),
        Samples::new(1_920_000)
    );
}

#[test]
fn a_read_position_saturates_at_two_to_the_32_frames() {
    let top = u32::MAX as usize;
    assert_eq!(
        ReadPosition::from_samples(Samples::new(top)).get(),
        u64::from(u32::MAX) << 32
    );
    assert_eq!(
        ReadPosition::from_samples(Samples::new(top + 1)),
        ReadPosition::MAX
    );
    assert_eq!(
        ReadPosition::from_seconds(Seconds::new(1e12), SampleRate::HZ_48000),
        ReadPosition::MAX
    );
}

#[test]
fn a_read_position_of_a_time_is_its_frames_to_the_quantum() {
    // 9.9 s at 192 kHz is 1 900 800 frames; 0.3 of a frame is 3/10 * 2^32 counts, rounded.
    let rate = SampleRate::HZ_192000;
    assert_eq!(
        ReadPosition::from_seconds(Seconds::new(9.9), rate).frames(),
        Samples::new(1_900_800)
    );
    let one_tenth = ReadPosition::from_seconds(Seconds::new(0.1 / 192_000.0), rate);
    assert!((one_tenth.get() as f64 * QUANTUM - 0.1).abs() <= QUANTUM);
    assert_eq!(
        ReadPosition::from_seconds(Seconds::new(0.25), SampleRate::HZ_48000).get(),
        12_000_u64 << 32
    );
}

#[test]
fn a_read_position_of_a_negative_or_nan_time_is_the_start() {
    for t in [-1.0, -1e-30, f64::NAN, f64::NEG_INFINITY] {
        assert_eq!(
            ReadPosition::from_seconds(Seconds::new(t), SampleRate::HZ_48000),
            ReadPosition::ZERO
        );
    }
    assert_eq!(
        ReadPosition::from_seconds(Seconds::new(f64::INFINITY), SampleRate::HZ_48000),
        ReadPosition::MAX
    );
}

#[test]
fn a_read_position_holds_a_count_a_float_would_round() {
    // 2^23 + 2^-32 frames: an f32 holds 2^23 + 1 at best. The position keeps every bit.
    let p = ReadPosition::new((1_u64 << 55) + 1);
    assert_eq!(p.frames(), Samples::new(1 << 23));
    assert_eq!(p.get() & 0xffff_ffff, 1);
}

#[test]
fn a_read_position_saturating_sub_stops_at_the_start() {
    let p = ReadPosition::new((5_u64 << 32) + 7);
    assert_eq!(p.saturating_sub(Samples::new(2)).get(), (3_u64 << 32) + 7);
    assert_eq!(p.saturating_sub(Samples::new(6)), ReadPosition::ZERO);
}

#[test]
fn a_dyadic_span_round_trips_through_a_read_position_exactly() {
    for x in [0.0, 0.5, 1.0, 3.25, 1_900_800.375, 2f64.powi(-32)] {
        let span = SampleSpan::new(x).unwrap();
        assert_eq!(ReadPosition::from_span(span).span(), span, "{x}");
    }
}

#[test]
fn a_span_past_the_range_is_the_last_position_and_a_negative_one_the_start() {
    assert_eq!(
        ReadPosition::from_span(SampleSpan::new(1e12).unwrap()),
        ReadPosition::MAX
    );
    assert_eq!(
        ReadPosition::from_span(SampleSpan::clamped(-5.0)),
        ReadPosition::ZERO
    );
}

/// **`advanced` moves by exact counts**: `n` steps of a fractional step land where
/// `n` single advances do, and the sum saturates at `MAX`.
#[test]
fn advanced_is_n_exact_steps_and_saturates() {
    let step = ReadPosition::new(3 << 30); // 0.75 frame
    let mut one_by_one = ReadPosition::ZERO;
    for _ in 0..1000 {
        one_by_one = one_by_one.saturating_add(step, Samples::new(1));
    }
    let at_once = ReadPosition::ZERO.saturating_add(step, Samples::new(1000));
    assert_eq!(at_once, one_by_one);
    assert_eq!(at_once.frames(), Samples::new(750));
    assert_eq!(
        ReadPosition::from_samples(Samples::new(10))
            .saturating_add(ReadPosition::ZERO, Samples::new(5)),
        ReadPosition::from_samples(Samples::new(10)),
        "a zero step stays put"
    );
    assert_eq!(
        ReadPosition::MAX.saturating_add(step, Samples::new(1)),
        ReadPosition::MAX
    );
    assert_eq!(
        ReadPosition::ZERO.saturating_add(ReadPosition::MAX, Samples::new(2)),
        ReadPosition::MAX
    );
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
    assert_eq!(entry.advanced_by(Samples::ZERO), entry);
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

/// The fraction word is the `2^-32` counts in the top 32 bits: `2^63` is half a frame, a whole
/// frame is zero, and the largest position is all ones above a zero low half.
#[test]
fn fraction_bits_is_the_fraction_of_a_frame_as_a_64_bit_binary_fraction() {
    let at = ReadPosition::new;
    assert_eq!(at((7_u64 << 32) | (1 << 31)).fraction_bits(), 1 << 63);
    assert_eq!(at(7_u64 << 32).fraction_bits(), 0);
    assert_eq!(at((7_u64 << 32) | 1).fraction_bits(), 1 << 32);
    assert_eq!(at((7_u64 << 32) | (1 << 30)).fraction_bits(), 1 << 62);
    assert_eq!(ReadPosition::MAX.fraction_bits(), u64::MAX << 32);
    assert!(ReadPosition::MAX.fraction_bits() < u64::MAX);
    assert_eq!(ReadPosition::MAX.frames(), Samples::new(u32::MAX as usize));
}

/// A dyadic offset moves exactly that many `2^-32` counts, including half a frame.
#[test]
fn an_offset_of_a_dyadic_frame_count_moves_exactly_that_many_counts() {
    let base = ReadPosition::new(1_000_u64 << 32);
    assert_eq!(
        base.saturating_add_frames(0.5).get(),
        (1_000_u64 << 32) + (1 << 31)
    );
    assert_eq!(
        base.saturating_add_frames(0.125).get(),
        (1_000_u64 << 32) + (1 << 29)
    );
    assert_eq!(
        base.saturating_add_frames(-0.093_75).get(),
        (1_000_u64 << 32) - 3 * (1 << 27)
    );
    assert_eq!(
        base.saturating_add_frames(2f64.powi(-32)).get(),
        (1_000_u64 << 32) + 1
    );
    assert_eq!(
        base.saturating_add_frames(-(2f64.powi(-32))).get(),
        (1_000_u64 << 32) - 1
    );
    let back = ReadPosition::new((10_u64 << 32) + 5);
    assert_eq!(
        back.saturating_add_frames(-2.5).get(),
        (7_u64 << 32) + (1 << 31) + 5
    );
}

/// An offset rounds to the nearest count, and a tie goes away from zero in both directions.
#[test]
fn an_offset_rounds_to_the_nearest_count_ties_away_from_zero() {
    let base = ReadPosition::new(1_000);
    assert_eq!(base.saturating_add_frames(0.4 * 2f64.powi(-32)), base);
    assert_eq!(
        base.saturating_add_frames(0.6 * 2f64.powi(-32)).get(),
        1_001
    );
    let half = 2f64.powi(-33);
    assert_eq!(base.saturating_add_frames(half).get(), 1_001);
    assert_eq!(base.saturating_add_frames(-half).get(), 999);
    assert_eq!(base.saturating_add_frames(-1.5 * 2f64.powi(-32)).get(), 998);
}

/// An offset stops at ZERO and at MAX; an infinity goes to the matching end; NaN moves nothing.
#[test]
fn an_offset_stops_at_the_ends_and_a_nan_moves_nothing() {
    let base = ReadPosition::new(5_u64 << 32);
    assert_eq!(base.saturating_add_frames(-6.0), ReadPosition::ZERO);
    assert_eq!(
        base.saturating_add_frames(f64::NEG_INFINITY),
        ReadPosition::ZERO
    );
    assert_eq!(
        base.saturating_add_frames(4.0e9).get(),
        base.get() + (4_000_000_000_u64 << 32)
    );
    assert_eq!(
        ReadPosition::MAX.saturating_add_frames(1.0),
        ReadPosition::MAX
    );
    assert_eq!(base.saturating_add_frames(f64::INFINITY), ReadPosition::MAX);
    assert_eq!(base.saturating_add_frames(1e30), ReadPosition::MAX);
    assert_eq!(
        ReadPosition::ZERO.saturating_add_frames(-1.0),
        ReadPosition::ZERO
    );
    let odd = ReadPosition::new(77);
    assert_eq!(odd.saturating_add_frames(f64::NAN), odd);
}

#[test]
fn a_negative_offset_moves_back_by_that_many_counts() {
    let base = ReadPosition::new((10_u64 << 32) + 5);
    assert_eq!(
        base.saturating_add_frames(-2.5).get(),
        (7_u64 << 32) + (1 << 31) + 5
    );
}
