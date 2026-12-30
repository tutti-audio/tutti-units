//! Settings that one thread changes while the audio callback reads them.
//!
//! The *audio callback* is the function a sound card calls again and again for the next piece of
//! sound. It must never wait. A [`Param`] is a value, such as a filter's cutoff, that a knob can
//! change while the callback reads it, without a lock. Its unit is part of its type, so a frequency
//! cannot be given a level.
//!
//! # Quick start
//!
//! A knob moves, and the audio side reads the new cutoff:
//!
//! ```
//! use tutti_param::Param;
//! use tutti_param::tutti_units::Hz;
//!
//! let cutoff = Param::new(Hz::new(1_000.0));
//! let on_audio_thread = cutoff.clone(); // the same value, not a copy
//!
//! cutoff.store(Hz::new(2_000.0));
//! assert_eq!(on_audio_thread.load(), Hz::new(2_000.0));
//! ```
//!
//! A switch or a mode works the same way, with an enum of your own:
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
//! slope.store(Slope::Steep);
//! assert_eq!(slope.load(), Slope::Steep);
//! ```
//!
//! # Which type should you use?
//!
//! To hold a value:
//!
//! - [`Param`]: one value with its unit.
//! - [`ParamCell`]: the same value as a bare number, for a list that mixes units.
//! - [`bank`](bank()): many cells of which a reader learns which were written, such as the
//!   thousands of parameters of a device or a plugin.
//!
//! To have one value under two names, such as a knob of an instrument that is also a knob of a
//! filter inside it, use [`Param::share_with`]. To change a value only if nobody else has since
//! you read it, use [`ParamCell::store_if_unchanged`], which a cell of a bank refuses.
//!
//! To name a parameter:
//!
//! - [`ParamKey`]: a name that knows which unit it takes.
//! - [`ParamId`]: the number a plugin format uses for it.
//!
//! To work with parameters you did not write:
//!
//! - [`Controls`]: lists a struct's parameters by name, for a generic editor or a saved project.
//! - [`ParamRange`]: the lowest and highest value of a parameter, known only while the program
//!   runs.
//! - [`DeclaredUnit`]: the unit of a parameter, as a value.
//!
//! # What can be a parameter
//!
//! A [`ParamValue`] is either a unit, such as [`Hz`](tutti_units::Hz), or a [`Stepped`] value. A
//! stepped value has a fixed number of states, numbered from 0.
//!
//! Either way it is stored as one 64-bit floating point number (`f64`).
//!
//! # Real-time use
//!
//! A new value takes effect at once. If a jump would be heard as a click, smooth it in the code
//! that makes the sound.
//!
//! [`Param::load`] and [`Param::store`] never lock, wait or allocate.
//!
//! [`Param::new`], [`Param::make_unique`] and [`ParamCell::to_unshared`] allocate. Cloning and
//! dropping count the holders of a value, and dropping the last one frees it. Do all of these
//! outside the audio callback.
//!
//! # Unit types
//!
//! The units come from `tutti-units`, re-exported here as [`tutti_units`]. If you also add it to
//! your `Cargo.toml`, use the same version.
//!
//! # Crate features
//!
//! - `notify` (off by default): a write to a cell of a bank can wake its reader, through
//!   `tutti-rt-notify`. It needs `std`.
//! - `serde` (off by default): `Serialize` and `Deserialize` for [`ParamId`], [`ParamRange`] and
//!   the types of [`tutti_units`].
//!
//! Without `notify` the crate is `no_std`. It needs `alloc` and native 64-bit atomics, and has no
//! `unsafe` code.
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
#[cfg(feature = "notify")]
extern crate std;

mod bank;
mod controls;
mod id;
mod key;
mod param;
mod range;
mod share;
mod stepped;
mod sync;
mod value;

pub use bank::{ParamBank, ParamWrites, Stamp, bank};
pub use controls::{Controls, NamedParam, ParamList};
pub use id::ParamId;
pub use key::ParamKey;
pub use param::{Param, ParamCell};
pub use range::{OutOfRange, ParamRange, RangeError};
pub use share::{BankCellError, SeenValue, ShareError};
pub use stepped::Stepped;
pub use tutti_units;
pub use tutti_units_derive::{Controls, Stepped};
pub use value::{ByStep, ByUnit, DeclaredUnit, Encoding, ParamValue};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
