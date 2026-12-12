use quote::quote;

use crate::stepped;

fn stepped_refusal(input: proc_macro2::TokenStream) -> String {
    stepped::expand(input)
        .expect_err("the input is refused")
        .to_string()
}

/// A fieldless enum's steps are its variants in declaration order, whatever
/// their discriminants.
#[test]
fn a_stepped_enum_numbers_its_variants_in_declaration_order() {
    let out = stepped::expand(quote! { enum Rate { Slow = 9, Fast = 4, Off } })
        .expect("expands")
        .to_string();
    assert!(out.contains("Stepped for Rate"), "{out}");
    assert!(out.contains("const COUNT : u32 = 3u32"), "{out}");
    let slow = out.find("Rate :: Slow => 0u32").expect("slow is step 0");
    let fast = out.find("Rate :: Fast => 1u32").expect("fast is step 1");
    assert!(!out.contains("Option"), "the decode is total: {out}");
    let off = out
        .find("_ => Rate :: Off")
        .expect("the last variant holds");
    assert!(slow < fast && fast < off, "{out}");
}

/// Each way a type has no step index is refused naming the type.
#[test]
fn a_stepped_derive_refuses_what_is_not_a_fieldless_enum() {
    for (input, why) in [
        (quote! { struct Pair { a: u8 } }, "only a fieldless enum"),
        (quote! { enum Mode<T> { Off, On } }, "generic"),
        (
            quote! { enum Mode { Off, On(u8) } },
            "variant `On` has fields",
        ),
        (quote! { enum Never {} }, "no variant"),
    ] {
        let msg = stepped_refusal(input);
        assert!(
            msg.contains("cannot derive Stepped") && msg.contains(why),
            "{msg}"
        );
    }
}
