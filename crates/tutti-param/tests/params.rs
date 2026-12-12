//! `Params`, `Row`, `Reading`, `Ids` and `ParamKey`, over a hand-written struct with a scalar, a
//! stepped value, a held wrapper, a circular unit, a flattened part, an array and a structure
//! field: the shape `#[derive(Params)]` writes.

use std::any::Any;
use std::collections::HashSet;

use tutti_param::{
    DeclaredUnit, Held, Ids, ParamKey, ParamValue, Params, Read, Reading, Ring, Row, Stepped, Valid,
};
use tutti_units::{Azimuth, Db, Hz, ParamId, Seconds};

#[derive(Clone, Copy, Debug, PartialEq, Stepped)]
enum Shape {
    Bell,
    Shelf,
    Notch,
}

/// A drive of 0 to 40 dB, built over `Db`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Drive(Db);

impl Held<Db> for Drive {
    fn held(unit: Db) -> Self {
        Drive(Db::new(unit.get().clamp(0.0, 40.0)))
    }
    fn to_unit(self) -> Db {
        self.0
    }
}

/// A part the struct below flattens in.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Tail {
    decay: Seconds,
}

impl Tail {
    const DECAY: ParamKey<Tail, Seconds> = ParamKey::of("decay");
}

impl Params for Tail {
    const ROWS: usize = 1;
    const IDS: Ids = Ids::new(&[Self::DECAY.id()], &[]);

    fn row(i: usize) -> Row {
        match i {
            0 => Row::new(
                "decay",
                Self::DECAY.id(),
                DeclaredUnit::of::<Seconds>(),
                Reading::RAMP.no_ring(),
            ),
            _ => panic!("row {i} of {}", Self::ROWS),
        }
    }
    fn live(&self) -> usize {
        1
    }
    fn cell(&self, i: usize) -> f64 {
        match i {
            0 => self.decay.to_cell(),
            _ => panic!("cell {i} of {}", Self::ROWS),
        }
    }
    fn put(&mut self, i: usize, cell: f64) {
        match i {
            0 => self.decay = Seconds::from_cell(cell),
            _ => panic!("put {i} of {}", Self::ROWS),
        }
    }
}

/// Four gain bands, `bands` of them live: the structure field is no param.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Bands {
    bands: u8,
    cutoff: Hz,
    shape: Shape,
    drive: Drive,
    heading: Azimuth,
    tail: Tail,
    gains: [Db; 4],
}

impl Bands {
    const CUTOFF: ParamKey<Bands, Hz> = ParamKey::of("cutoff");
    const SHAPE: ParamKey<Bands, Shape> = ParamKey::of("shape");
    const DRIVE: ParamKey<Bands, Db> = ParamKey::of("drive");
    const HEADING: ParamKey<Bands, Azimuth> = ParamKey::of("heading");
    const GAINS: ParamKey<Bands, Db> = ParamKey::of("gains");

    const SCALARS: usize = 4;
    const GAINS_AT: usize = Self::SCALARS + Tail::ROWS;

    fn new(bands: u8) -> Self {
        Bands {
            bands,
            cutoff: Hz::new(1_000.0),
            shape: Shape::Bell,
            drive: Drive(Db::new(6.0)),
            heading: Azimuth::FRONT,
            tail: Tail {
                decay: Seconds::new(2.0),
            },
            gains: [Db::new(0.0); 4],
        }
    }
}

const _: () = assert!(Bands::IDS.is_distinct());

impl Params for Bands {
    const ROWS: usize = Self::SCALARS + Tail::ROWS + 4;
    const IDS: Ids = Ids::new(
        &[
            Self::CUTOFF.id(),
            Self::SHAPE.id(),
            Self::DRIVE.id(),
            Self::HEADING.id(),
            Self::GAINS.id(),
        ],
        &[Tail::IDS],
    );

    fn row(i: usize) -> Row {
        match i {
            0 => Row::new(
                "cutoff",
                Self::CUTOFF.id(),
                DeclaredUnit::of::<Hz>(),
                Reading::RAMP,
            ),
            1 => Row::new(
                "shape",
                Self::SHAPE.id(),
                DeclaredUnit::of::<Shape>(),
                Reading::RAMP.whole(),
            ),
            2 => Row::new(
                "drive",
                Self::DRIVE.id(),
                DeclaredUnit::of::<Db>(),
                Reading::RAMP.fast().not_nan().longest(40.0),
            ),
            3 => Row::new(
                "heading",
                Self::HEADING.id(),
                DeclaredUnit::of::<Azimuth>(),
                Reading::RAMP,
            ),
            i if i < Self::GAINS_AT => Tail::row(i - Self::SCALARS),
            i if i < Self::ROWS => Row::new(
                "gains",
                Self::GAINS.at((i - Self::GAINS_AT) as u8).id(),
                DeclaredUnit::of::<Db>(),
                Reading::RAMP.whole(),
            ),
            _ => panic!("row {i} of {}", Self::ROWS),
        }
    }
    fn live(&self) -> usize {
        Self::GAINS_AT + usize::from(self.bands)
    }
    fn cell(&self, i: usize) -> f64 {
        match i {
            0 => self.cutoff.to_cell(),
            1 => self.shape.to_cell(),
            2 => self.drive.to_unit().to_cell(),
            3 => self.heading.to_cell(),
            i if i < Self::GAINS_AT => self.tail.cell(i - Self::SCALARS),
            i if i < Self::ROWS => self.gains[i - Self::GAINS_AT].to_cell(),
            _ => panic!("cell {i} of {}", Self::ROWS),
        }
    }
    fn put(&mut self, i: usize, cell: f64) {
        match i {
            0 => self.cutoff = Hz::from_cell(cell),
            1 => self.shape = Shape::from_cell(cell),
            2 => self.drive = Drive::held(Db::from_cell(cell)),
            3 => self.heading = Azimuth::from_cell(cell),
            i if i < Self::GAINS_AT => self.tail.put(i - Self::SCALARS, cell),
            i if i < Self::ROWS => self.gains[i - Self::GAINS_AT] = Db::from_cell(cell),
            _ => panic!("put {i} of {}", Self::ROWS),
        }
    }
}

fn rows() -> Vec<Row> {
    (0..Bands::ROWS).map(Bands::row).collect()
}

/// The table names every cell once: scalars, the flattened part's rows with their own ids, and
/// one lane of the array's id per element.
#[test]
fn the_rows_are_the_cells_in_field_order_with_the_ids_the_keys_name() {
    let rows = rows();
    assert_eq!(rows.len(), 9);
    let names: Vec<_> = rows.iter().map(|r| r.name()).collect();
    assert_eq!(
        names,
        [
            "cutoff", "shape", "drive", "heading", "decay", "gains", "gains", "gains", "gains"
        ]
    );
    assert_eq!(rows[0].id(), Bands::CUTOFF.id());
    assert_eq!(rows[4].id(), Tail::DECAY.id());
    for lane in 0..4 {
        assert_eq!(rows[5 + lane].id(), Bands::GAINS.at(lane as u8).id());
        assert_eq!(rows[5 + lane].id().get() & 0xff, lane as u32);
    }
    let ids: HashSet<_> = rows.iter().map(|r| r.id()).collect();
    assert_eq!(ids.len(), rows.len(), "every row has its own id");
    assert_eq!(rows[1].unit(), DeclaredUnit::of::<Shape>());
    assert_eq!(rows[3].unit(), DeclaredUnit::of::<Azimuth>());
    assert!(rows[3].unit().is_circular() && !rows[0].unit().is_circular());
}

/// A row's reading is what the declaration set, flag by flag.
#[test]
fn a_row_carries_its_reading() {
    let rows = rows();
    assert_eq!(rows[0].reading(), Reading::RAMP);
    assert_eq!(rows[0].reading().read(), Read::Ramp);
    assert_eq!(rows[0].reading().valid(), Valid::Finite);
    assert_eq!(rows[0].reading().ring(), Ring::Unstated);
    assert_eq!(rows[1].reading().read(), Read::Whole);
    let drive = rows[2].reading();
    assert_eq!(
        (drive.read(), drive.valid(), drive.ring()),
        (Read::Fast, Valid::NotNan, Ring::LongestAt(40.0))
    );
    assert_eq!(rows[4].reading().ring(), Ring::Never);
}

/// `accepts` is the finite or not-NaN judgement of the reading.
#[test]
fn a_reading_accepts_by_its_valid() {
    let finite = Reading::RAMP;
    let not_nan = Reading::RAMP.not_nan();
    for ok in [-1e300, 0.0, 440.0] {
        assert!(finite.accepts(ok) && not_nan.accepts(ok));
    }
    for inf in [f64::INFINITY, f64::NEG_INFINITY] {
        assert!(!finite.accepts(inf) && not_nan.accepts(inf));
    }
    assert!(!finite.accepts(f64::NAN) && !not_nan.accepts(f64::NAN));
}

/// The flags compose in any order, and each sets only its own word.
#[test]
fn reading_flags_set_only_their_own_field() {
    let base = Reading::RAMP;
    assert_eq!(base.whole().fast().read(), Read::Fast);
    assert_eq!(base.fast().whole().read(), Read::Whole);
    assert_eq!(base.fast().valid(), Valid::Finite);
    assert_eq!(base.no_ring().longest(3.0).ring(), Ring::LongestAt(3.0));
    assert_eq!(base.longest(3.0).no_ring().ring(), Ring::Never);
    assert_eq!(base.not_nan().read(), Read::Ramp);
}

/// Only the first rows are live: the structure field says how many gain bands.
#[test]
fn live_counts_the_rows_in_use() {
    assert_eq!(Bands::new(0).live(), 5);
    assert_eq!(Bands::new(3).live(), 8);
    assert_eq!(Bands::new(4).live(), Bands::ROWS);
}

/// `put` over a template and `cell` read back every row; the template's structure stays.
#[test]
fn cells_flatten_and_assemble_over_a_template() {
    let mut source = Bands::new(3);
    source.cutoff = Hz::new(250.0);
    source.shape = Shape::Notch;
    source.drive = Drive(Db::new(18.0));
    source.heading = Azimuth::new(-90.0);
    source.tail.decay = Seconds::new(7.5);
    source.gains = [Db::new(-3.0), Db::new(1.5), Db::new(0.0), Db::new(12.0)];

    let cells: Vec<f64> = (0..Bands::ROWS).map(|i| source.cell(i)).collect();
    assert_eq!(cells, [250.0, 2.0, 18.0, -90.0, 7.5, -3.0, 1.5, 0.0, 12.0]);

    let mut assembled = Bands::new(2);
    for (i, &cell) in cells.iter().enumerate() {
        assembled.put(i, cell);
    }
    assert_eq!(assembled.bands, 2, "the structure field stays");
    assembled.bands = source.bands;
    assert_eq!(assembled, source);
}

/// A single cell is written alone, and a refused value is held, never left behind: a step past
/// the last is the last, a drive past its range is its end, a bearing keeps its raw.
#[test]
fn put_writes_one_cell_and_holds_what_a_type_cannot_take() {
    let mut value = Bands::new(4);
    let before = value;
    value.put(5 + 2, -12.0);
    assert_eq!(value.gains[2], Db::new(-12.0));
    assert_eq!(
        Bands {
            gains: before.gains,
            ..value
        },
        before
    );
    value.put(1, 99.0);
    assert_eq!(value.shape, Shape::Notch);
    value.put(2, 90.0);
    assert_eq!(value.drive, Drive(Db::new(40.0)));
    value.put(2, -10.0);
    assert_eq!(value.drive, Drive(Db::new(0.0)));
    value.put(3, 190.0);
    assert_eq!(value.heading, Azimuth::new(190.0));
}

/// A row outside the table is a panic, not another row's cell.
#[test]
#[should_panic(expected = "of 9")]
fn a_row_past_the_table_panics() {
    let _ = Bands::row(Bands::ROWS);
}

/// The hand struct's ids are `of` the field names, and its declared ids never collide.
#[test]
fn the_declared_ids_are_the_name_hashes() {
    assert_eq!(Bands::CUTOFF.id(), ParamId::of("cutoff"));
    assert_eq!(Bands::GAINS.at(2).id(), ParamId::of("gains").at(2));
    const _: () = assert!(Tail::IDS.is_distinct());
    assert!(Bands::IDS.is_distinct());
}

/// `Ids` finds a collision between sibling fields, between a field and a part, between two parts
/// and deep in a part; a tree with none is distinct.
#[test]
fn ids_find_a_collision_anywhere_in_the_tree() {
    const A: ParamId = ParamId::of("a");
    const B: ParamId = ParamId::of("b");
    const C: ParamId = ParamId::of("c");
    const D: ParamId = ParamId::of("d");

    const LEAF_A: Ids = Ids::new(&[A], &[]);
    const LEAF_B: Ids = Ids::new(&[B], &[]);
    const LEAF_AB: Ids = Ids::new(&[A, B], &[]);
    const DEEP_A: Ids = Ids::new(&[C], &[LEAF_A]);
    const LANES: Ids = Ids::new(&[A, A.at(3)], &[]);
    const TWICE: Ids = Ids::new(&[A, A], &[]);

    assert!(Ids::new(&[], &[]).is_distinct());
    assert!(Ids::new(&[A, B, C], &[]).is_distinct());
    assert!(Ids::new(&[C], &[LEAF_A, LEAF_B]).is_distinct());
    assert!(Ids::new(&[D], &[DEEP_A, LEAF_B]).is_distinct());

    // Sibling fields.
    assert!(!Ids::new(&[A, A], &[]).is_distinct());
    // A field and a lane of the same name: one hash.
    assert!(!LANES.is_distinct());
    // A part with its own collision.
    assert!(!Ids::new(&[], &[LEAF_B, TWICE]).is_distinct());
    // A field and a part.
    assert!(!Ids::new(&[B], &[LEAF_AB]).is_distinct());
    // Two parts.
    assert!(!Ids::new(&[C], &[LEAF_A, LEAF_AB]).is_distinct());
    // A field against a part's nested part, and a nested part against a sibling part.
    assert!(!Ids::new(&[A], &[DEEP_A]).is_distinct());
    assert!(!Ids::new(&[D], &[DEEP_A, LEAF_A]).is_distinct());
    // The same part flattened twice.
    assert!(!Ids::new(&[], &[Tail::IDS, Tail::IDS]).is_distinct());
}

/// A key is `Copy`, `Eq`, `Hash` and `Debug` whatever its struct and unit are: no bound reaches
/// `D` or `U`, and `D` may be unsized.
#[test]
fn a_key_needs_nothing_of_its_struct_or_unit() {
    struct Bare;
    struct BareUnit;
    let key = ParamKey::<Bare, BareUnit>::of("level");
    let copy = key;
    assert_eq!(key, copy);
    assert_ne!(key, ParamKey::of("other"));
    assert_ne!(key.at(1), key.at(2));
    assert_eq!(key.at(1).at(0), key);
    assert!(format!("{key:?}").starts_with("ParamKey("));
    let set: HashSet<_> = [key, copy, key.at(4)].into_iter().collect();
    assert_eq!(set.len(), 2);

    let unsized_key: ParamKey<dyn Any, Hz> = ParamKey::of("anything");
    let str_key: ParamKey<str, Hz> = ParamKey::of("anything");
    assert_eq!(unsized_key.id(), str_key.id());
}

/// A key's const is its id, usable in a `const` and in a pattern of ids.
#[test]
fn a_key_is_const_and_has_the_name_and_lane_of_its_id() {
    const KEY: ParamKey<Bands, Db> = Bands::GAINS.at(255);
    const ID: ParamId = KEY.id();
    assert_eq!(ID.get() & 0xff, 255);
    assert_eq!(ID.get() >> 8, ParamId::of("gains").get() >> 8);
}

/// `Row::of` is the row of a named unit with no flags, for a hand impl.
#[test]
fn a_unit_row_is_named_and_unflagged() {
    let row = Row::of::<Hz>("cutoff");
    assert_eq!(row.id(), ParamId::of("cutoff"));
    assert_eq!(row.unit(), DeclaredUnit::of::<Hz>());
    assert_eq!(row.reading(), Reading::RAMP);
    assert_eq!(
        row,
        Row::new(
            "cutoff",
            Bands::CUTOFF.id(),
            DeclaredUnit::of::<Hz>(),
            Reading::RAMP
        )
    );
}
