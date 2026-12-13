//! Easing curves and automation: how a value moves from one value to another over time.
//!
//! A [`Law`] is the shape of a move: linear, held, a power curve, an exponential or a smooth
//! S-curve. A [`Piece`] moves a value from one number to another along a law, and is read at a
//! progress from 0 to 1. A [`Trajectory`] strings pieces along a timeline measured in beats
//! ([`Beat`](tutti_units::Beat)): a list of [`Breakpoint`]s, each with a value and the law used
//! to reach the next, which is how an automation lane (a parameter changing over a song) is
//! stored. [`FadeLaw`] gives the two gains of a crossfade. Evaluating a law never allocates, so
//! it can be done inside an audio callback.
//!
//! The unit types in this crate's signatures come from `tutti-units`, which this crate
//! re-exports as [`tutti_units`], so you can name them without adding it to your own
//! `Cargo.toml`. Use the same version if you do add it.
//!
//! ```
//! use tutti_curve::{Breakpoint, Exponent, Law, Piece, Trajectory};
//! use tutti_units::{Beat, Hz, Normalized};
//!
//! let ease_in = Law::PowerIn(Exponent::new(2.0).unwrap());
//!
//! // A piece from 0 to 8, halfway along a quadratic ease-in.
//! let half = Normalized::new(0.5).unwrap();
//! assert_eq!(Piece::new(0.0, 8.0).with_law(ease_in).value(false, half), 2.0);
//!
//! // The same move over four beats, read at beat 2.
//! let mut lane = Trajectory::new();
//! lane.add_breakpoint(Breakpoint::new(Beat::ZERO, Hz::ZERO).unwrap().with_law(ease_in));
//! lane.add_breakpoint(Breakpoint::new(Beat::new(4.0), Hz::new(1.0)).unwrap());
//! assert_eq!(lane.value_at(Beat::new(2.0)), Some(Hz::new(0.25)));
//! ```
//!
//! # Features
//!
//! Off by default (`default = []`).
//!
//! - `serde`: `Serialize`/`Deserialize` on `Law`, `Exponent` and `Curvature` (read back through
//!   their checks), `FadeLaw`, `Piece`, `Breakpoint` and `Trajectory` (read back through
//!   [`Trajectory::add_breakpoint`], so the points are in order), and `tutti-units`' `serde`
//!   with them.
#![forbid(unsafe_code)]
#![cfg_attr(not(test), no_std)]
#![deny(missing_docs)]
#![cfg_attr(docsrs, feature(doc_cfg))]

extern crate alloc;

mod fade;
mod frame_progress;
mod law;
mod parameter;
mod piece;
mod trajectory;

pub use tutti_units;

pub use fade::{FADE_DURATION, FadeLaw, fade_frames};
pub use frame_progress::FrameProgress;
pub use law::Law;
pub use parameter::{Curvature, Exponent};
pub use piece::Piece;
pub use trajectory::{Breakpoint, Trajectory};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
