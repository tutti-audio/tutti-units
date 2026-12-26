//! `Controls` and its derive.

use core::sync::atomic::Ordering;

use tutti_param::{Controls, DeclaredUnit, Param, ParamValue, Stepped};
use tutti_units::{Db, Hz, Normalized, Pan};

#[derive(Clone, Copy, Debug, PartialEq, Stepped)]
enum Shape {
    LowPass,
    HighPass,
}

#[derive(Controls)]
struct Band {
    level: Param<Db>,
    solo: Param<bool>,
}

trait Filter {
    type Cells;
}

struct Ladder;

#[derive(Controls)]
struct LadderCells {
    drive: Param<Db>,
}

impl Filter for Ladder {
    type Cells = LadderCells;
}

#[derive(Controls)]
enum Interval {
    Time(Param<Hz>),
    LongBeat {
        count: Param<u8>,
    },
    Off,
    #[expect(dead_code, reason = "only its name matters")]
    Fixed(#[controls(skip)] u8),
}

struct Meter;

#[derive(Controls)]
struct Synth<F: Filter> {
    cutoff: Param<Hz>,
    shape: Param<Shape>,
    filter: F::Cells,
    bands: Vec<Band>,
    splits: Box<[Param<Hz>]>,
    damping: Option<Param<Normalized>>,
    r#type: Param<u8>,
    interval: Interval,
    pan: Param<Pan>,
    #[controls(skip)]
    _meter: Meter,
}

fn synth(bands: usize, damping: bool, interval: Interval) -> Synth<Ladder> {
    let band = || Band {
        level: Param::new(Db::UNITY),
        solo: Param::new(false),
    };
    Synth {
        cutoff: Param::new(Hz::new(1_000.0)),
        shape: Param::new(Shape::LowPass),
        filter: LadderCells {
            drive: Param::new(Db::new(3.0)),
        },
        bands: (0..bands).map(|_| band()).collect(),
        splits: Box::new([Param::new(Hz::new(200.0))]),
        damping: damping.then(|| Param::new(Normalized::MAX)),
        r#type: Param::new(4),
        interval,
        pan: Param::new(Pan::default()),
        _meter: Meter,
    }
}

fn names(controls: &impl Controls) -> Vec<String> {
    let params = controls.params();
    params.iter().map(|param| param.name().to_owned()).collect()
}

fn time() -> Interval {
    Interval::Time(Param::new(Hz::new(2.0)))
}

#[test]
fn a_name_is_the_path_of_the_fields() {
    assert_eq!(
        names(&synth(2, true, time())),
        [
            "cutoff",
            "shape",
            "filter.drive",
            "bands.0.level",
            "bands.0.solo",
            "bands.1.level",
            "bands.1.solo",
            "splits.0",
            "damping",
            "type",
            "interval.time",
            "pan",
        ]
    );
}

#[test]
fn a_variant_is_a_part_of_the_path() {
    let count = Param::new(3);
    let long = Interval::LongBeat { count };
    assert_eq!(names(&long), ["long_beat.count"]);
    let synth = names(&synth(0, false, long));
    assert!(
        synth.contains(&"interval.long_beat.count".to_owned()),
        "{synth:?}"
    );
    assert!(names(&Interval::Off).is_empty());
    assert!(names(&Interval::Fixed(1)).is_empty());
}

#[test]
fn a_listed_param_shares_its_cell_and_knows_its_unit() {
    let synth = synth(0, false, Interval::Off);
    let params = synth.params();
    params[0].cell().store(500.0, Ordering::Release);
    assert_eq!(synth.cutoff.load(), Hz::new(500.0));
    assert_eq!(params[0].unit(), DeclaredUnit::new::<Hz>());
    assert_eq!(params[0].unit().step_count(), None);
    assert_eq!(params[1].unit().step_count(), Some(2));
    assert_eq!(params[1].unit().step_names(), ["LowPass", "HighPass"]);
}

/// The names of the derive's own variables, in the fields.
#[derive(Controls)]
struct List {
    list: [Param<Hz>; 2],
    field_0: Param<Hz>,
}

#[derive(Controls)]
enum Lists {
    Named {
        list: Param<Hz>,
        field_list: Param<Hz>,
    },
}

#[test]
fn a_field_can_have_any_name() {
    let hz = || Param::new(Hz::new(1.0));
    let list = List {
        list: [hz(), hz()],
        field_0: hz(),
    };
    assert_eq!(names(&list), ["list.0", "list.1", "field_0"]);
    let named = Lists::Named {
        list: hz(),
        field_list: hz(),
    };
    assert_eq!(names(&named), ["named.list", "named.field_list"]);
}

#[derive(Controls)]
struct Node<V: ParamValue> {
    level: Param<V>,
    children: Vec<Node<V>>,
}

#[test]
fn a_generic_type_can_hold_itself() {
    let node = |children| Node {
        level: Param::new(Db::UNITY),
        children,
    };
    let tree = node(vec![node(vec![]), node(vec![node(vec![])])]);
    assert_eq!(
        names(&tree),
        [
            "level",
            "children.0.level",
            "children.1.level",
            "children.1.children.0.level",
        ]
    );
}
