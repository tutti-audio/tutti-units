//! One definition of "positive": a finite value from `f64::MIN_POSITIVE` (the smallest normal
//! `f64`) up to `f64::MAX`. A subnormal is refused everywhere, because its reciprocal overflows.

use tutti_units::{Bpm, FramesPerBeat, FrequencyRatio, PositiveHz, Q, SampleRate, Speed};

/// The smallest normal is the first positive value and a subnormal is no value, for every type.
#[test]
fn every_positive_type_starts_at_the_smallest_normal_f64() {
    let subnormal = f64::from_bits(1);
    assert_eq!(SampleRate::new(subnormal), None);
    assert_eq!(Bpm::new(subnormal), None);
    assert_eq!(Speed::new(subnormal), None);
    assert_eq!(FrequencyRatio::new(subnormal), None);
    assert_eq!(FramesPerBeat::new(subnormal), None);
    assert_eq!(PositiveHz::new(subnormal), None);
    assert_eq!(Q::new(subnormal), None);

    let smallest = f64::MIN_POSITIVE;
    assert_eq!(SampleRate::new(smallest), Some(SampleRate::MIN));
    assert_eq!(Bpm::new(smallest), Some(Bpm::MIN));
    assert_eq!(Speed::new(smallest), Some(Speed::MIN));
    assert_eq!(FrequencyRatio::new(smallest), Some(FrequencyRatio::MIN));
    assert_eq!(FramesPerBeat::new(smallest), Some(FramesPerBeat::MIN));
    assert_eq!(PositiveHz::new(smallest), Some(PositiveHz::MIN));
    assert_eq!(Q::new(smallest), Some(Q::MIN));
}
