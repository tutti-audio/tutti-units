//! `CellGrid` keeps the range-checked contract: `new` refuses, `TryFrom` and
//! serde agree with it.
#![cfg(feature = "serde")]

use tutti_tempo::{CellGrid, TryFromCellGridError};
use tutti_test_support::range_contract::{RangeContract, check_range_contract, check_range_serde};

#[test]
fn a_grid_is_never_zero() {
    let c = RangeContract {
        new: CellGrid::new,
        get: CellGrid::get,
        valid: &[1, 64, 128, 512, u64::MAX],
        invalid: &[0],
    };
    check_range_contract(&c);
    check_range_serde(&c);
    assert_eq!(CellGrid::try_from(0), Err(TryFromCellGridError(0)));
    assert!(TryFromCellGridError(0).to_string().contains('0'));
}
