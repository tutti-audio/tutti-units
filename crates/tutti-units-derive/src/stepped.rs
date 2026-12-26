//! `#[derive(Stepped)]`.

use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::ext::IdentExt;
use syn::{Data, DeriveInput, Fields, spanned::Spanned};

#[cfg(test)]
mod tests;

pub(crate) fn expand(input: TokenStream2) -> syn::Result<TokenStream2> {
    let input: DeriveInput = syn::parse2(input)?;
    let ty = &input.ident;
    let names: Vec<&syn::Ident> = fieldless_variants(&input, "Stepped", "step index")?
        .into_iter()
        .map(|v| &v.ident)
        .collect();
    let count = u32::try_from(names.len()).expect("an enum has fewer than 2^32 variants");
    let steps: Vec<u32> = (0..count).collect();
    let texts = names.iter().map(|name| name.unraw().to_string());
    // The last variant is the catch-all: an index past the count holds at the last step.
    let (last, rest) = names
        .split_last()
        .expect("`fieldless_variants` refuses an empty enum");
    let rest_steps = &steps[..rest.len()];
    let param = param_crate();
    Ok(quote! {
        impl #param::Stepped for #ty {
            const COUNT: u32 = #count;
            const NAMES: &'static [&'static str] = &[#(#texts),*];

            fn to_step(self) -> u32 {
                match self {
                    #(#ty::#names => #steps,)*
                }
            }

            fn from_step(index: u32) -> Self {
                match index {
                    #(#rest_steps => #ty::#rest,)*
                    _ => #ty::#last,
                }
            }
        }
    })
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
pub(crate) fn param_crate() -> TokenStream2 {
    quote!(::tutti_param)
}
