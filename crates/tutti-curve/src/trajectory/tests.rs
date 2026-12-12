//! The trajectory against what a breakpoint curve is: the figures are written
//! out from each law's closed form.

use crate::Exponent;
use tutti_units::{Beat, Bipolar, Db, LineRange};

use super::{Breakpoint, Trajectory};
use crate::Law;

fn point(beat: f64, value: f64) -> Breakpoint<Db> {
    Breakpoint::new(Beat::new(beat), Db::new(value)).unwrap()
}

fn ramp() -> Trajectory<Db> {
    let mut e = Trajectory::new();
    e.add_breakpoint(
        Breakpoint::new(Beat::new(1.0), Db::new(0.0))
            .unwrap()
            .with_law(Law::PowerIn(Exponent::new(2.0).unwrap())),
    );
    e.add_breakpoint(point(3.0, 1.0));
    e
}

/// No breakpoint, no value; one breakpoint is its value everywhere.
#[test]
fn an_empty_trajectory_has_no_value_and_one_breakpoint_is_everywhere() {
    assert_eq!(Trajectory::<Db>::new().value_at(Beat::new(1.0)), None);
    let mut one = Trajectory::new();
    one.add_breakpoint(point(2.0, 0.7));
    for b in [-1.0, 2.0, 9.0] {
        assert_eq!(one.value_at(Beat::new(b)), Some(Db::new(0.7)));
    }
}

/// Before the first breakpoint and from the last on, the end values hold; between
/// them a piece follows its starting breakpoint's law: here `t²` over `[1, 3]`, so
/// beat 2 is `t = 1/2`, a quarter, and beat 2.5 is `t = 3/4`, 9/16.
#[test]
fn a_piece_follows_its_starting_breakpoints_law() {
    let e = ramp();
    assert_eq!(e.value_at(Beat::new(0.0)), Some(Db::new(0.0)));
    assert_eq!(e.value_at(Beat::new(1.0)), Some(Db::new(0.0)));
    assert_eq!(e.value_at(Beat::new(2.0)), Some(Db::new(0.25)));
    assert_eq!(e.value_at(Beat::new(2.5)), Some(Db::new(0.5625)));
    assert_eq!(e.value_at(Beat::new(3.0)), Some(Db::new(1.0)));
    assert_eq!(e.value_at(Beat::new(9.0)), Some(Db::new(1.0)));
}

/// A linear piece between two breakpoints is the straight line: a quarter of
/// the way along `[0, 4]` from `100` to `300` is `150`.
#[test]
fn a_linear_piece_is_the_straight_line() {
    let mut e = Trajectory::new();
    e.add_breakpoint(point(0.0, 100.0))
        .add_breakpoint(point(4.0, 300.0));
    assert_eq!(e.value_at(Beat::new(1.0)), Some(Db::new(150.0)));
    assert_eq!(e.value_at(Beat::new(2.0)), Some(Db::new(200.0)));
}

/// A breakpoint reads its own value, whatever the law before it, and each
/// piece starts at its breakpoint.
#[test]
fn a_breakpoint_reads_its_own_value() {
    let mut e = Trajectory::new();
    e.add_breakpoint(
        Breakpoint::new(Beat::new(0.0), Db::new(0.0))
            .unwrap()
            .with_law(Law::Hold),
    );
    e.add_breakpoint(
        Breakpoint::new(Beat::new(2.0), Db::new(5.0))
            .unwrap()
            .with_law(Law::Hold),
    );
    e.add_breakpoint(point(4.0, 9.0));
    assert_eq!(e.value_at(Beat::new(1.999)), Some(Db::new(0.0)));
    assert_eq!(e.value_at(Beat::new(2.0)), Some(Db::new(5.0)));
    assert_eq!(e.value_at(Beat::new(3.999)), Some(Db::new(5.0)));
}

/// Breakpoints sort by time as they come, and a breakpoint at an existing time replaces
/// it.
#[test]
fn add_breakpoint_keeps_time_order_and_replaces_a_tie() {
    let mut e = Trajectory::new();
    e.add_breakpoint(point(2.0, 0.2))
        .add_breakpoint(point(0.0, 0.0))
        .add_breakpoint(point(1.0, 0.1));
    e.add_breakpoint(point(1.0, 0.9));
    let times: Vec<f64> = e.breakpoints().iter().map(|p| p.time.get()).collect();
    assert_eq!(times, [0.0, 1.0, 2.0]);
    assert_eq!(e.breakpoints()[1].value, Db::new(0.9));
    assert_eq!((e.len(), e.is_empty()), (3, false));
}

fn unit_db() -> LineRange<Db> {
    LineRange::new(Db::new(0.0), Db::new(1.0)).unwrap()
}

/// A range is unwritable with its ends reversed or either end NaN, so a
/// trajectory never clamps by one.
#[test]
fn a_reversed_or_nan_range_cannot_be_built() {
    assert!(LineRange::new(Db::new(1.0), Db::new(0.0)).is_none());
    assert!(LineRange::new(Db::new(f64::NAN), Db::new(0.0)).is_none());
    assert!(LineRange::new(Db::new(0.0), Db::new(f64::NAN)).is_none());
    assert!(LineRange::new(Db::new(f64::NEG_INFINITY), Db::new(f64::INFINITY)).is_some());
}

/// A range clamps every value read, a held end and a piece's middle alike.
#[test]
fn a_range_clamps_what_is_read() {
    let mut e = Trajectory::new().with_range(unit_db());
    e.add_breakpoint(point(0.0, -1.0));
    e.add_breakpoint(point(2.0, 3.0));
    assert_eq!(e.range(), Some(unit_db()));
    assert_eq!(e.value_at(Beat::new(0.0)), Some(Db::new(0.0)));
    assert_eq!(e.value_at(Beat::new(0.25)), Some(Db::new(0.0)));
    assert_eq!(e.value_at(Beat::new(1.0)), Some(Db::new(1.0)));
    assert_eq!(e.value_at(Beat::new(1.5)), Some(Db::new(1.0)));
    assert_eq!(e.value_at(Beat::new(2.0)), Some(Db::new(1.0)));
}

/// A trajectory over a range-checked unit reads values that unit holds: a
/// `Bipolar` line from `-1` to `1` is `0` at its midpoint and `-0.5` a quarter in,
/// and the range narrows it to `-0.5..=0.5`.
#[test]
fn a_bipolar_trajectory_reads_in_its_unit() {
    let mut e = Trajectory::new();
    e.add_breakpoint(Breakpoint::new(Beat::new(0.0), Bipolar::MIN).unwrap())
        .add_breakpoint(Breakpoint::new(Beat::new(4.0), Bipolar::MAX).unwrap());
    assert_eq!(e.value_at(Beat::new(2.0)), Some(Bipolar::NEUTRAL));
    assert_eq!(
        e.value_at(Beat::new(1.0)),
        Some(Bipolar::new(-0.5).unwrap())
    );
    let e = e.with_range(
        LineRange::new(Bipolar::new(-0.5).unwrap(), Bipolar::new(0.5).unwrap()).unwrap(),
    );
    assert_eq!(
        e.value_at(Beat::new(0.0)),
        Some(Bipolar::new(-0.5).unwrap())
    );
    assert_eq!(e.value_at(Beat::new(4.0)), Some(Bipolar::new(0.5).unwrap()));
}

/// A trajectory of an `f64` unit keeps its width: the endpoint a billionth of a
/// degree past 90 is read back exactly, where an `f32` would round it to 90,
/// and the midpoint of two bearings is their mean to within a few ulps.
#[test]
fn an_f64_unit_is_read_at_its_own_width() {
    use tutti_units::Azimuth;
    let tiny = 90.0 + 1e-9;
    let mut e = Trajectory::new();
    e.add_breakpoint(Breakpoint::new(Beat::new(0.0), Azimuth::new(10.0)).unwrap())
        .add_breakpoint(Breakpoint::new(Beat::new(4.0), Azimuth::new(tiny)).unwrap());
    assert_eq!(e.value_at(Beat::new(4.0)), Some(Azimuth::new(tiny)));
    assert_ne!(tiny as f32 as f64, tiny, "the figure needs more than f32");
    let mid = e.value_at(Beat::new(2.0)).unwrap().get();
    assert!((mid - (10.0 + (tiny - 10.0) * 0.5)).abs() < 1e-12, "{mid}");
}

/// A trajectory of bearings takes the short arc between two breakpoints, as a `Piece` of a
/// circular value does: from 170 to -170 it passes through 180, never through 0.
#[test]
fn a_bearing_trajectory_crosses_the_seam() {
    use tutti_units::Azimuth;
    let mut e = Trajectory::new();
    e.add_breakpoint(Breakpoint::new(Beat::new(0.0), Azimuth::new(170.0)).unwrap())
        .add_breakpoint(Breakpoint::new(Beat::new(4.0), Azimuth::new(-170.0)).unwrap());
    assert_eq!(e.value_at(Beat::new(2.0)), Some(Azimuth::new(-180.0)));
    assert_eq!(e.value_at(Beat::new(1.0)), Some(Azimuth::new(175.0)));
}

/// A trajectory's serde form is its breakpoints and range; read back, the breakpoints are in time
/// order whatever order the document lists them in, and a later one at the same beat wins, as
/// `add_breakpoint` has it.
#[cfg(feature = "serde")]
#[test]
fn a_trajectory_reads_back_through_add_breakpoint() {
    let mut e = Trajectory::new().with_range(LineRange::new(Db::new(-6.0), Db::new(6.0)).unwrap());
    e.add_breakpoint(
        Breakpoint::new(Beat::new(0.0), Db::new(0.0))
            .unwrap()
            .with_law(Law::Hold),
    )
    .add_breakpoint(Breakpoint::new(Beat::new(2.0), Db::new(3.0)).unwrap());
    let json = serde_json::to_string(&e).unwrap();
    assert_eq!(serde_json::from_str::<Trajectory<Db>>(&json).unwrap(), e);

    let shuffled = r#"{"breakpoints":[
        {"time":2.0,"value":3.0,"law":"Linear"},
        {"time":0.0,"value":0.0,"law":"Linear"},
        {"time":2.0,"value":4.0,"law":"Linear"}],"range":null}"#;
    let read: Trajectory<Db> = serde_json::from_str(shuffled).unwrap();
    let beats: Vec<(f64, f64)> = read
        .breakpoints()
        .iter()
        .map(|p| (p.time.get(), p.value.get()))
        .collect();
    assert_eq!(beats, [(0.0, 0.0), (2.0, 4.0)]);
}

/// **A breakpoint's time is finite**: a NaN or an infinite beat has no place in the order and
/// no piece to start, so `new` refuses it; the finite extremes are accepted.
#[test]
fn a_breakpoint_refuses_a_time_that_is_not_finite() {
    for raw in [f64::NAN, -f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(Breakpoint::new(Beat::new(raw), Db::new(0.0)), None, "{raw}");
    }
    for raw in [f64::MIN, -0.0, 0.0, f64::MAX] {
        assert!(
            Breakpoint::new(Beat::new(raw), Db::new(0.0)).is_some(),
            "{raw}"
        );
    }
}

/// **A trajectory built from finite breakpoints reads at any beat**, a NaN or infinite one
/// included, without a panic: before the first and from the last, the value is theirs.
#[test]
fn value_at_is_total_over_every_beat() {
    let mut e = Trajectory::new();
    e.add_breakpoint(point(0.0, 0.0))
        .add_breakpoint(point(4.0, 8.0));
    assert_eq!(e.value_at(Beat::new(f64::INFINITY)), Some(Db::new(8.0)));
    assert_eq!(e.value_at(Beat::new(f64::NEG_INFINITY)), Some(Db::new(0.0)));
    assert!(e.value_at(Beat::new(f64::NAN)).is_some());
}

/// **A document with a non-finite breakpoint time does not read back**: serde's `null` for a
/// NaN or an infinity is refused where a trajectory is read.
#[cfg(feature = "serde")]
#[test]
fn a_document_with_a_non_finite_time_is_refused() {
    let nan = r#"{"time":null,"value":0.0,"law":"Linear"}"#;
    assert!(serde_json::from_str::<Breakpoint<Db>>(nan).is_err());
    let lane = format!(r#"{{"breakpoints":[{nan}],"range":null}}"#);
    assert!(serde_json::from_str::<Trajectory<Db>>(&lane).is_err());
    let ok = r#"{"time":1.0,"value":0.0,"law":"Linear"}"#;
    assert_eq!(
        serde_json::from_str::<Breakpoint<Db>>(ok).unwrap(),
        point(1.0, 0.0)
    );
}
