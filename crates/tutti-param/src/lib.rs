//! Params: the cell a control thread sets and audio code reads, the value a param holds and
//! the typed key that addresses it.
//!
//! # The cell
//!
//! [`Param<V>`] is a parameter one thread sets and audio code reads: a cutoff, a gain, a
//! delay time, a switch, a mode. The value lives in a shared atomic, so the audio thread reads
//! it without a lock, an allocation or a wait, and the value's type is in the param's, so a
//! `Param<Hz>` cannot be given a `Param<Db>`'s value. `V` is any [`ParamValue`]: a unit, or a
//! [`Stepped`] value, a switch or a mode that is one of a fixed number of steps
//! (`#[derive(Stepped)]` writes it for an enum), held as its step index.
//!
//! Creating a cell allocates (`Param::new`, `Param::clone`, [`make_unique`](Param::make_unique)):
//! do it on a control thread. Reads and writes never lock, allocate or wait.
//! [`Param::to_cell`] returns the shared cell as a [`ParamCell`], which converts to and from an
//! [`atomic_float::AtomicF64`], re-exported here as [`atomic_float`]. [`Param::make_unique`] and [`ParamCell::to_unshared`] both give a fresh
//! private cell that holds the current value; the other holders keep the old one.
//!
//! # What a param's value is
//!
//! - [`ParamValue`] is what a param's value is: a [`Unit`](tutti_units::Unit) or a [`Stepped`]
//!   value, and how its cell's `f64` stands for it, a write judged
//!   ([`from_cell_checked`](ParamValue::from_cell_checked)) apart from a cell already held
//!   ([`from_cell`](ParamValue::from_cell)). A bearing is [circular](ParamValue::CIRCULAR).
//! - [`DeclaredUnit`] is a param's unit, erased, for code that holds params of mixed units.
//! - [`ParamKey<D, U>`](ParamKey) is the typed address a type `D` declares for a param in
//!   the unit `U`, a const made from the param's name.
//!
//! The crate needs 64-bit atomics (the cell is an atomic `f64`), is `no_std` with `alloc`
//! (the cell is an `Arc`) and `#![forbid(unsafe_code)]`.
//!
//! ```
//! use tutti_param::Param;
//! use tutti_units::Hz;
//!
//! let cutoff = Param::new(Hz::new(1_000.0)); // setup thread: allocates
//! let on_audio_thread = cutoff.clone(); // shares the cell
//!
//! cutoff.store(Hz::new(2_000.0)); // a knob moves
//! assert_eq!(on_audio_thread.load(), Hz::new(2_000.0)); // the next block reads it
//! ```
//!
//! A mode is a param of its own enum:
//!
//! ```
//! use tutti_param::{Param, Stepped};
//!
//! #[derive(Clone, Copy, Debug, PartialEq, Stepped)]
//! enum Slope {
//!     Gentle,
//!     Steep,
//! }
//!
//! let slope = Param::new(Slope::Gentle);
//! let on_audio_thread = slope.clone();
//! slope.store(Slope::Steep);
//! assert_eq!(on_audio_thread.load(), Slope::Steep);
//! ```
#![forbid(unsafe_code)]
#![no_std]
#![cfg_attr(docsrs, feature(doc_cfg))]

extern crate alloc;

mod key;
mod param;
mod stepped;
mod value;

// `ParamCell`'s conversions name `atomic_float`'s type,
// so the dependency is part of this crate's API.
pub use atomic_float;
pub use key::ParamKey;
pub use param::{Param, ParamCell};
pub use stepped::Stepped;
/// `#[derive(Stepped)]` for a fieldless enum: its steps are its variants in declaration
/// order, whatever their discriminants, and the last variant holds for any index past it.
///
/// A struct, a union, a generic enum, an empty enum and a variant with fields are compile
/// errors that name the type and the reason. The enum must be `Copy`, `PartialEq`, `Send`
/// and `Sync`, which [`Stepped`] requires.
///
/// ```
/// use tutti_param::Stepped;
///
/// #[derive(Clone, Copy, Debug, PartialEq, Stepped)]
/// enum Wave {
///     Sine,
///     Saw,
///     Square,
/// }
///
/// assert_eq!(Wave::COUNT, 3);
/// assert_eq!(Wave::Saw.to_step(), 1);
/// assert_eq!(Wave::from_step(2), Wave::Square);
/// assert_eq!(Wave::from_step(40), Wave::Square); // holds at the last step
/// ```
pub use tutti_param_derive::Stepped;
pub use value::{ByStep, ByUnit, DeclaredUnit, Encoding, ParamValue};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
