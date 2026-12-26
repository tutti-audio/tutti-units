//! Test helpers for the crates of this repository, used as a dev-dependency.
//!
//! They check that a number type refuses the values it should. "Raw" here means the plain number,
//! such as an `f64`, that a type wraps.
//!
//! - [`range_contract`] is for a type with a range: its constructor returns `None` outside it.
//! - [`finite_contract`] is for a type whose `new` takes any number. Its `finite` constructor and
//!   its serde form refuse NaN and infinity.
#![forbid(unsafe_code)]

pub mod finite_contract;
pub mod range_contract;
