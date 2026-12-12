//! `ParamKey`: the typed address of a param.

use std::any::Any;
use std::collections::HashSet;

use tutti_param::ParamKey;
use tutti_units::{Db, Hz, ParamId};

/// A key is `Copy`, `Eq`, `Hash` and `Debug` whatever its type and unit are: no bound reaches
/// `D` or `U`, and `D` may be unsized.
#[test]
fn a_key_needs_nothing_of_its_type_or_unit() {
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

/// A key's const is its id, usable in a `const`, with the lane in the low byte.
#[test]
fn a_key_is_const_and_has_the_name_and_lane_of_its_id() {
    struct Bands;
    const KEY: ParamKey<Bands, Db> = ParamKey::<Bands, Db>::of("gains").at(255);
    const ID: ParamId = KEY.id();
    assert_eq!(ID.get() & 0xff, 255);
    assert_eq!(ID.get() >> 8, ParamId::of("gains").get() >> 8);
}
