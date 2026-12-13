//! Test helpers shared by this repository's crates, as a dev-dependency only.
//!
//! A range-checked type is one whose constructor returns `None` for a value it cannot hold.
//! [`range_contract`] checks that such a type behaves as every one of them does in this
//! repository: `new` is a checked constructor, `get`, `TryFrom` and `Into` agree with it, and the
//! serde form is the bare number. "Raw" in this crate means the plain number (such as an `f64`)
//! that the type wraps.
#![forbid(unsafe_code)]

pub mod range_contract;
