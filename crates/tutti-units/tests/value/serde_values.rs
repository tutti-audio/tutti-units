//! The composite values a document holds read back through their checks.
#![cfg(feature = "serde")]

use tutti_units::{
    Azimuth, Direction, Elevation, Frame, FramesPerBeat, Hz, LineRange, Moment, ReadPosition,
    SampleRate,
};

/// A range writes as its pair and reads back through `LineRange::new`: an inverted pair and a
/// NaN end are refused.
#[test]
fn a_line_range_reads_back_through_its_check() {
    let range = LineRange::new(Hz::new(20.0), Hz::new(20_000.0)).unwrap();
    let json = serde_json::to_string(&range).unwrap();
    assert_eq!(json, "[20.0,20000.0]");
    assert_eq!(serde_json::from_str::<LineRange<Hz>>(&json).unwrap(), range);
    assert!(serde_json::from_str::<LineRange<Hz>>("[2.0,1.0]").is_err());
    assert!(serde_json::from_str::<LineRange<Hz>>("[null,1.0]").is_err());
}

/// A frame and its rate, a direction and a read position keep their fields.
#[test]
fn moment_direction_and_read_position_round_trip() {
    let moment = Moment::new(Frame::new(48_000), SampleRate::new(48_000.0).unwrap());
    let json = serde_json::to_string(&moment).unwrap();
    assert_eq!(serde_json::from_str::<Moment>(&json).unwrap(), moment);
    assert!(serde_json::from_str::<Moment>(r#"{"frame":1,"rate":0.0}"#).is_err());

    let direction = Direction::new(Azimuth::new(30.0), Elevation::new(-10.0).unwrap());
    let json = serde_json::to_string(&direction).unwrap();
    assert_eq!(serde_json::from_str::<Direction>(&json).unwrap(), direction);
    assert!(serde_json::from_str::<Direction>(r#"{"azimuth":0.0,"elevation":95.0}"#).is_err());

    let position = ReadPosition::new(5 << 32);
    assert_eq!(
        serde_json::to_string(&position).unwrap(),
        (5u64 << 32).to_string()
    );
    let json = serde_json::to_string(&position).unwrap();
    assert_eq!(
        serde_json::from_str::<ReadPosition>(&json).unwrap(),
        position
    );
}

/// Frames per beat reads back through its range, as the bare number.
#[test]
fn frames_per_beat_is_its_bare_number() {
    let fpb = FramesPerBeat::new(24_000.0).unwrap();
    assert_eq!(serde_json::to_string(&fpb).unwrap(), "24000.0");
    assert!(serde_json::from_str::<FramesPerBeat>("0.0").is_err());
}
