#![doc = include_str!("../README.md")]
//! A tempo map: where beats fall in time.
//!
//! A [`TempoMap`] is an immutable value built on the control side from sorted
//! [`TempoPoint`]s. Each point holds a tempo until the next one
//! ([`Transition::Step`]) or moves to the next one's tempo
//! ([`Transition::RampTime`], tempo linear in time, or
//! [`Transition::RampBeats`], tempo linear in beats). Every query is a binary
//! search (or a hint hit) and a few flops: no allocation, no lock.
//!
//! The map answers the queries that need no rate (beats and seconds). A reader
//! that walks it frame by frame takes a [`TempoView`] ([`TempoMap::view`]): the
//! map, the sample rate and a lookup hint, with the frame queries.
//!
//! Time is [`Seconds`](tutti_units::Seconds), an `f64`, so the map's figures
//! stay exact over hours: a seconds value in this crate is seconds from beat 0.
//!
//! The first point sits at beat 0. Before it the map holds the first tempo, so
//! a count-in has a time. Time signature is not here: it is `MeterMap` in
//! `tutti-music`, and the two crates do not name each other.
//!
//! # The frame is the source of truth
//!
//! The same crate holds the arithmetic between a frame and a beat at one tempo.
//! A [`TimelineSegment`] is the one conversion between them, and
//! [`first_frame_at_or_after`] the one rule for which frame a beat lands on (a
//! beat within [`FRAME_TOLERANCE`] of a frame is on it). A [`FrameClock`] keeps a
//! playhead as an integer frame count and derives its beat in closed form, so a
//! block at a time and a frame at a time read the same beats to the bit; the
//! [`LoopRange`] it wraps at is never empty or reversed.
//!
//! # Ramps as constant-tempo cells
//!
//! A reader that can only follow a constant tempo per stretch of frames takes the
//! map as [`TempoCell`]s on one fixed frame grid ([`CellGrid`]), cut also at the
//! frame of every point ([`TempoView::next_change`]). [`TempoView::chord_cell`] is a
//! pure function of the map, the rate, the absolute frame and the grid, so how a caller
//! splits time into blocks cannot change a cell: the same ramp lands on the same
//! frames at any buffer size. The crate has no way to derive a grid from a block
//! and takes none. Which grid to use, and how a render chunks a large block
//! across cells, is for the caller that renders.
//!
//! # What this crate does not own
//!
//! Meter, notes and timecode: they are `tutti-music`'s, and the two crates do
//! not name each other. It names only `tutti-units` among the workspace crates
//! (its outside dependencies are `libm` and `thiserror`, plus `serde` behind its
//! feature), is `no_std` with `alloc`, and is `#![forbid(unsafe_code)]`.
//!
//! # Features
//!
//! Off by default (`default = []`).
//!
//! - `serde`: `Serialize`/`Deserialize` on `TempoMap` (as its points, read back
//!   through [`TempoMap::new`]), `TempoPoint`, `Transition`, `LoopRange` and
//!   `CellGrid` (read back through their refusing constructors), and
//!   `tutti-units`' `serde` with them.
#![forbid(unsafe_code)]
#![cfg_attr(not(test), no_std)]
#![deny(missing_docs)]
#![cfg_attr(docsrs, feature(doc_cfg))]

extern crate alloc;

mod error;
mod frame_clock;
mod grid;
mod loop_range;
mod map;
mod point;
mod segment;
mod timeline;
mod view;

pub use error::TempoError;
pub use frame_clock::{FrameClock, SegmentOrigin};
pub use grid::{CellGrid, TempoCell, TryFromCellGridError};
pub use loop_range::{LoopRange, TryFromLoopRangeError};
pub use map::TempoMap;
pub use point::{TempoPoint, Transition};
pub use timeline::{FRAME_TOLERANCE, TimelineSegment, beats_per_sample, first_frame_at_or_after};
pub use view::TempoView;
