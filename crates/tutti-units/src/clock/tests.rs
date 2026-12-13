use super::*;

/// **A frame or a beat is the time it names**: `Frame::new(n)` is `At::Frame`
/// and `Beat::new(b)` is `At::Beat`. (`At` has no `Moment` variant: a moment
/// carries its own rate and is a `Stamp::Moment`.)
#[test]
fn a_frame_or_a_beat_is_an_at() {
    assert_eq!(At::from(Frame::new(48_000)), At::Frame(Frame::new(48_000)));
    assert_eq!(At::from(Beat::new(2.5)), At::Beat(Beat::new(2.5)));
}

/// **A frame is its count over the rate**: 24 000 frames at 48 kHz is half a second.
#[test]
fn a_frame_is_the_time_its_count_names() {
    let rate = crate::SampleRate::HZ_48000;
    assert_eq!(Frame::new(24_000).to_seconds(rate).get(), 0.5);
    assert_eq!(Frame::ZERO.to_seconds(rate).get(), 0.0);
}

/// Advancing adds the count, and saturates instead of wrapping.
#[test]
fn advancing_adds_and_saturates() {
    assert_eq!(Frame::new(100) + Samples::new(28), Frame::new(128));
    let mut f = Frame::new(u64::MAX - 1);
    f += Samples::new(5);
    assert_eq!(f, Frame::new(u64::MAX));
}

/// `since` is a checked distance: a later frame is not "some frames ago".
#[test]
fn since_is_checked() {
    assert_eq!(
        Frame::new(600).checked_samples_since(Frame::new(88)),
        Some(Samples::new(512))
    );
    assert_eq!(
        Frame::new(88).checked_samples_since(Frame::new(88)),
        Some(Samples::ZERO)
    );
    assert_eq!(Frame::new(88).checked_samples_since(Frame::new(600)), None);
}

#[test]
fn the_gap_to_a_target_is_the_target_saturating_sub_self() {
    assert_eq!(Samples(512).saturating_sub(Samples(100)), Samples(412));
    assert_eq!(Samples(512).saturating_sub(Samples(512)), Samples(0));
}

#[test]
fn the_gap_to_a_target_saturates_when_already_late() {
    // A signal arriving later than the target needs no delay.
    assert_eq!(Samples(512).saturating_sub(Samples(900)), Samples(0));
}

#[test]
fn frames_convert_to_a_span_and_back() {
    use crate::{SampleRate, Seconds};
    let rate = SampleRate::HZ_48000;
    assert_eq!(Samples(48_000).to_seconds(rate), Seconds::new(1.0));
    assert_eq!(Samples(0).to_seconds(rate), Seconds::ZERO);
    // Round-trips through the forward direction it is the inverse of.
    assert_eq!(Seconds::new(2.5).to_samples(rate), Samples(120_000));
    assert_eq!(Samples(120_000).to_seconds(rate), Seconds::new(2.5));
}

/// A long frame count keeps its frame through `Seconds` and back.
///
/// `2^24 + 1` frames is past `f32`'s exact-integer range, and an hour
/// plus one frame is past where an `f32` second could tell neighbouring
/// frames apart; both come back as the same count.
#[test]
fn a_long_frame_count_round_trips_through_seconds() {
    use crate::SampleRate;
    let rate = SampleRate::HZ_48000;
    for frames in [Samples((1 << 24) + 1), Samples(48_000 * 3600 + 1)] {
        assert_eq!(frames.to_seconds(rate).to_samples(rate), frames);
    }
}

#[test]
fn add_saturates_rather_than_wrapping() {
    assert_eq!(Samples(480) + Samples(32), Samples(512));
    // The overflow path clamps instead of wrapping to a tiny count — a
    // wrapped length would size a buffer at near-zero and read past it.
    assert_eq!(Samples(usize::MAX) + Samples(1), Samples(usize::MAX));

    let mut acc = Samples(100);
    acc += Samples(28);
    assert_eq!(acc, Samples(128));
}

#[test]
fn saturating_sub_is_the_gap_in_either_direction() {
    let buffer = Samples(512);
    assert_eq!(buffer.saturating_sub(Samples(100)), Samples(412));
    assert_eq!(buffer.saturating_sub(Samples(100)), Samples(412));

    // Both saturate rather than wrap, in their own direction.
    assert_eq!(buffer.saturating_sub(Samples(900)), Samples::ZERO);
    assert_eq!(buffer.saturating_sub(Samples(900)), Samples::ZERO);
}

#[test]
fn checked_sub_reports_underflow_instead_of_absorbing_it() {
    assert_eq!(Samples(512).checked_sub(Samples(100)), Some(Samples(412)));
    assert_eq!(Samples(100).checked_sub(Samples(512)), None);
}

#[test]
fn ratio_counts_the_overlap_factor() {
    // window / hop — dimensionless, which is why it yields a bare number.
    assert_eq!(Samples(1024) / Samples(256), 4);
    assert_eq!(Samples(512) * 2, Samples(1024));
    assert_eq!(Samples(1024) / 2, Samples(512));
}

#[test]
fn rem_wraps_a_ring_position() {
    let capacity = Samples(512);
    assert_eq!(Samples(600) % capacity, Samples(88));
    assert_eq!(Samples(512) % capacity, Samples::ZERO);
}

#[test]
fn counts_order_and_round_trip() {
    assert!(Samples(100) < Samples(512));
    assert_eq!(
        [Samples(3), Samples(9), Samples(1)].iter().max(),
        Some(&Samples(9))
    );
    assert_eq!(Samples::new(2).get(), 2);
    assert_eq!(Samples::new(1), Samples(1));
}
