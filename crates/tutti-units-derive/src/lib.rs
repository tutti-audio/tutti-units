//! `#[derive(Ranged)]`, re-exported by [`tutti-units`](https://docs.rs/tutti-units).
//!
//! Add `tutti-units` and derive through it; do not depend on this crate directly. The code the
//! derive writes names `::tutti_units` and `::core`, so the deriving crate needs only
//! `tutti-units` (named exactly that).
//!
//! The derive is documented at [`tutti_units::Ranged`](https://docs.rs/tutti-units/latest/tutti_units/derive.Ranged.html).
#![forbid(unsafe_code)]

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;

/// Writes a range-checked type's `new`, const `of`, `get`, `TryFrom<Raw>`, `From<Self> for Raw`
/// and refused-raw error (with its `Display` and `Error` impls), and `tutti_units::Quantity`
/// over an `f64` raw.
///
/// It is written on a tuple struct `Name(Raw)` with one private field and no generics. The
/// type derives `Clone`, `Copy`, `Debug` and `PartialEq` beside `Ranged` (`get` takes `self`
/// by value, which needs `Copy`), and `Eq`, `Hash`, `PartialOrd` and serde where it wants
/// them; the derive adds its traits to the error struct only. `error = Err` names the error
/// struct `Err(pub Raw)` (`Eq` exactly when the raw is a primitive integer). The range is one
/// of three forms:
///
/// - `what = "..", valid = |raw| expr`: the range's words (`"within 1..=8"`: the error reads
///   "`9` is not within 1..=8") and the predicate, a `const` expression over the raw named by
///   the closure's parameter, which a NaN or an infinity must fail.
/// - `min = a, max = b, neutral = n`: a closed `f64` interval written as float literals or the
///   path `f64::MAX` (the error reads "within 0..=f64::MAX"). It adds `pub const MIN`, `MAX`
///   and `NEUTRAL` (the value a NaN reads), `Unit` (and its `Quantity`), the const
///   `min`, `max` and `clamp`, `PartialOrd`, `Display`, `Default` at `NEUTRAL`, and `Neg` when `min == -max`. An `f64` raw never holds negative
///   zero: `new` and the interval's `clamped` store `raw + 0.0`, so a -0.0 is accepted and
///   held as +0.0.
/// - `bits = W`: the range `0..=(1 << W) - 1` of an unsigned integer raw. It adds
///   `pub const MAX` and `pub const fn masked`, and a signed raw or a `W` as wide as the
///   integer does not compile.
///
/// The code it writes names `::core` and the units crate (spelled once, in `units_crate`),
/// which the deriving crate depends on. An enum, a union, a named-field, unit or multi-field
/// struct, a generic type, a public field, a missing or repeated attribute and a `bits` that
/// is not narrower than its integer are compile errors that name the type and the reason.
#[proc_macro_derive(Ranged, attributes(ranged))]
pub fn derive_ranged(input: TokenStream) -> TokenStream {
    ranged::expand(input.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// The units crate's path as derived code names it: the one place the derive spells the
/// crate that owns `Quantity`.
fn units_crate() -> TokenStream2 {
    quote!(::tutti_units)
}

mod ranged;

#[cfg(test)]
mod tests;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
