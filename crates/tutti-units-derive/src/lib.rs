//! `#[derive(Unit)]`, re-exported by [`tutti-units`](https://docs.rs/tutti-units).
//!
//! Add `tutti-units` and derive through it; do not depend on this crate directly. The code the
//! derive writes names `::tutti_units` and `::core`, so the deriving crate needs only
//! `tutti-units` (named exactly that).
//!
//! The derive is documented at [`tutti_units::Unit`](https://docs.rs/tutti-units/latest/tutti_units/derive.Unit.html).
#![forbid(unsafe_code)]

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;

/// Writes a unit's impls from its `#[unit(..)]` list: a float quantity's `new`, `get`,
/// `Quantity`, `Unit` and `Display`, the abilities it names, or, with `range(..)`, a
/// range-checked type's constructor and refused-raw error.
///
/// It is written on a tuple struct `Name(Raw)` with one private field and no generics. The
/// struct lists its own `Clone`, `Copy`, `Debug` and `PartialEq` (and an integer's `Default`,
/// `Eq`, `PartialOrd`, `Ord` and `Hash`) beside `Unit`: a derive cannot add derives to its own
/// struct, and the list keeps the struct honest about what it is.
///
/// The grammar is one attribute, `#[unit(item, ..)]`, whose items are the abilities and
/// `range(..)`:
///
/// - `Default`, `Ordered`, `Bounded`, `Additive`, `Signed`, `Scalable`, `Ratio`, `Modular`,
///   `Affine(Dur)`: the algebra of an `f64` quantity.
/// - `Counted`, `Saturating`: a count's `ZERO`, `new`, `get` and saturating sum (an integer raw).
/// - `Serde`, `Atomic`: `Serialize`/`Deserialize` (behind the deriving crate's `serde`
///   feature; a range-checked type reads back through `TryFrom<Raw>`) and `AtomicWord`/`Count`,
///   which name `serde` and `tutti-rt-atomic-cell`, so only a crate that depends on them lists them.
/// - `range(error = Err, what = "..", valid = |raw| expr)`, `range(error = Err, min = a, max =
///   b, neutral = n)` or `range(error = Err, bits = W)`: the range-checked forms. No other
///   ability is written beside `range(..)` but `Serde` and `Atomic`.
///
/// The code it writes names `::core` and `::tutti_units`. The grammar's full account, with
/// examples, is on the re-export in `tutti-units`.
#[proc_macro_derive(Unit, attributes(unit))]
pub fn derive_unit(input: TokenStream) -> TokenStream {
    unit::expand(input.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// The units crate's path as derived code names it: the one place the derive spells the
/// crate that owns `Quantity`.
fn units_crate() -> TokenStream2 {
    quote!(::tutti_units)
}

mod abilities;
mod attr;
mod range;
mod unit;

#[cfg(test)]
mod tests;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
