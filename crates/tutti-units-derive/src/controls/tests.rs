use quote::quote;

use crate::controls;

fn expansion(input: proc_macro2::TokenStream) -> String {
    controls::expand(input).expect("expands").to_string()
}

/// Each type without names for its parameters is refused, naming the type.
#[test]
fn a_controls_derive_refuses_what_has_no_names() {
    for (input, why) in [
        (
            quote! { struct Pair(Param<Hz>); },
            "`Pair` cannot derive Controls: only the named",
        ),
        (
            quote! { struct Unit; },
            "`Unit` cannot derive Controls: only the named",
        ),
        (
            quote! { union Both { a: u8 } },
            "`Both` cannot derive Controls: a union",
        ),
        (
            quote! { enum Never {} },
            "`Never` cannot derive Controls: an enum with no variant",
        ),
        (
            quote! { enum Two { Both(A, B) } },
            "variant `Both` has several fields",
        ),
        (
            quote! { struct Odd { #[controls(hide)] a: u8 } },
            "the only item of `#[controls(..)]` is `skip`",
        ),
        (
            quote! { enum Hidden { #[controls(skip)] Rate(Param<Hz>) } },
            "goes on a field",
        ),
        (
            quote! { #[controls(skip)] struct Whole { a: Param<Hz> } },
            "goes on a field",
        ),
    ] {
        let error = controls::expand(input).expect_err("refused").to_string();
        assert!(error.contains(why), "{error}");
    }
}

/// Only a field whose type names a generic parameter needs a bound.
#[test]
fn a_bound_is_put_on_the_fields_that_need_one() {
    let out = expansion(quote! {
        struct Synth<F: Filter> {
            cutoff: Param<Hz>,
            filter: F::Cells,
            #[controls(skip)]
            readings: F::Readings,
        }
    });
    assert!(
        out.contains("where F :: Cells : :: tutti_param :: Controls {"),
        "{out}"
    );
}
