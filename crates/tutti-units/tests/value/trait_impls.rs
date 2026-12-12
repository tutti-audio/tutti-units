//! The trait impls a unit family carries: `Sum`, the assign forms, `Neg`, `Product`, `Default`
//! and a latency's `Display`. Each oracle is arithmetic, not another implementation.

use tutti_units::{
    Amplitude, ArcDegrees, Cents, Db, Gain, Hz, Latency, Metres, Radians, SampleSpan, Samples,
    Seconds, Semitones, TimecodeFrames,
};

/// A sum of several is their total, and a sum of none is zero.
#[test]
fn additive_units_sum_from_zero() {
    let times = [Seconds::new(0.25), Seconds::new(0.5), Seconds::new(1.0)];
    assert_eq!(times.into_iter().sum::<Seconds>(), Seconds::new(1.75));
    assert_eq!(
        core::iter::empty::<Seconds>().sum::<Seconds>(),
        Seconds::ZERO
    );
    assert_eq!(
        [Db::new(-6.0), Db::new(-3.0)].into_iter().sum::<Db>(),
        Db::new(-9.0)
    );
    assert_eq!(
        [Hz::new(100.0), Hz::new(20.0)].into_iter().sum::<Hz>(),
        Hz::new(120.0)
    );
    assert_eq!(
        [Cents::new(100.0), Cents::new(50.0)]
            .into_iter()
            .sum::<Cents>(),
        Cents::new(150.0)
    );
    assert_eq!(
        [Semitones::new(7.0), Semitones::new(5.0)]
            .into_iter()
            .sum::<Semitones>(),
        Semitones::new(12.0)
    );
    assert_eq!(
        [Gain::new(0.5), Gain::new(-0.25)].into_iter().sum::<Gain>(),
        Gain::new(0.25)
    );
    assert_eq!(
        [TimecodeFrames::new(24.0), TimecodeFrames::new(6.0)]
            .into_iter()
            .sum::<TimecodeFrames>(),
        TimecodeFrames::new(30.0)
    );
    assert_eq!(
        [ArcDegrees::new(90.0), ArcDegrees::new(45.0)]
            .into_iter()
            .sum::<ArcDegrees>(),
        ArcDegrees::new(135.0)
    );
    assert_eq!(
        [Radians::new(1.0), Radians::new(2.0)]
            .into_iter()
            .sum::<Radians>(),
        Radians::new(3.0)
    );
    assert_eq!(
        [
            SampleSpan::new(10.5).unwrap(),
            SampleSpan::new(0.5).unwrap()
        ]
        .into_iter()
        .sum::<SampleSpan>(),
        SampleSpan::new(11.0).unwrap()
    );
    assert_eq!(
        [Metres::new(2.0).unwrap(), Metres::new(3.0).unwrap()]
            .into_iter()
            .sum::<Metres>(),
        Metres::new(5.0).unwrap()
    );
}

/// A latency adds in place and sums as the saturating `Samples` do, and prints as the bare frame
/// count the other units print.
#[test]
fn latency_adds_in_place_sums_and_prints_its_count() {
    let mut total = Latency::new(Samples::new(64));
    total += Latency::new(Samples::new(128));
    assert_eq!(total, Latency::new(Samples::new(192)));
    assert_eq!(
        [Latency::new(Samples::new(1)), Latency::new(Samples::new(2))]
            .into_iter()
            .sum::<Latency>(),
        Latency::new(Samples::new(3))
    );
    assert_eq!(
        [
            Latency::new(Samples::new(usize::MAX)),
            Latency::new(Samples::new(1))
        ]
        .into_iter()
        .sum::<Latency>(),
        Latency::new(Samples::new(usize::MAX))
    );
    assert_eq!(Latency::new(Samples::new(128)).to_string(), "128");
}

/// The assign forms of a count's `*`, `/` and `%` are those operators in place.
#[test]
fn samples_scale_divide_and_remainder_in_place() {
    let mut n = Samples::new(10);
    n *= 3;
    assert_eq!(n, Samples::new(30));
    n /= 4;
    assert_eq!(n, Samples::new(7));
    n %= Samples::new(4);
    assert_eq!(n, Samples::new(3));
    let mut big = Samples::new(usize::MAX);
    big *= 2;
    assert_eq!(
        big,
        Samples::new(usize::MAX),
        "a product saturates as `*` does"
    );
}

/// A time before zero and a frequency below it are the other sign of their quantity.
#[test]
fn seconds_and_hz_negate() {
    assert_eq!(-Seconds::new(1.5), Seconds::new(-1.5));
    assert_eq!(-Hz::new(440.0), Hz::new(-440.0));
    assert_eq!(-(-Seconds::new(2.0)), Seconds::new(2.0));
}

/// Amplitudes in series multiply, as the decibels of the stages add: two -6 dB stages are a
/// -12 dB stage.
#[test]
fn amplitudes_multiply_as_their_decibels_add() {
    let half_a = Db::new(-6.0).to_amplitude();
    let cascade = half_a * half_a;
    let figure = Db::new(-12.0).to_amplitude();
    assert!((cascade.get() - figure.get()).abs() < 1e-12);
    let mut acc = Amplitude::UNITY;
    acc *= half_a;
    acc *= half_a;
    assert_eq!(acc, cascade);
    assert_eq!([half_a, half_a].into_iter().product::<Amplitude>(), cascade);
    assert_eq!(
        core::iter::empty::<Amplitude>().product::<Amplitude>(),
        Amplitude::UNITY
    );
    assert_eq!(
        [Gain::new(-2.0), Gain::new(0.5)]
            .into_iter()
            .product::<Gain>(),
        Gain::new(-1.0)
    );
}

/// `Default` is the resting zero of the types that list it, and a unit whose zero is outside its
/// range or a trap has none (the omissions are `compile_fail` examples on `Unit`).
#[test]
fn default_is_the_resting_zero_where_a_unit_has_one() {
    assert_eq!(Db::default(), Db::UNITY);
    assert_eq!(Seconds::default(), Seconds::ZERO);
    assert_eq!(Cents::default().get(), 0.0);
    assert_eq!(Semitones::default().get(), 0.0);
    assert_eq!(Radians::default().get(), 0.0);
    assert_eq!(TimecodeFrames::default(), TimecodeFrames::ZERO);
}
