//! `#[derive(Unit)]`: reads the struct and its `#[unit(..)]`, then writes what they name.

use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::{Data, DeriveInput, Fields, Ident, Type, Visibility, spanned::Spanned};

use crate::abilities::{self, Ability};
use crate::attr::{self, Spec};
use crate::range::{self, refusal};

/// The struct a derive is written on: its name and its one private field's type.
#[derive(Clone, Copy)]
pub(crate) struct Target<'a> {
    pub(crate) ty: &'a Ident,
    pub(crate) raw: &'a Type,
}

/// The three things a unit is, by its raw and its `range(..)`.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Form {
    /// An `f64` with no range: a continuous quantity that holds any float.
    Float,
    /// A primitive integer with no range: a count or a position.
    Count,
    /// Any raw with a `range(..)`: a value that refuses what it cannot hold.
    Ranged,
}

/// The one private field's type of a non-generic tuple struct.
fn target_of(input: &DeriveInput) -> syn::Result<Target<'_>> {
    let ty = &input.ident;
    let Data::Struct(data) = &input.data else {
        return Err(refusal(ty, ty, "only a struct holds a raw value"));
    };
    if !input.generics.params.is_empty() {
        return Err(refusal(
            input.generics.span(),
            ty,
            "a generic type has no one raw value",
        ));
    }
    let Fields::Unnamed(fields) = &data.fields else {
        return Err(refusal(ty, ty, "it is a tuple struct `Name(Raw)`"));
    };
    let mut fields = fields.unnamed.iter();
    let (Some(field), None) = (fields.next(), fields.next()) else {
        return Err(refusal(ty, ty, "it holds exactly one raw field"));
    };
    if !matches!(field.vis, Visibility::Inherited) {
        return Err(refusal(
            &field.vis,
            ty,
            "its field is private: a public one lets a refused raw in",
        ));
    }
    Ok(Target { ty, raw: &field.ty })
}

/// The form of a unit with no range: `f64` is a quantity, a primitive integer a count.
fn unranged_form(target: Target) -> syn::Result<Form> {
    match range::primitive(target.raw).as_deref() {
        Some("f64") => Ok(Form::Float),
        Some(name) if range::INTEGERS.iter().any(|(int, _)| *int == name) => Ok(Form::Count),
        _ => Err(refusal(
            target.raw,
            target.ty,
            "without `range(..)` its raw is `f64` or a primitive integer",
        )),
    }
}

/// Checks the abilities against the form, and an `Atomic` against its raw.
fn check(target: Target, form: Form, spec: &Spec) -> syn::Result<()> {
    for (ability, span) in &spec.abilities {
        if matches!(ability, Ability::Serde(arguments) if arguments.negative_infinity)
            && form != Form::Float
        {
            return Err(refusal(
                *span,
                target.ty,
                "`negative_infinity` is for an `f64` unit with no range",
            ));
        }
        if !ability.fits(form) {
            let why = match form {
                Form::Float => "a unit over `f64` is not a count",
                Form::Count => "a count has no float algebra",
                Form::Ranged => "a range-checked unit's operators are its own",
            };
            return Err(refusal(
                *span,
                target.ty,
                &format!("`{}` is not written here: {why}", ability.name()),
            ));
        }
    }
    let listed = |wanted: &str| spec.abilities.iter().any(|(a, _)| a.name() == wanted);
    if listed("Saturating") && !listed("Counted") {
        return Err(refusal(
            target.ty,
            target.ty,
            "`Saturating` needs `Counted`, whose `ZERO` its sum starts from",
        ));
    }
    if let Some((_, span)) = spec
        .abilities
        .iter()
        .find(|(a, _)| matches!(a, Ability::Atomic))
    {
        let raw = range::primitive(target.raw);
        let fits = match form {
            Form::Float | Form::Ranged => raw.as_deref() == Some("f64"),
            Form::Count => matches!(raw.as_deref(), Some("u64" | "usize")),
        };
        if !fits {
            return Err(refusal(
                *span,
                target.ty,
                "`Atomic` is for an `f64` unit or a `u64` or `usize` count",
            ));
        }
    }
    Ok(())
}

pub(crate) fn expand(input: TokenStream2) -> syn::Result<TokenStream2> {
    let input: DeriveInput = syn::parse2(input)?;
    let target = target_of(&input)?;
    let spec = attr::parse(&input)?;
    let (form, base) = match &spec.range {
        Some(range) => (Form::Ranged, range::expand(&target, range)?),
        None => {
            let form = unranged_form(target)?;
            let circular = spec
                .abilities
                .iter()
                .any(|(ability, _)| matches!(ability, Ability::Circular));
            (form, abilities::base(target, form, circular))
        }
    };
    check(target, form, &spec)?;
    let listed = spec
        .abilities
        .iter()
        .map(|(ability, _)| abilities::write(target, ability, form));
    Ok(quote! { #base #(#listed)* })
}
