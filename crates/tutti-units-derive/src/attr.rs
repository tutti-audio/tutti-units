//! `#[unit(..)]`, read: the abilities a unit lists and its `range(..)`.

use proc_macro2::Span;
use syn::{DeriveInput, Ident, parenthesized, spanned::Spanned};

use crate::abilities::{Ability, NAMES, SerdeArguments};
use crate::range::{self, RangeAttr, refusal};

/// What `#[unit(..)]` states.
pub(crate) struct Spec {
    /// The abilities in the order they are listed, each with where it is written.
    pub(crate) abilities: Vec<(Ability, Span)>,
    pub(crate) range: Option<RangeAttr>,
}

pub(crate) fn parse(input: &DeriveInput) -> syn::Result<Spec> {
    let ty = &input.ident;
    let mut spec = Spec {
        abilities: Vec::new(),
        range: None,
    };
    for attr in input.attrs.iter().filter(|a| a.path().is_ident("unit")) {
        parse_attribute(attr, ty, &mut spec)?;
    }
    Ok(spec)
}

/// One `#[unit(..)]`, merged into `spec`: a type may carry several (one behind a
/// `cfg_attr`), and an ability or `range(..)` repeated across them is refused.
fn parse_attribute(attr: &syn::Attribute, ty: &Ident, spec: &mut Spec) -> syn::Result<()> {
    attr.parse_nested_meta(|meta| {
        let Some(name) = meta.path.get_ident().map(Ident::to_string) else {
            return Err(refusal(meta.path.span(), ty, "expected an ability name or `range(..)`"));
        };
        if name == "range" {
            if spec.range.is_some() {
                return Err(refusal(meta.path.span(), ty, "`range(..)` is given once"));
            }
            spec.range = Some(range::parse(&meta, ty)?);
            return Ok(());
        }
        if name == "Serde" && meta.input.peek(syn::token::Paren) {
            let arguments = parse_serde_arguments(&meta, ty)?;
            if spec.abilities.iter().any(|(had, _)| had.name() == "Serde") {
                return Err(refusal(meta.path.span(), ty, "`Serde` is listed once"));
            }
            spec.abilities.push((Ability::Serde(arguments), meta.path.span()));
            return Ok(());
        }
        let argument = if meta.input.peek(syn::token::Paren) {
            let content;
            parenthesized!(content in meta.input);
            Some(content.parse::<Ident>()?)
        } else {
            None
        };
        let Some(ability) = Ability::named(&name, argument) else {
            return Err(refusal(
                meta.path.span(),
                ty,
                &format!("`{name}` is not an ability (or takes the wrong argument): `range(..)` or one of {NAMES}"),
            ));
        };
        if spec.abilities.iter().any(|(had, _)| had.name() == ability.name()) {
            return Err(refusal(
                meta.path.span(),
                ty,
                &format!("`{name}` is listed once"),
            ));
        }
        spec.abilities.push((ability, meta.path.span()));
        Ok(())
    })
}

/// The inside of `Serde(..)`: `feature = "name"` and `negative_infinity`, each at most once.
fn parse_serde_arguments(
    meta: &syn::meta::ParseNestedMeta<'_>,
    ty: &Ident,
) -> syn::Result<SerdeArguments> {
    const SERDE_ARGUMENTS_MESSAGE: &str =
        "`Serde(..)` takes `feature = \"name\"` and `negative_infinity`";
    let mut arguments = SerdeArguments::default();
    let content;
    parenthesized!(content in meta.input);
    if content.is_empty() {
        return Err(refusal(meta.path.span(), ty, SERDE_ARGUMENTS_MESSAGE));
    }
    while !content.is_empty() {
        let key: Ident = content.parse()?;
        if key == "feature" && arguments.feature.is_none() {
            content.parse::<syn::Token![=]>()?;
            arguments.feature = Some(content.parse()?);
        } else if key == "negative_infinity" && !arguments.negative_infinity {
            if content.peek(syn::Token![=]) {
                return Err(refusal(
                    key.span(),
                    ty,
                    "`negative_infinity` takes no value",
                ));
            }
            arguments.negative_infinity = true;
        } else {
            return Err(refusal(key.span(), ty, SERDE_ARGUMENTS_MESSAGE));
        }
        if !content.is_empty() {
            content.parse::<syn::Token![,]>()?;
        }
    }
    Ok(arguments)
}
