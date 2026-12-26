//! `#[derive(Controls)]`.

use proc_macro2::TokenStream as TokenStream2;
use quote::{format_ident, quote};
use syn::ext::IdentExt;
use syn::visit::Visit;
use syn::{
    Attribute, Data, DeriveInput, Field, Fields, FieldsNamed, Ident, Type, WhereClause, parse_quote,
};

#[cfg(test)]
mod tests;

pub(crate) fn expand(input: TokenStream2) -> syn::Result<TokenStream2> {
    let input: DeriveInput = syn::parse2(input)?;
    let ty = &input.ident;
    let param = crate::stepped::param_crate();
    refuse_attributes(&input.attrs)?;
    let mut listed = Vec::new();
    let body = match &input.data {
        Data::Struct(data) => {
            let Fields::Named(fields) = &data.fields else {
                return Err(refusal(
                    ty,
                    "only the named fields of a struct name parameters",
                ));
            };
            let (names, texts) = named(fields, &mut listed)?;
            quote! {
                #(list.field(#texts, &self.#names);)*
            }
        }
        Data::Enum(data) => {
            if data.variants.is_empty() {
                return Err(refusal(ty, "an enum with no variant has no parameters"));
            }
            let mut arms = Vec::new();
            for variant in &data.variants {
                refuse_attributes(&variant.attrs)?;
                let name = &variant.ident;
                let path = snake_case(&name.unraw().to_string());
                arms.push(match &variant.fields {
                    Fields::Unit => quote!(Self::#name => {}),
                    Fields::Unnamed(fields) if fields.unnamed.len() == 1 => {
                        let field = &fields.unnamed[0];
                        if is_skipped(field)? {
                            quote!(Self::#name(_) => {})
                        } else {
                            listed.push(field.ty.clone());
                            quote!(Self::#name(field_0) => list.field(#path, field_0),)
                        }
                    }
                    Fields::Unnamed(_) => {
                        return Err(syn::Error::new(
                            name.span(),
                            format!(
                                "`{ty}` cannot derive Controls: variant `{name}` has several \
                                 fields without names"
                            ),
                        ));
                    }
                    Fields::Named(fields) => {
                        let (names, texts) = named(fields, &mut listed)?;
                        let texts = texts.iter().map(|text| format!("{path}.{text}"));
                        // The prefix keeps a field called `list` apart from the argument.
                        let bindings: Vec<Ident> = names
                            .iter()
                            .map(|name| format_ident!("field_{}", name.unraw()))
                            .collect();
                        quote! {
                            Self::#name { #(#names: #bindings,)* .. } => {
                                #(list.field(#texts, #bindings);)*
                            }
                        }
                    }
                });
            }
            quote!(match self { #(#arms)* })
        }
        Data::Union(_) => {
            return Err(refusal(ty, "a union has no fields that can be read"));
        }
    };

    let mut generics = input.generics.clone();
    let params: Vec<Ident> = generics
        .type_params()
        .map(|param| param.ident.clone())
        .collect();
    // A bound on the types of the fields, not on the parameters: a field may hold `F::Cells`.
    // A field that holds `ty` itself gets none, because the bound would need itself to be proven.
    let bounded: Vec<&Type> = listed
        .iter()
        .filter(|field| names_any(field, &params) && !names_any(field, std::slice::from_ref(ty)))
        .collect();
    if !bounded.is_empty() {
        let clause: &mut WhereClause = generics.make_where_clause();
        for field in bounded {
            clause
                .predicates
                .push(parse_quote!(#field: #param::Controls));
        }
    }
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();
    let list = if listed.is_empty() {
        format_ident!("_list")
    } else {
        format_ident!("list")
    };
    Ok(quote! {
        #[automatically_derived]
        #[allow(deprecated)]
        impl #impl_generics #param::Controls for #ty #ty_generics #where_clause {
            fn list(&self, #list: &mut #param::ParamList) {
                #body
            }
        }
    })
}

/// The fields that are not skipped, with the names of their parameters. Adds their types to
/// `listed`.
fn named<'a>(
    fields: &'a FieldsNamed,
    listed: &mut Vec<Type>,
) -> syn::Result<(Vec<&'a Ident>, Vec<String>)> {
    let (mut names, mut texts) = (Vec::new(), Vec::new());
    for field in &fields.named {
        if is_skipped(field)? {
            continue;
        }
        let name = field.ident.as_ref().expect("a named field has a name");
        listed.push(field.ty.clone());
        names.push(name);
        texts.push(name.unraw().to_string());
    }
    Ok((names, texts))
}

/// Refuses `#[controls(..)]` where it has no meaning, on a type or a variant.
fn refuse_attributes(attrs: &[Attribute]) -> syn::Result<()> {
    match attrs.iter().find(|attr| attr.path().is_ident("controls")) {
        Some(attr) => Err(syn::Error::new_spanned(
            attr,
            "`#[controls(skip)]` goes on a field",
        )),
        None => Ok(()),
    }
}

/// Whether the field has `#[controls(skip)]`.
fn is_skipped(field: &Field) -> syn::Result<bool> {
    let mut skipped = false;
    for attr in &field.attrs {
        if attr.path().is_ident("controls") {
            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("skip") {
                    skipped = true;
                    Ok(())
                } else {
                    Err(meta.error("the only item of `#[controls(..)]` is `skip`"))
                }
            })?;
        }
    }
    Ok(skipped)
}

/// Whether `ty` names one of `params`.
fn names_any(ty: &Type, params: &[Ident]) -> bool {
    struct Search<'a> {
        params: &'a [Ident],
        found: bool,
    }
    impl Visit<'_> for Search<'_> {
        fn visit_ident(&mut self, ident: &Ident) {
            self.found |= self.params.contains(ident);
        }
    }
    let mut search = Search {
        params,
        found: false,
    };
    search.visit_type(ty);
    search.found
}

/// `LowPass` as `low_pass`.
fn snake_case(name: &str) -> String {
    let mut snake = String::new();
    for (index, letter) in name.chars().enumerate() {
        if letter.is_uppercase() && index > 0 {
            snake.push('_');
        }
        snake.extend(letter.to_lowercase());
    }
    snake
}

fn refusal(ty: &Ident, why: &str) -> syn::Error {
    syn::Error::new(ty.span(), format!("`{ty}` cannot derive Controls: {why}"))
}
