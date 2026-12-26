//! A value shared between a user interface and the audio callback, with its unit in its type.
//!
//! This crate holds value types: a cell that carries one unit-typed value between threads, and
//! the keys and encodings that name it. It holds no DSP or playback logic: smoothing,
//! interpolation and stepping policies belong in the crate that runs them.
//!
//! [`Param<V>`] holds one value, such as a filter cutoff in [`Hz`](tutti_units::Hz), that one
//! thread can change while the audio callback reads it. Reading and writing never block or
//! allocate, so both are safe to do inside the callback. `Param<Hz>` and `Param<Db>` are
//! different types, so a cutoff cannot be given a level. `V` is any [`ParamValue`]: a unit, or a
//! [`Stepped`] value, a switch or a mode that is one of a fixed number of steps
//! (`#[derive(Stepped)]` writes it for an enum), stored as its step index.
//!
//! The value is stored in a shared atomic `f64` cell. [`Param::new`], [`Param::make_unique`] and
//! [`ParamCell::to_unshared`] allocate a cell, so call them away from the audio callback.
//! Cloning a `Param` does not allocate, but it changes a reference count, and dropping the last
//! clone frees the cell, so do both outside the audio callback too. [`Param::to_cell`] returns
//! the shared cell as a [`ParamCell`], which converts to and from an `Arc<AtomicF64>`
//! ([`atomic_float::AtomicF64`], re-exported here as [`atomic_float`]).
//! [`Param::make_unique`] and [`ParamCell::to_unshared`] both give a private copy of the cell
//! that holds the current value; the other holders keep the old one.
//!
//! # What a param's value is
//!
//! - [`ParamValue`] is a type that can be stored in a [`Param`]: a [`Unit`](tutti_units::Unit)
//!   or a [`Stepped`] value, with how it is stored as an `f64`. [`checked_from_cell`](ParamValue::checked_from_cell)
//!   rejects an `f64` that is not a valid value; [`from_cell`](ParamValue::from_cell) reads any
//!   `f64`. An angle is [circular](ParamValue::CIRCULAR).
//! - [`DeclaredUnit`] describes the unit of a param without the unit as a type, for code that
//!   holds params of different units in one list.
//! - [`ParamKey<D, U>`](ParamKey) names one parameter of the type `D`, with its unit `U` in the
//!   type.
//! - [`Controls`] lists the parameters of a struct by name, for code that does not know the struct.
//!   `#[derive(Controls)]` writes it.
//!
//! The crate needs native 64-bit atomics (the cell is an atomic `f64`) and refuses to build for
//! a target without them; the values alone are `tutti-units`'. It is `no_std` with `alloc`
//! (the cell is an `Arc`) and has no `unsafe` code.
//!
//! The unit types in this crate's signatures come from `tutti-units`, which this crate
//! re-exports as [`tutti_units`], so you can name them without adding it to your own
//! `Cargo.toml`. Use the same version if you do add it.
//!
//! # Examples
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
#![deny(missing_docs)]
#![no_std]
#![cfg_attr(docsrs, feature(doc_cfg))]

#[cfg(not(target_has_atomic = "64"))]
compile_error!(
    "tutti-param needs native 64-bit atomics: a param's cell is an atomic f64 that another thread \
     reads. For the values without the sharing, use tutti-units, which builds for this target."
);

extern crate alloc;

mod controls;
mod id;
mod key;
mod param;
mod range;
mod stepped;
mod value;

// `ParamCell`'s conversions name `atomic_float`'s type, so the dependency is part of this
// crate's API.
pub use atomic_float;
pub use controls::{Controls, NamedParam, ParamList};
pub use id::ParamId;
pub use key::ParamKey;
pub use param::{Param, ParamCell};
pub use range::{OutOfRange, ParamRange, RangeError};
pub use stepped::Stepped;
pub use tutti_units;
pub use tutti_units_derive::{Controls, Stepped};
pub use value::{ByStep, ByUnit, DeclaredUnit, Encoding, ParamValue};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
