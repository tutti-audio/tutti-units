//! A tempo map crosses as its points and reads back through `TempoMap::new`.

use crate::common::pt;
use tutti_tempo::{TempoMap, TempoPoint, Transition};
use tutti_units::{Beat, Bpm};

fn map() -> TempoMap {
    TempoMap::new([
        pt(0.0, 120.0, Transition::RampTime { end: None }),
        pt(
            4.0,
            180.0,
            Transition::RampBeats {
                end: Some(Bpm::new(90.0).unwrap()),
            },
        ),
        pt(8.0, 60.0, Transition::Step),
    ])
    .unwrap()
}

/// A map reads back equal to the one written, and writes only its points.
#[test]
fn a_map_round_trips_as_its_points() {
    let map = map();
    let json = serde_json::to_value(&map).unwrap();
    assert_eq!(json, serde_json::to_value(map.points()).unwrap());
    assert_eq!(serde_json::from_value::<TempoMap>(json).unwrap(), map);
}

/// A point list `TempoMap::new` refuses is refused on the way in, with its reason:
/// an empty list, a first point off beat 0, beats out of order and a last ramp.
#[test]
fn a_document_the_constructor_refuses_is_refused_with_the_reason() {
    let cases = [
        (serde_json::json!([]), "at least one point"),
        (
            serde_json::to_value([pt(1.0, 120.0, Transition::Step)]).unwrap(),
            "beat 0",
        ),
        (
            serde_json::to_value([
                pt(0.0, 120.0, Transition::Step),
                pt(0.0, 90.0, Transition::Step),
            ])
            .unwrap(),
            "after the previous point",
        ),
        (
            serde_json::to_value([TempoPoint::ramp_time(
                Beat::new(0.0),
                Bpm::new(120.0).unwrap(),
            )])
            .unwrap(),
            "cannot ramp",
        ),
    ];
    for (json, reason) in cases {
        let refused = serde_json::from_value::<TempoMap>(json.clone()).unwrap_err();
        assert!(refused.to_string().contains(reason), "{json}: {refused}");
    }
}

/// A transition crosses by its variant name and a tempo outside `Bpm`'s range is refused.
#[test]
fn a_point_round_trips_and_refuses_a_tempo_no_bpm_names() {
    for point in map().points() {
        let json = serde_json::to_string(point).unwrap();
        assert_eq!(serde_json::from_str::<TempoPoint>(&json).unwrap(), *point);
    }
    assert!(
        serde_json::from_str::<TempoPoint>(r#"{"beat":0.0,"tempo":-1.0,"transition":"Step"}"#)
            .is_err()
    );
}
