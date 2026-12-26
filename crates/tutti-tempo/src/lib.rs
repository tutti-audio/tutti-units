//! Finds where each beat of a piece of music falls in time, when the tempo changes.
//!
//! The *tempo* is the speed of music in beats per minute. A *beat* is the pulse you tap your foot
//! to, and here it is a quarter note. A *tempo map* is the list of a piece's tempo changes.
//!
//! With a [`TempoMap`] you can turn a beat into seconds or into audio frames, and back. A *frame*
//! is one time step of audio: one sample for each channel. At 48 000 Hz there are 48 000 frames in
//! a second.
//!
//! # Quick start
//!
//! The music plays at 120 beats per minute for four beats, then at 180:
//!
//! ```
//! use tutti_tempo::{TempoMap, TempoPoint};
//! use tutti_tempo::tutti_units::{Beat, Bpm, Frame, SampleRate, Seconds};
//!
//! let map = TempoMap::new([
//!     TempoPoint::step(Beat::ZERO, Bpm::new(120.0).unwrap()),
//!     TempoPoint::step(Beat::new(4.0), Bpm::new(180.0).unwrap()),
//! ])?;
//! assert_eq!(map.seconds_at(Beat::new(4.0)), Seconds::new(2.0));
//!
//! let mut view = map.view(SampleRate::HZ_48000);
//! // 2 s at 120, then one beat of a third of a second.
//! assert_eq!(view.frame_at_or_after(Beat::new(5.0)), Frame::new(112_000));
//! # Ok::<(), tutti_tempo::TempoError>(())
//! ```
//!
//! # Which type should you use?
//!
//! For a piece of music whose tempo may change:
//!
//! - [`TempoMap`]: beats and seconds. It is made of [`TempoPoint`]s.
//! - [`TempoView`]: the same map at one sample rate, for questions in frames.
//!
//! For one fixed tempo:
//!
//! - [`TempoSegment`]: frames and beats, without a map.
//! - [`first_frame_at_or_after`]: the frame on which something between two frames happens.
//!
//! For code that can only play one tempo at a time, such as a delay or a sequencer:
//!
//! - [`TempoCell`]: a short stretch of frames with one tempo, from [`TempoView::cell_at`].
//!
//! # Changes of tempo
//!
//! At each point the tempo jumps to a new value, or glides towards the next point's tempo.
//! A *ramp* is such a glide; [`Transition`] lists the two kinds.
//!
//! The first point is at beat 0. Before it the first tempo applies, so the clicks that count the
//! players in have a time too.
//!
//! # Playing in order
//!
//! Audio code asks about frames that follow each other. A [`TempoView`] remembers where it last
//! looked, which makes this cheap, and it never allocates. Building a map does.
//!
//! The crate does not keep a playhead, the count of where playback is. Your player keeps that.
//!
//! # Tempo and meter together
//!
//! The *meter*, or time signature, says how beats group into bars. A `MeterMap` from `tutti-music`
//! names the bar a beat is in, and a tempo map says on which frame it is:
//!
//! ```
//! use tutti_music::{MeterChange, MeterMap, TimeSignature};
//! use tutti_tempo::{TempoMap, TempoPoint};
//! use tutti_units::{Beat, Bpm, Frame, SampleRate};
//!
//! let tempo = TempoMap::new([TempoPoint::step(Beat::ZERO, Bpm::new(120.0).unwrap())])?;
//! // Two bars of four beats (4/4), then bars of three (3/4) from beat 8.
//! let meter = MeterMap::new([
//!     MeterChange::new(Beat::ZERO, TimeSignature::from_numbers(4, 4).unwrap()),
//!     MeterChange::new(Beat::new(8.0), TimeSignature::from_numbers(3, 4).unwrap()),
//! ])
//! .unwrap();
//!
//! let beat = Beat::new(9.5);
//! let frame = tempo.view(SampleRate::HZ_48000).frame_at_or_after(beat);
//! assert_eq!(frame, Frame::new(228_000)); // 24 000 frames a beat
//!
//! let position = meter.bar_at(beat);
//! // A beat and a half into bar 3.
//! assert_eq!(format!("{}.{}", position.bar, position.beat_in_bar), "3.2");
//! # Ok::<(), tutti_tempo::TempoError>(())
//! ```
//!
//! # Unit types
//!
//! Beats, tempos and frames are types from `tutti-units`, re-exported here as [`tutti_units`].
//! If you also add it to your `Cargo.toml`, use the same version. Times are
//! [`Seconds`](tutti_units::Seconds) since beat 0, in `f64`, so they stay precise over hours.
//!
//! # Crate features
//!
//! - `serde` (off by default): `Serialize` and `Deserialize` for [`TempoMap`], [`TempoPoint`],
//!   [`Transition`], [`TempoSegment`] and [`TempoCell`]. A map is saved as its points and read back
//!   through [`TempoMap::new`].
//!
//! The crate is `no_std`, needs `alloc` and has no `unsafe` code.
#![forbid(unsafe_code)]
#![cfg_attr(not(test), no_std)]
#![deny(missing_docs)]
#![cfg_attr(docsrs, feature(doc_cfg))]

extern crate alloc;

mod error;
mod grid;
mod map;
mod point;
mod segment;
mod tempo_segment;
mod view;

pub use tutti_units;

pub use error::TempoError;
pub use grid::TempoCell;
pub use map::TempoMap;
pub use point::{TempoPoint, Transition};
pub use tempo_segment::{FRAME_TOLERANCE, TempoSegment, first_frame_at_or_after};
pub use view::TempoView;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
