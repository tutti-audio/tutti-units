//! The value types' range contracts, and the trait impls each domain carries, one file per domain
//! (`derive` holds the checks of `#[derive(Unit)]` itself).

use tutti_test_support::range_contract;

mod clock;
mod control;
mod convert;
mod derive;
mod effects;
mod finite;
mod frequency;
mod latency;
mod level;
mod level_serde;
mod phase;
mod pitch;
mod position;
mod positive;
mod space;
mod stereo;
mod tempo;
mod time;
mod units;
