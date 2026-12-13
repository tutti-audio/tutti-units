//! A tempo map: converts between beats, seconds and audio frames when the tempo changes.
//!
//! A [`TempoMap`] is a list of [`TempoPoint`]s. At each point the tempo changes to a new value
//! instantly ([`Transition::Step`]), or glides to the next point's tempo
//! ([`Transition::RampTime`], tempo changing in proportion to time, or
//! [`Transition::RampBeats`], tempo changing in proportion to beats). Building a map allocates;
//! asking it a question does not. A beat is a quarter note, as in `tutti-units`.
//!
//! Converting between beats and seconds needs only the map. Converting to or from frames also
//! needs a sample rate, so you take a [`TempoView`] from [`TempoMap::view`].
//!
//! Seconds are [`Seconds`](tutti_units::Seconds), an `f64`, so figures stay exact over hours:
//! a seconds value in this crate is the time since beat 0. The first point is at beat 0, and
//! before it the map holds the first tempo, so a count-in has a time. Time signatures are not
//! here: they are `MeterMap` in `tutti-music`, and the two crates do not depend on each other.
//!
//! The unit types in this crate's signatures come from `tutti-units`, which this crate
//! re-exports as [`tutti_units`], so you can name them without adding it to your own
//! `Cargo.toml`. Use the same version if you do add it.
//!
//! ```
//! use tutti_tempo::{TempoMap, TempoPoint};
//! use tutti_units::{Beat, Bpm, Frame, SampleRate, Seconds};
//!
//! // 120 BPM for four beats, then 180.
//! let map = TempoMap::new([
//!     TempoPoint::step(Beat::ZERO, Bpm::new(120.0).unwrap()),
//!     TempoPoint::step(Beat::new(4.0), Bpm::new(180.0).unwrap()),
//! ])?;
//! assert_eq!(map.seconds_at(Beat::new(4.0)), Seconds::new(2.0));
//! let mut view = map.view(SampleRate::HZ_48000);
//! // 2 s of 120 BPM, then a beat at 180 BPM (one third of a second).
//! assert_eq!(view.frame_at_or_after(Beat::new(5.0)), Frame::new(112_000));
//! # Ok::<(), tutti_tempo::TempoError>(())
//! ```
//!
//! # Tempo and meter together
//!
//! A tempo map places a beat on a frame and a meter map names the bar that beat is in; the two
//! crates do not name each other, so the program joins them. This is a beat at a frame and as
//! `bar.beat`:
//!
//! ```
//! use tutti_music::{MeterChange, MeterMap, TimeSignature};
//! use tutti_tempo::{TempoMap, TempoPoint};
//! use tutti_units::{Beat, Bpm, Frame, SampleRate};
//!
//! let tempo = TempoMap::new([TempoPoint::step(Beat::ZERO, Bpm::new(120.0).unwrap())])?;
//! // 4/4 for two bars, then 3/4 from beat 8.
//! let meter = MeterMap::new([
//!     MeterChange::new(Beat::ZERO, TimeSignature::from_numbers(4, 4).unwrap()),
//!     MeterChange::new(Beat::new(8.0), TimeSignature::from_numbers(3, 4).unwrap()),
//! ])
//! .unwrap();
//!
//! let beat = Beat::new(9.5);
//! let frame = tempo.view(SampleRate::HZ_48000).frame_at_or_after(beat);
//! assert_eq!(frame, Frame::new(228_000)); // 24 000 frames a beat at 120 BPM, 48 kHz
//!
//! let position = meter.bar_at(beat);
//! assert_eq!(format!("{}.{}", position.bar, position.beat_in_bar), "3.2"); // a beat and a half into bar 3
//! # Ok::<(), tutti_tempo::TempoError>(())
//! ```
//!
//! # Counting frames without drift
//!
//! A [`FrameClock`] is a playhead that stores a whole number of frames and computes the beat
//! from the count each time, so it does not accumulate rounding error: a block at a time and a
//! frame at a time read the same beats, bit for bit. [`TempoSegment`] converts between frames
//! and beats at one fixed tempo. [`first_frame_at_or_after`] says which frame a beat falls on
//! (a beat within [`FRAME_TOLERANCE`] of a frame is on it). A [`FrameClock`] can loop: given a
//! [`LoopRange`](tutti_units::LoopRange), a loop between two beats, [`FrameClock::advance`]
//! jumps back to the loop's start when it reaches the loop's end. A `LoopRange` is never empty
//! or reversed.
//!
//! # Ramps as constant-tempo cells
//!
//! A consumer that can only play a constant tempo (a delay line, a sequencer) can read a ramp
//! as a series of short [`TempoCell`]s, each with one tempo. [`TempoView::cell_at`] cuts a cell
//! at every multiple of a grid size you choose (in frames) and at the frame of every point of
//! the map ([`TempoView::next_change`]), so the cells do not depend on how you split audio into
//! blocks: the same ramp gives the same cells at any buffer size.
//!
//! # Features
//!
//! Off by default (`default = []`). The crate is `no_std` with `alloc` and has no `unsafe`
//! code.
//!
//! - `serde`: `Serialize`/`Deserialize` on `TempoMap` (as its points, read back
//!   through [`TempoMap::new`]), `TempoPoint` and `Transition`, and
//!   `tutti-units`' `serde` with them.
#![forbid(unsafe_code)]
#![cfg_attr(not(test), no_std)]
#![deny(missing_docs)]
#![cfg_attr(docsrs, feature(doc_cfg))]

extern crate alloc;

mod error;
mod frame_clock;
mod grid;
mod map;
mod point;
mod segment;
mod tempo_segment;
mod view;

pub use tutti_units;

pub use error::TempoError;
pub use frame_clock::{FrameClock, SegmentOrigin};
pub use grid::TempoCell;
pub use map::TempoMap;
pub use point::{TempoPoint, Transition};
pub use tempo_segment::{FRAME_TOLERANCE, TempoSegment, first_frame_at_or_after};
pub use view::TempoView;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
