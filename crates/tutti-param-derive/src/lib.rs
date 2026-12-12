//! `#[derive(Stepped)]`, re-exported by [`tutti-param`](https://docs.rs/tutti-param).
//!
//! Add `tutti-param` and derive through it; do not depend on this crate directly. The code the
//! derive writes names `::tutti_param`, so the deriving crate depends on `tutti-param` (named
//! exactly that).
//!
//! The derive is documented at [`tutti_param::Stepped`](https://docs.rs/tutti-param/latest/tutti_param/derive.Stepped.html).
#![forbid(unsafe_code)]

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::{Data, DeriveInput, Fields, spanned::Spanned};

/// Implements `tutti_param::Stepped` for a fieldless enum: its steps are its variants in
/// declaration order, whatever their discriminants.
///
/// A struct, a union, a generic enum, an empty enum and a variant with fields are compile
/// errors that name the type and the reason. The enum must be `Copy`, `PartialEq`, `Send` and
/// `Sync`, which `Stepped` requires. The last variant is the catch-all: a step index past
/// the count decodes to it.
#[proc_macro_derive(Stepped)]
pub fn derive_stepped(input: TokenStream) -> TokenStream {
    stepped::expand(input.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// The variants of a fieldless, non-generic, non-empty enum, in declaration order; else an
/// error naming the type, `derive` and what `noun` the derive writes for it.
fn fieldless_variants<'a>(
    input: &'a DeriveInput,
    derive: &str,
    noun: &str,
) -> syn::Result<Vec<&'a syn::Variant>> {
    let ty = &input.ident;
    let Data::Enum(data) = &input.data else {
        return Err(syn::Error::new(
            ty.span(),
            format!("`{ty}` cannot derive {derive}: only a fieldless enum has a {noun}"),
        ));
    };
    if !input.generics.params.is_empty() {
        return Err(syn::Error::new(
            input.generics.span(),
            format!("`{ty}` cannot derive {derive}: a generic enum has no one {noun} encoding"),
        ));
    }
    if data.variants.is_empty() {
        return Err(syn::Error::new(
            ty.span(),
            format!("`{ty}` cannot derive {derive}: an enum with no variant has no {noun}"),
        ));
    }
    if let Some(variant) = data
        .variants
        .iter()
        .find(|v| !matches!(v.fields, Fields::Unit))
    {
        let name = &variant.ident;
        return Err(syn::Error::new(
            variant.span(),
            format!("`{ty}` cannot derive {derive}: variant `{name}` has fields"),
        ));
    }
    Ok(data.variants.iter().collect())
}

/// The parameter crate's path as derived code names it: the one place the derive spells the
/// crate that owns `Stepped`.
fn param_crate() -> TokenStream2 {
    quote!(::tutti_param)
}

mod stepped;

#[cfg(test)]
mod tests;
