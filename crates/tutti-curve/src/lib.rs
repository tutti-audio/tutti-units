//! Easing curves and automation: how a value moves between points over time.
//!
//! A [`Law`] is a function `g` of progress `t` in `[0, 1]` with `g(0) = 0` and `g(1) = 1`: how a
//! value moves between two endpoints. It is a closed set of seven (linear, hold, power in, power
//! out, power in-out, exponential, smootherstep), one `Copy` value a few words long, so a segment
//! carries one without an `Arc<dyn _>` and a real-time callback can evaluate it without allocating.
//! A power law's [`Exponent`] and an exponential's [`Curvature`] are checked types that refuse
//! what the law cannot evaluate.
//!
//! A [`Piece`] is a value moving from one endpoint to another along a `Law`, read at a progress.
//! A [`Trajectory`] is breakpoints on a beat axis ([`Beat`](tutti_units::Beat)), each with a value
//! in the unit the trajectory automates and the `Law` of the piece it starts, read at a beat:
//! the least an automation lane needs. Before the first breakpoint and from the last on the
//! value is that breakpoint's; a bearing ([`Unit::CIRCULAR`](tutti_units::Unit::CIRCULAR))
//! moves the short way round.
//!
//! A [`FadeLaw`] is the gain pair of a fade between two signals ([`FadeLaw::EqualAmplitude`] for
//! signals in phase, [`FadeLaw::EqualPower`] for signals that are not), and [`DECLICK`] is the
//! length in time of a fade; [`declick_frames`] turns it into frames at a rate. A ramp, continuous
//! interpolation chained block after block, is a linear [`Piece`] read at `(k + 1) / n` for frame `k` of `n`.
//! A [`FrameProgress`] is how far a move of some frames has got, the counter a glide steps.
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
//! lane.add_breakpoint(Breakpoint::new(Beat::new(0.0), Hz::new(0.0)).unwrap().with_law(ease_in));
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

pub use fade::{DECLICK, FadeLaw, declick_frames};
pub use frame_progress::FrameProgress;
pub use law::Law;
pub use parameter::{Curvature, Exponent, TryFromCurvatureError, TryFromExponentError};
pub use piece::Piece;
pub use trajectory::{Breakpoint, Trajectory};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
