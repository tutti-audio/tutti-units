//! The tempo map's analytic figures and its cell grid, and
//! the audio-thread calls' allocation gate. The binary installs `AllocDisabler`,
//! so an allocation inside an `assert_no_alloc` closure aborts.

#[global_allocator]
static ALLOC: assert_no_alloc::AllocDisabler = assert_no_alloc::AllocDisabler;

#[path = "../common/mod.rs"]
mod common;

mod analytic;
mod cells;
mod no_alloc;
#[cfg(feature = "serde")]
mod serde;
