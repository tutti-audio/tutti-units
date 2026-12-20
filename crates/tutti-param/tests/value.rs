//! `ParamValue` and `DeclaredUnit`: how a cell's `f64` stands for a unit and a step.

use std::any::TypeId;

use tutti_param::{ByUnit, DeclaredUnit, ParamValue, Stepped};
use tutti_units::{
    AllPassCoefficient, Amplitude, ArcDegrees, Azimuth, Beat, BeatDuration, Bipolar, BitDepth, Bpm,
    Cents, CompressionRatio, Db, Drive, Elevation, Feedback, FiniteDb, FramesPerBeat,
    FrequencyRatio, Gain, HoldFactor, Hz, Metres, Mix, ModulationIndex, NonNegativeHz, Normalized,
    Pan, PerTripDecay, Phase, PhaseIncrement, PlaybackRate, PositiveHz, Q, Radians, Resonance,
    SampleRate, SampleSpan, Seconds, Semitones, Speed, StereoWidth, StretchFactor, TimecodeFrames,
    Velocity,
};

#[derive(Clone, Copy, Debug, PartialEq, Stepped)]
enum Wave {
    Sine,
    Saw,
    Square,
}

/// A write of NaN or an infinity is refused by every unit, whatever its range.
fn refuses_what_is_not_a_number<U: ParamValue + std::fmt::Debug>() {
    for cell in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            U::checked_from_cell(cell),
            None,
            "{} refuses {cell}",
            std::any::type_name::<U>()
        );
    }
}

/// A cell a unit accepts reads back as the same cell: `to_cell` inverts `checked_from_cell`.
fn accepted_cells_round_trip<U: ParamValue + std::fmt::Debug>(probes: &[f64]) {
    for &cell in probes {
        if let Some(value) = U::checked_from_cell(cell) {
            assert_eq!(value.to_cell(), cell, "{}", std::any::type_name::<U>());
            assert_eq!(U::from_cell(cell), value);
        }
    }
}

#[test]
fn every_listed_unit_refuses_non_finite_writes_and_round_trips_what_it_accepts() {
    let probes = [
        -1e6, -90.0, -1.0, -0.5, 0.0, 0.25, 1.0, 12.0, 32.0, 360.0, 20_000.0,
    ];
    fn each<U: ParamValue + std::fmt::Debug>(probes: &[f64]) {
        refuses_what_is_not_a_number::<U>();
        accepted_cells_round_trip::<U>(probes);
    }
    each::<Amplitude>(&probes);
    each::<Azimuth>(&probes);
    each::<Bipolar>(&probes);
    each::<BitDepth>(&probes);
    each::<Cents>(&probes);
    each::<CompressionRatio>(&probes);
    each::<Db>(&probes);
    each::<Drive>(&probes);
    each::<Elevation>(&probes);
    each::<Feedback>(&probes);
    each::<Gain>(&probes);
    each::<HoldFactor>(&probes);
    each::<Hz>(&probes);
    each::<Metres>(&probes);
    each::<Mix>(&probes);
    each::<ModulationIndex>(&probes);
    each::<Normalized>(&probes);
    each::<Pan>(&probes);
    each::<Q>(&probes);
    each::<Resonance>(&probes);
    each::<SampleSpan>(&probes);
    each::<Seconds>(&probes);
    each::<Semitones>(&probes);
    each::<StereoWidth>(&probes);
    each::<AllPassCoefficient>(&probes);
    each::<ArcDegrees>(&probes);
    each::<Beat>(&probes);
    each::<BeatDuration>(&probes);
    each::<Bpm>(&probes);
    each::<FiniteDb>(&probes);
    each::<FramesPerBeat>(&probes);
    each::<FrequencyRatio>(&probes);
    each::<NonNegativeHz>(&probes);
    each::<PerTripDecay>(&probes);
    each::<Phase>(&probes);
    each::<PhaseIncrement>(&probes);
    each::<PlaybackRate>(&probes);
    each::<PositiveHz>(&probes);
    each::<Radians>(&probes);
    each::<SampleRate>(&probes);
    each::<Speed>(&probes);
    each::<StretchFactor>(&probes);
    each::<TimecodeFrames>(&probes);
    each::<Velocity>(&probes);
}

/// A range-checked unit judges a write by its own range: the ends are in, past them is out, and
/// a read of the same cell saturates.
#[test]
fn a_range_checked_unit_refuses_a_write_outside_its_range() {
    assert_eq!(Pan::checked_from_cell(-1.0), Some(Pan::MIN));
    assert_eq!(Pan::checked_from_cell(1.0), Some(Pan::MAX));
    assert_eq!(Pan::checked_from_cell(1.0001), None);
    assert_eq!(Normalized::checked_from_cell(-0.0001), None);
    assert_eq!(Feedback::checked_from_cell(0.995), None);
    assert_eq!(BitDepth::checked_from_cell(0.0), None);
    assert_eq!(Metres::checked_from_cell(-1.0), None);
    assert_eq!(Amplitude::checked_from_cell(-0.5), None);
    assert_eq!(Amplitude::checked_from_cell(2.0), Amplitude::new(2.0));
    assert_eq!(Q::checked_from_cell(0.0), None);
    assert_eq!(Q::checked_from_cell(-1.0), None);
    assert_eq!(Q::checked_from_cell(0.5), Q::new(0.5));
    // The read: every cell has a value, a NaN is the neutral.
    assert_eq!(Pan::from_cell(7.0), Pan::MAX);
    assert_eq!(Pan::from_cell(f64::NAN), Pan::NEUTRAL);
    assert_eq!(Normalized::from_cell(-3.0), Normalized::new(0.0).unwrap());
    assert_eq!(Amplitude::from_cell(-3.0), Amplitude::SILENT);
    assert_eq!(Q::from_cell(-3.0).get(), f64::MIN_POSITIVE);
    assert_eq!(Q::from_cell(f64::NAN), Q::MIN);
}

/// A plain unit accepts every finite number: no range to refuse by.
#[test]
fn a_plain_unit_accepts_any_finite_write() {
    for cell in [-1e300, -20.0, 0.0, 1e300] {
        assert_eq!(Hz::checked_from_cell(cell), Some(Hz::new(cell)));
        assert_eq!(Db::checked_from_cell(cell), Some(Db::new(cell)));
    }
    // Every unit a param can be in that has no range of its own.
    fn takes_any_finite<U: ParamValue>() {
        for cell in [-1e300, -20.0, 0.0, 1e300] {
            assert!(U::checked_from_cell(cell).is_some());
        }
    }
    takes_any_finite::<Azimuth>();
    takes_any_finite::<Cents>();
    takes_any_finite::<Drive>();
    takes_any_finite::<Gain>();
    takes_any_finite::<Seconds>();
    takes_any_finite::<Semitones>();
    assert_eq!(Hz::new(440.0).to_cell(), 440.0);
    assert_eq!(Hz::from_cell(f64::INFINITY), Hz::new(f64::INFINITY));
}

/// A stepped value is its step index: a write is a whole step in `0..COUNT`, a read rounds
/// to the nearest step and holds at the last.
#[test]
fn a_stepped_value_is_its_step_index() {
    assert_eq!(Wave::Square.to_cell(), 2.0);
    assert_eq!(Wave::checked_from_cell(1.0), Some(Wave::Saw));
    for refused in [-1.0, 0.5, 1.5, 3.0, f64::NAN, f64::INFINITY] {
        assert_eq!(Wave::checked_from_cell(refused), None, "{refused}");
    }
    assert_eq!(Wave::from_cell(1.4), Wave::Saw);
    assert_eq!(Wave::from_cell(1.5), Wave::Square);
    assert_eq!(Wave::from_cell(99.0), Wave::Square);
    assert_eq!(Wave::from_cell(-4.0), Wave::Sine);
    assert_eq!(Wave::from_cell(f64::NAN), Wave::Sine);
    assert_eq!(true.to_cell(), 1.0);
    assert_eq!(<bool as ParamValue>::checked_from_cell(1.0), Some(true));
    assert_eq!(<bool as ParamValue>::checked_from_cell(2.0), None);
    assert_eq!(<u8 as ParamValue>::checked_from_cell(255.0), Some(255));
    assert_eq!(<u8 as ParamValue>::checked_from_cell(256.0), None);
    assert_eq!(<u16 as ParamValue>::from_cell(1e9), u16::MAX);
}

/// Only a bearing is circular, in the type and in its erased declaration; a stepped value never
/// is.
#[test]
fn only_azimuth_is_circular() {
    fn circular<U: ParamValue>() -> (bool, bool) {
        (U::CIRCULAR, DeclaredUnit::new::<U>().is_circular())
    }
    assert_eq!(circular::<Azimuth>(), (true, true));
    for plain in [
        circular::<Hz>(),
        circular::<Db>(),
        circular::<Pan>(),
        circular::<Elevation>(),
        circular::<Wave>(),
        circular::<bool>(),
    ] {
        assert_eq!(plain, (false, false));
    }
}

/// A unit this crate does not list is a param value by one impl naming its encoding.
#[test]
fn a_crates_own_unit_is_one_impl_away() {
    fn circular<U: ParamValue>() -> bool {
        U::CIRCULAR
    }
    #[derive(Clone, Copy, Debug, PartialEq, tutti_units::Unit)]
    #[unit(Circular)]
    struct Heading(f64);
    impl ParamValue for Heading {
        type Encoding = ByUnit;
    }
    assert!(circular::<Heading>());
    assert_eq!(Heading::checked_from_cell(90.0), Some(Heading::new(90.0)));
    assert_eq!(Heading::checked_from_cell(f64::NAN), None);
}

/// A declared unit answers for the unit it was made of: equality is the unit's type, `accepts`
/// is the unit's write judgement and `value` is the unit's value behind a pointer.
#[test]
fn a_declared_unit_answers_for_its_unit() {
    const PAN: DeclaredUnit = DeclaredUnit::new::<Pan>();
    assert_eq!(PAN, DeclaredUnit::new::<Pan>());
    assert_ne!(PAN, DeclaredUnit::new::<Mix>());
    assert!(PAN.accepts(-1.0) && !PAN.accepts(-1.5) && !PAN.accepts(f64::NAN));
    let value = PAN.value(0.5);
    assert_eq!((*value).type_id(), TypeId::of::<Pan>());
    assert_eq!(value.downcast_ref::<Pan>(), Pan::new(0.5).as_ref());
    let wave = DeclaredUnit::new::<Wave>();
    assert!(wave.accepts(2.0) && !wave.accepts(3.0));
    assert_eq!(wave.value(1.0).downcast_ref::<Wave>(), Some(&Wave::Saw));
}
