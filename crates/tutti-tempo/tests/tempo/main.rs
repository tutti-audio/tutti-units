//! The tempo map's analytic figures, its cell grid and its range contract, and
//! the audio-thread calls' allocation gate. The binary installs `AllocDisabler`,
//! so an allocation inside an `assert_no_alloc` closure aborts.

#[global_allocator]
static ALLOC: assert_no_alloc::AllocDisabler = assert_no_alloc::AllocDisabler;

#[path = "../common/mod.rs"]
mod common;

mod analytic;
mod cells;
mod no_alloc;
mod range;
#[cfg(feature = "serde")]
mod range_contract;
#[cfg(feature = "serde")]
mod serde;
