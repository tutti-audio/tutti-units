//! Test helpers shared by this repository's crates, as a dev-dependency only.
//!
//! [`range_contract`] checks that a range-checked type keeps the contract every one of them
//! states: `new` is a checked constructor, `get`, `TryFrom` and `Into` agree with it, and the
//! serde form is the bare raw.
#![forbid(unsafe_code)]

pub mod range_contract;
