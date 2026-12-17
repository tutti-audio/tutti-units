//! The counts and the float quantities in an atomic word: a counter keeps each tally and a
//! gauge keeps each quantity's bits, a range-checked quantity included.

use tutti_rt_metrics::{Count, counter, gauge};
use tutti_units::{
    Beat, Blocks, Bpm, Calls, Chunks, ClippedSamples, Db, Hz, Losses, Messages, Pan, PlaybackRate,
    Recoveries, Resyncs, SampleRate, Samples, Seconds,
};

/// A counter adds each count's tally and reads it back as the count's own type.
#[test]
fn a_counter_reads_back_the_count_it_was_given() {
    let (mut writer, reader) = counter::<Blocks>();
    writer.add(Blocks::new(3));
    writer.add(Blocks::new(4));
    assert_eq!(reader.get(), Blocks::new(7));

    let (mut writer, reader) = counter::<Samples>();
    writer.add(Samples::new(512));
    writer.add(Samples::new(256));
    assert_eq!(reader.get(), Samples::new(768));
}

/// Each count is one tally: its word is its number.
#[test]
fn a_count_is_one_tally_holding_its_number() {
    assert_eq!(Blocks::new(5).to_words(), [5]);
    assert_eq!(Calls::new(6).to_words(), [6]);
    assert_eq!(Chunks::new(7).to_words(), [7]);
    assert_eq!(Messages::new(8).to_words(), [8]);
    assert_eq!(ClippedSamples::new(12).to_words(), [12]);
    assert_eq!(Recoveries::new(9).to_words(), [9]);
    assert_eq!(Resyncs::new(10).to_words(), [10]);
    assert_eq!(Samples::new(11).to_words(), [11]);
    assert_eq!(Calls::from_words([6]), Calls::new(6));
    assert_eq!(Resyncs::from_words([10]), Resyncs::new(10));
    assert_eq!(Samples::from_words([11]), Samples::new(11));
}

/// `Losses` is four tallies, in field order, each saturating on its own in a counter.
#[test]
fn losses_are_four_tallies_in_field_order() {
    let losses = Losses::lost(1) + Losses::evicted(2) + Losses::refused(3) + Losses::late(4);
    assert_eq!(losses.to_words(), [1, 2, 3, 4]);
    assert_eq!(Losses::from_words([1, 2, 3, 4]), losses);

    let (mut writer, reader) = counter::<Losses>();
    writer.add(Losses::refused(u64::MAX));
    writer.add(Losses::refused(1));
    writer.add(Losses::late(2));
    let read = reader.get();
    assert_eq!((read.refused, read.late, read.lost), (u64::MAX, 2, 0));
}

/// A float quantity is its raw's bits, so a gauge reads back exactly what was written, a NaN
/// payload included.
#[test]
fn a_float_quantity_is_its_raw_bits() {
    let (mut writer, level) = gauge(Db::UNITY);
    writer.set(Db::new(-18.5));
    assert_eq!(level.get(), Db::new(-18.5));

    let (mut writer, hertz) = gauge(Hz::new(0.0));
    writer.set(Hz::new(440.0));
    assert_eq!(hertz.get().get().to_bits(), 440.0_f64.to_bits());

    let payload = f64::from_bits(0x7ff8_0000_0000_beef);
    let (mut writer, seconds) = gauge(Seconds::new(0.0));
    writer.set(Seconds::new(payload));
    assert_eq!(seconds.get().get().to_bits(), payload.to_bits());

    let (mut writer, beat) = gauge(Beat::new(2.5));
    writer.set(Beat::new(-4.0));
    assert_eq!(beat.get(), Beat::new(-4.0));
}

/// A range-checked quantity goes through a gauge as the value it was built with, and what
/// the gauge reads is a value its writer stored, so it is in range.
#[test]
fn a_range_checked_quantity_round_trips_through_a_gauge() {
    let (mut writer, pan) = gauge(Pan::new(0.0).unwrap());
    writer.set(Pan::new(0.5).unwrap());
    assert_eq!(pan.get(), Pan::new(0.5).unwrap());

    let (mut writer, rate) = gauge(SampleRate::HZ_48000);
    writer.set(SampleRate::new(44_100.0).unwrap());
    assert_eq!(rate.get(), SampleRate::new(44_100.0).unwrap());

    let (mut writer, tempo) = gauge(Bpm::new(120.0).unwrap());
    writer.set(Bpm::new(90.0).unwrap());
    assert_eq!(tempo.get(), Bpm::new(90.0).unwrap());

    let (mut writer, speed) = gauge(PlaybackRate::new(1.0).unwrap());
    writer.set(PlaybackRate::new(0.5).unwrap());
    assert_eq!(speed.get(), PlaybackRate::new(0.5).unwrap());
}
