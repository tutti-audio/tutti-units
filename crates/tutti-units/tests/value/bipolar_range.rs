//! `Bipolar` keeps the range-checked contract: `new`, `TryFrom`, `of` and serde agree.
#![cfg(feature = "serde")]

use crate::range_contract::{RangeContract, check_range_contract, check_range_serde};
use tutti_units::Bipolar;

/// A bipolar amount is within `-1..=1`, and NaN and the infinities are refused.
#[test]
fn bipolar_keeps_the_range_contract() {
    let c = RangeContract {
        new: Bipolar::new,
        get: Bipolar::get,
        of: Some(Bipolar::of),
        valid: &[-1.0, -0.5, 0.0, 0.25, 1.0],
        invalid: &[-1.001, 1.001, f64::NAN, f64::INFINITY, f64::NEG_INFINITY],
    };
    check_range_contract(&c);
    check_range_serde(&c);
}
