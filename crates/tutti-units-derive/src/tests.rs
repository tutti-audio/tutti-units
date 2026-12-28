use quote::quote;

use crate::unit;

fn ranged_out(input: proc_macro2::TokenStream) -> String {
    unit::expand(input).expect("expands").to_string()
}

fn ranged_refusal(input: proc_macro2::TokenStream) -> String {
    unit::expand(input).expect_err("refused").to_string()
}

/// Every raw is range-checked through the one `RangeChecked` impl and refused as an
/// `OutOfRange` of the type: the derive writes no error type of its own.
#[test]
fn a_ranged_type_refuses_with_the_generic_out_of_range() {
    for raw in [
        quote!(u8),
        quote!(usize),
        quote!(i128),
        quote!(f64),
        quote!(Db),
    ] {
        let out = ranged_out(quote! {
            #[unit(range(what = "small", valid = |raw| raw.get() < 4))]
            struct S(#raw);
        });
        assert!(
            out.contains("RangeChecked for S")
                && out.contains("const NAME : & 'static str = :: core :: stringify ! (S)")
                && out.contains("const RANGE : & 'static str = \"small\"")
                && out.contains("type Error = :: tutti_units :: OutOfRange < Self >")
                && out.contains("ok_or (:: tutti_units :: OutOfRange (raw))"),
            "{out}"
        );
        assert!(
            !out.contains("struct") && !out.contains("Display for"),
            "{out}"
        );
    }
}

/// `Quantity` is written for an `f64` raw, in the predicate and the interval form.
#[test]
fn a_ranged_quantity_is_written_for_an_f64_raw_only() {
    let out = |raw: proc_macro2::TokenStream, flag: proc_macro2::TokenStream| {
        ranged_out(quote! {
            #[unit(range(what = "positive", valid = |raw| raw > 0 #flag))]
            struct S(#raw);
        })
        .contains("Quantity for S")
    };
    assert!(out(quote!(f64), quote!()));
    assert!(!out(quote!(u8), quote!()) && !out(quote!(Db), quote!()));
    let interval = ranged_out(quote! {
        #[unit(range(min = 0.0, max = 1.0, neutral = 0.5))]
        struct S(f64);
    });
    assert!(interval.contains("Quantity for S"), "{interval}");
}

/// An interval without `neutral` writes no `NEUTRAL` and no `Default`, and a NaN becomes `MIN`;
/// with `neutral` it writes both.
#[test]
fn an_interval_without_a_neutral_has_no_default() {
    let without = ranged_out(quote! {
        #[unit(range(min = 0.0, max = 1.0))]
        struct S(f64);
    });
    assert!(!without.contains("Default for S"), "{without}");
    assert!(!without.contains("NEUTRAL"), "{without}");
    assert!(without.contains("is_nan () { Self :: MIN }"), "{without}");
    assert!(without.contains("Unit for S"), "{without}");
    let with = ranged_out(quote! {
        #[unit(range(min = 0.0, max = 1.0, neutral = 0.5))]
        struct S(f64);
    });
    assert!(
        with.contains("Default for S") && with.contains("NEUTRAL"),
        "{with}"
    );
}

/// The `bits` form adds `MIN`, `MAX` and `masked`, and its width assert.
#[test]
fn a_ranged_bits_form_adds_max_masked_and_the_width_assert() {
    let out = ranged_out(quote! {
        #[unit(range(bits = 7))]
        struct Seven(u8);
    });
    assert!(
        out.contains("const MIN : Self = Self (0)")
            && out.contains("const MAX : Self")
            && out.contains("fn masked"),
        "{out}"
    );
    assert!(out.contains("7 < < u8 > :: BITS"), "{out}");
    assert!(out.contains("within 7 bits"), "{out}");
    let plain = ranged_out(quote! {
        #[unit(range(what = "small", valid = |raw| raw < 4))]
        struct S(u8);
    });
    assert!(
        !plain.contains("fn masked") && !plain.contains("MAX"),
        "{plain}"
    );
}

/// The literal interval form writes each ability, derives its predicate and words from the
/// literals, and writes the `Quantity` its `Unit` needs.
#[test]
fn a_ranged_interval_writes_every_ability() {
    let out = ranged_out(quote! {
        #[unit(range(min = -1.0, max = 1.0, neutral = 0.0))]
        struct S(f64);
    });
    for ability in [
        "const MIN : Self = Self (- 1.0)",
        "const MAX : Self = Self (1.0)",
        "const fn clamped (raw : f64) -> Self",
        "const NEUTRAL : Self = Self (0.0)",
        "if raw . is_nan () { Self :: NEUTRAL }",
        "Unit for S",
        "fn from_raw (raw : f64) -> Self { Self :: clamped (raw) }",
        "fn from_raw_checked (raw : f64) -> :: core :: option :: Option < Self > { Self :: new (raw) }",
        "const fn min (self , other : Self) -> Self",
        "const fn max (self , other : Self) -> Self",
        "const fn clamp (self , min : Self , max : Self) -> Self",
        "Quantity for S",
        "PartialOrd for S",
        "Display for S",
        "Default for S",
        "Neg for S",
        "if raw >= - 1.0 && raw <= 1.0 {",
    ] {
        assert!(out.contains(ability), "missing `{ability}` in {out}");
    }
    assert!(out.contains("within -1..=1"), "{out}");
}

/// A path bound other than `f64::MAX` is refused with the accepted forms named.
#[test]
fn a_ranged_interval_bound_is_a_literal_or_f64_max() {
    for max in [quote!(f64::MIN), quote!(f32::MAX), quote!(MAX)] {
        let msg = ranged_refusal(quote! {
            #[unit(range(min = 0.0, max = #max, neutral = 0.5))]
            struct S(f64);
        });
        assert!(
            msg.contains("float literal or the path `f64::MAX`"),
            "{msg}"
        );
    }
}

/// `max = f64::MAX` writes the path into the predicate and the words, never the digits.
#[test]
fn a_ranged_interval_may_end_at_f64_max() {
    let out = ranged_out(quote! {
        #[unit(range(min = 0.0, max = f64::MAX, neutral = 0.0))]
        struct S(f64);
    });
    assert!(out.contains("raw <= f64 :: MAX"), "{out}");
    assert!(out.contains("within 0..=f64::MAX"), "{out}");
    assert!(
        out.contains("const MAX : Self = Self (f64 :: MAX)"),
        "{out}"
    );
    assert!(!out.contains("17976931348623157"), "{out}");
}

/// An `f64` raw is stored as `raw + 0.0` by `new` of either form and by an interval's
/// `clamped`, so negative zero is never stored; an integer raw is stored as it is.
#[test]
fn a_ranged_f64_raw_is_stored_as_canonical_zero() {
    for attr in [
        quote!(min = 0.0, max = 1.0, neutral = 0.5),
        quote!(min = -1.0, max = 1.0, neutral = 0.0),
        quote!(what = "w", valid = |raw| raw >= 0.0),
    ] {
        let out = ranged_out(quote! {
            #[unit(range(#attr))]
            struct S(f64);
        });
        assert!(out.contains("Some (Self (raw + 0.0))"), "{out}");
        if out.contains("fn clamped") {
            assert!(out.contains("else { Self (raw + 0.0) }"), "{out}");
        }
    }
    let int = ranged_out(quote! {
        #[unit(range(what = "w", valid = |raw| raw < 4))]
        struct S(u8);
    });
    assert!(
        int.contains("Some (Self (raw))") && !int.contains("+ 0.0"),
        "{int}"
    );
}

/// `Neg` is written exactly for a range whose `min` is the negated `max`.
#[test]
fn a_ranged_interval_negates_only_when_symmetric() {
    let neg = |min: proc_macro2::TokenStream, max: proc_macro2::TokenStream| {
        ranged_out(quote! {
            #[unit(range(min = #min, max = #max, neutral = 0.5))]
            struct S(f64);
        })
        .contains("Neg for S")
    };
    assert!(neg(quote!(-1.0), quote!(1.0)));
    assert!(!neg(quote!(0.0), quote!(1.0)));
    assert!(!neg(quote!(-1.0), quote!(2.0)));
}

/// The interval keys come together, take an `f64` raw, hold the neutral inside the range and
/// exclude the other range keys, and a bound is a literal or `f64::MAX` only.
#[test]
fn a_ranged_interval_refuses_a_partial_or_inconsistent_range() {
    for (attr, raw, want) in [
        (quote!(min = 0, max = 1), quote!(f64), "float literals"),
        (quote!(min = 1.0, max = 0.0), quote!(f64), "at most"),
        (
            quote!(min = 0, max = 1, neutral = 0),
            quote!(f64),
            "float literals",
        ),
        (quote!(min = 0.5, max = 1.5), quote!(u8), "integer literals"),
        (quote!(min = 8, max = 1), quote!(u8), "at most"),
        (
            quote!(min = -1, max = 1),
            quote!(u8),
            "within the raw integer",
        ),
        (
            quote!(min = 0, max = 256),
            quote!(u8),
            "within the raw integer",
        ),
        (quote!(min = 0, max = 255), quote!(u8), "whole integer"),
        (quote!(min = 0, max = 1, bits = 3), quote!(u8), "together"),
        (
            quote!(min = 0.0, max = 1.0, neutral = 2.0),
            quote!(f64),
            "within",
        ),
        (
            quote!(min = 0.0, max = 1.0, neutral = 0.5),
            quote!(f32),
            "`f64` raw",
        ),
        (
            quote!(min = 0.0, max = 1.0, neutral = 0.5, bits = 3),
            quote!(f64),
            "together",
        ),
        (
            quote!(min = 0.0, max = 1.0, neutral = 0.5, what = "w"),
            quote!(f64),
            "together",
        ),
    ] {
        let msg = ranged_refusal(quote! {
            #[unit(range(#attr))]
            struct S(#raw);
        });
        assert!(msg.contains("`S`") && msg.contains(want), "{msg}");
    }
}

/// The closure's binding names the predicate's parameter and the body is kept whole.
#[test]
fn a_ranged_predicate_keeps_its_binding_and_body() {
    let out = ranged_out(quote! {
        #[unit(range(what = "ok", valid = |k| k >= 1 && k <= f64 :: MAX as usize, ))]
        struct S(usize);
    });
    assert!(
        out.contains("fn new (k : usize) -> :: core :: option :: Option < Self > { if k >= 1 && k <= f64 :: MAX as usize {"),
        "{out}"
    );
}

/// Each shape that is not a one-field private tuple struct with its attribute is refused,
/// naming the type.
#[test]
fn a_unit_derive_refuses_what_it_cannot_write_naming_the_type() {
    let ok = quote!(#[unit(range(what = "w", valid = |raw| raw < 4))]);
    let cases = [
        (quote!(#ok enum T { A }), "only a struct"),
        (quote!(#ok union T { a: u8 }), "only a struct"),
        (quote!(#ok struct T { a: u8 }), "tuple struct"),
        (quote!(#ok struct T;), "tuple struct"),
        (quote!(#ok struct T(u8, u8);), "exactly one raw field"),
        (quote!(#ok struct T<A>(A);), "generic"),
        (quote!(#ok struct T(pub u8);), "private"),
        (quote!(#ok #ok struct T(u8);), "`range(..)` is given once"),
        (
            quote!(
                #[unit(range(bits = 3, valid = |raw| raw < 4))]
                struct T(u8);
            ),
            "takes no `what` or `valid`",
        ),
        (
            quote!(
                #[unit(range(what = "w"))]
                struct T(u8);
            ),
            "together",
        ),
        (
            quote!(
                #[unit(range(bits = 8))]
                struct T(u8);
            ),
            "narrower than its integer",
        ),
        (
            quote!(
                #[unit(range(bits = 0))]
                struct T(u8);
            ),
            "at least one bit",
        ),
        (
            quote!(
                #[unit(range(bits = 3))]
                struct T(f64);
            ),
            "integer raw",
        ),
        (
            quote!(
                #[unit(range(bits = 3))]
                struct T(i16);
            ),
            "unsigned raw",
        ),
        (
            quote!(
                #[unit(range(bits = 3, bits = 4))]
                struct T(u8);
            ),
            "once",
        ),
        (
            quote!(
                #[unit(range(min = 0.0, max = 1.0, neutral = 0.5))]
                struct T(u8);
            ),
            "`f64` raw",
        ),
    ];
    for (input, reason) in cases {
        let msg = ranged_refusal(input);
        assert!(
            msg.contains(reason) && (msg.contains("`T`") || msg.contains("once")),
            "{reason}: {msg}"
        );
    }
}

fn unit_out(input: proc_macro2::TokenStream) -> String {
    unit::expand(input).expect("expands").to_string()
}

fn unit_refusal(input: proc_macro2::TokenStream) -> String {
    unit::expand(input).expect_err("refused").to_string()
}

/// Every ability of an `f64` quantity writes the trait or method it names, and a quantity
/// with no abilities has only the base: `new`, `get`, `finite`, `Quantity`, `Unit`, `Display`.
#[test]
fn a_quantity_writes_its_base_and_each_ability_it_lists() {
    let base = unit_out(quote!(
        struct S(f64);
    ));
    for written in [
        "const fn new (v : f64) -> Self",
        "const fn get (self) -> f64",
        "const fn finite (raw : f64) -> :: core :: option :: Option < Self >",
        "Quantity for S",
        "Unit for S",
        "Display for S",
    ] {
        assert!(base.contains(written), "missing `{written}` in {base}");
    }
    for absent in [
        "Default for",
        "PartialOrd for",
        "Add for",
        "Neg for",
        "NoUninit",
        "Serialize",
    ] {
        assert!(
            !base.contains(absent),
            "`{absent}` written unasked in {base}"
        );
    }
    for (ability, written) in [
        (quote!(Default), "Default for S"),
        (quote!(Default), "const ZERO : Self = Self (0.0)"),
        (quote!(Ordered), "PartialOrd for S"),
        (
            quote!(Bounded),
            "pub fn clamp (self , min : Self , max : Self) -> Self",
        ),
        (quote!(Additive), "Sum for S"),
        (quote!(Additive), "SubAssign for S"),
        (quote!(Signed), "Neg for S"),
        (quote!(Scalable), "Mul < f64 > for S"),
        (quote!(Scalable), "DivAssign < f64 > for S"),
        (quote!(Ratio), "type Output = f64"),
        (quote!(Modular), "Rem for S"),
        (quote!(Affine(D)), "Sub < S > for S"),
        (quote!(Affine(D)), "Add < D > for S"),
        (quote!(Affine(D)), "SubAssign < D > for S"),
        (quote!(Serde), "Serialize for S"),
        (quote!(Serde), "Deserialize < 'de > for S"),
        (quote!(Atomic), "NoUninit > () { } needs_no_uninit :: < S >"),
        (quote!(Circular), "const CIRCULAR : bool = true"),
    ] {
        let out = unit_out(quote! {
            #[unit(#ability)]
            struct S(f64);
        });
        assert!(
            out.contains(written),
            "`{ability}` misses `{written}` in {out}"
        );
    }
}

/// The `Affine` ability writes no `pos + pos`.
#[test]
fn an_affine_position_does_not_add_to_a_position() {
    let out = unit_out(quote! {
        #[unit(Affine(D))]
        struct S(f64);
    });
    assert!(
        !out.contains("Add for S") && !out.contains("Add < S > for S"),
        "{out}"
    );
}

/// A float unit's serde refuses NaN and infinity by name, and is written whenever it is named: the deriving
/// crate gates it with `cfg_attr`, so the impls carry no `cfg` of their own.
#[test]
fn a_float_serde_refuses_nan_naming_the_type_and_carries_no_cfg() {
    let out = unit_out(quote! {
        #[unit(Serde)]
        struct Tone(f64);
    });
    assert!(out.contains("a Tone is finite"), "{out}");
    assert!(!out.contains("cfg"), "{out}");
    assert!(
        out.contains("Serialize for Tone") && out.contains("Deserialize < 'de > for Tone"),
        "{out}"
    );
}

/// A range-checked type's serde carries no `cfg` and reads back through its `TryFrom<Raw>`, so a
/// refused raw is a serde error.
#[test]
fn a_ranged_serde_reads_through_try_from_and_carries_no_cfg() {
    let out = unit_out(quote! {
        #[unit(range(bits = 3), Serde)]
        struct T(u8);
    });
    assert!(!out.contains("cfg"), "{out}");
    assert!(
        out.contains("try_from (raw) . map_err (:: serde :: de :: Error :: custom)"),
        "{out}"
    );
    assert!(out.contains("From < Self >> :: from (* self)"), "{out}");
}

/// `Serde(feature = "name")` puts `cfg(feature = "name")` and the docs.rs note on every generated
/// serde impl (two for a float, two for a range-checked type), and no impl goes without them.
#[test]
fn a_serde_feature_gates_every_serde_impl_and_notes_it_for_docs_rs() {
    for input in [
        quote! {
            #[unit(Serde(feature = "serde"))]
            struct Tone(f64);
        },
        quote! {
            #[unit(range(bits = 3), Serde(feature = "serde"))]
            struct T(u8);
        },
    ] {
        let out = unit_out(input);
        let cfg =
            "# [cfg (feature = \"serde\")] # [cfg_attr (docsrs , doc (cfg (feature = \"serde\")))]";
        assert_eq!(out.matches(cfg).count(), 2, "{out}");
        assert_eq!(
            out.matches("impl :: serde ::").count()
                + out.matches("impl < 'de > :: serde ::").count(),
            2,
            "{out}"
        );
    }
}

/// `negative_infinity` is read with and without a feature, in either order, and every impl stays
/// behind the feature.
#[test]
fn negative_infinity_goes_with_a_serde_feature() {
    for input in [
        quote! {
            #[unit(Serde(feature = "serde", negative_infinity))]
            struct Level(f64);
        },
        quote! {
            #[unit(Serde(negative_infinity, feature = "serde"))]
            struct Level(f64);
        },
    ] {
        let out = unit_out(input);
        let cfg =
            "# [cfg (feature = \"serde\")] # [cfg_attr (docsrs , doc (cfg (feature = \"serde\")))]";
        assert_eq!(out.matches(cfg).count(), 2, "{out}");
        assert!(out.contains("serialize_str (\"-inf\")"), "{out}");
    }
    let bare = unit_out(quote! {
        #[unit(Serde(negative_infinity))]
        struct Level(f64);
    });
    assert!(!bare.contains("cfg"), "{bare}");
}

/// A range states what a type holds, so a range-checked type takes no `negative_infinity`.
#[test]
fn negative_infinity_is_refused_beside_a_range() {
    let refused = unit_refusal(quote! {
        #[unit(range(min = 0.0, max = 1.0), Serde(negative_infinity))]
        struct S(f64);
    });
    assert!(refused.contains("negative_infinity"), "{refused}");
}

/// Empty parentheses say nothing, and `negative_infinity` is a word of its own.
#[test]
fn a_serde_argument_list_without_sense_has_its_own_message() {
    let empty = unit_refusal(quote! {
        #[unit(Serde())]
        struct S(f64);
    });
    assert!(empty.contains("`Serde(..)` takes"), "{empty}");
    let valued = unit_refusal(quote! {
        #[unit(Serde(negative_infinity = true))]
        struct S(f64);
    });
    assert!(
        valued.contains("`negative_infinity` takes no value"),
        "{valued}"
    );
}

/// `Serde(..)` takes each of its arguments once, and `Serde` is listed once.
#[test]
fn a_wrong_or_repeated_serde_argument_is_refused() {
    let wrong = unit_refusal(quote! {
        #[unit(Serde(flag = "x"))]
        struct S(f64);
    });
    assert!(wrong.contains("feature"), "{wrong}");
    let repeated = unit_refusal(quote! {
        #[unit(Serde(negative_infinity, negative_infinity))]
        struct S(f64);
    });
    assert!(repeated.contains("negative_infinity"), "{repeated}");
    let twice = unit_refusal(quote! {
        #[unit(Serde, Serde(feature = "serde"))]
        struct S(f64);
    });
    assert!(twice.contains("listed once"), "{twice}");
}

/// A count writes `Display`, and `ZERO`, `new` and `get` only with `Counted`, and the
/// saturating sum only with `Saturating`.
#[test]
fn a_count_writes_display_and_only_the_abilities_it_lists() {
    let bare = unit_out(quote!(
        struct C(u64);
    ));
    assert!(bare.contains("Display for C") && !bare.contains("ZERO") && !bare.contains("fn new"));
    let counted = unit_out(quote! {
        #[unit(Counted)]
        struct C(u32);
    });
    for written in [
        "const ZERO : C = C (0)",
        "const fn new (v : u32)",
        "const fn get (self) -> u32",
    ] {
        assert!(
            counted.contains(written),
            "missing `{written}` in {counted}"
        );
    }
    assert!(!counted.contains("saturating_add"), "{counted}");
    let saturating = unit_out(quote! {
        #[unit(Counted, Saturating)]
        struct C(u32);
    });
    for written in [
        "Add for C",
        "AddAssign for C",
        "Sum for C",
        "saturating_add",
    ] {
        assert!(
            saturating.contains(written),
            "missing `{written}` in {saturating}"
        );
    }
}

/// `Atomic` writes `Count` of one `u64` tally, a `usize` reading as `usize::MAX` past its
/// width, and, on a float unit with or without a range, a check that the type is `NoUninit`.
#[test]
fn an_atomic_ability_writes_the_word_of_its_form() {
    let wide = unit_out(quote! {
        #[unit(Counted, Atomic)]
        struct C(u64);
    });
    assert!(
        wide.contains("Count for C") && wide.contains("[self . 0]") && !wide.contains("try_from"),
        "{wide}"
    );
    let narrow = unit_out(quote! {
        #[unit(Counted, Atomic)]
        struct C(usize);
    });
    assert!(
        narrow.contains("self . 0 as u64") && narrow.contains("unwrap_or (usize :: MAX)"),
        "{narrow}"
    );
    for source in [
        quote! {
            #[unit(Atomic)]
            struct F(f64);
        },
        quote! {
            #[unit(range(min = 0.0, max = 1.0, neutral = 0.0), Atomic)]
            struct F(f64);
        },
    ] {
        let float = unit_out(source);
        assert!(
            float.contains("NoUninit > () { } needs_no_uninit :: < F >")
                && !float.contains("to_bits"),
            "{float}"
        );
    }
}

/// A refused attribute names the type and says why: an unknown or repeated ability, one
/// that does not fit the raw, a `Saturating` without `Counted`, an operator beside a range,
/// an `Atomic` over a raw it cannot store, and a raw that is neither `f64` nor an integer.
#[test]
fn a_unit_derive_refuses_a_bad_attribute_or_raw_naming_the_type() {
    let cases = [
        (
            quote!(
                #[unit(Bogus)]
                struct T(f64);
            ),
            "not an ability",
        ),
        (
            quote!(
                #[unit(Display)]
                struct T(f64);
            ),
            "not an ability",
        ),
        (
            quote!(
                #[unit(Affine)]
                struct T(f64);
            ),
            "not an ability",
        ),
        (
            quote!(
                #[unit(Ordered(D))]
                struct T(f64);
            ),
            "not an ability",
        ),
        (
            quote!(
                #[unit(Ordered, Ordered)]
                struct T(f64);
            ),
            "listed once",
        ),
        (
            quote!(
                #[unit(Ordered)]
                #[unit(Ordered)]
                struct T(f64);
            ),
            "listed once",
        ),
        (
            quote!(
                #[unit(Counted)]
                struct T(f64);
            ),
            "`Counted` is not written here",
        ),
        (
            quote!(
                #[unit(Circular)]
                struct T(u64);
            ),
            "`Circular` is not written here",
        ),
        (
            quote!(
                #[unit(Circular, range(min = 0.0, max = 1.0, neutral = 0.0))]
                struct T(f64);
            ),
            "`Circular` is not written here",
        ),
        (
            quote!(
                #[unit(Ordered)]
                struct T(u64);
            ),
            "`Ordered` is not written here",
        ),
        (
            quote!(
                #[unit(Serde)]
                struct T(u64);
            ),
            "`Serde` is not written here",
        ),
        (
            quote!(
                #[unit(Saturating)]
                struct T(u64);
            ),
            "needs `Counted`",
        ),
        (
            quote!(
                #[unit(Atomic)]
                struct T(u32);
            ),
            "`Atomic` is for",
        ),
        (
            quote!(
                #[unit(Counted, Atomic)]
                struct T(i64);
            ),
            "`Atomic` is for",
        ),
        (
            quote!(
                #[unit(range(what = "w", valid = |raw| raw > 0), Atomic)]
                struct T(u8);
            ),
            "`Atomic` is for",
        ),
        (
            quote!(
                #[unit(range(min = 0.0, max = 1.0, neutral = 0.0), Ordered)]
                struct T(f64);
            ),
            "`Ordered` is not written here",
        ),
        (
            quote!(
                #[unit(range(bits = 3), range(bits = 3))]
                struct T(u8);
            ),
            "given once",
        ),
        (
            quote!(
                #[unit(Counted)]
                struct T(f32);
            ),
            "`f64` or a primitive integer",
        ),
        (
            quote!(
                struct T(Db);
            ),
            "`f64` or a primitive integer",
        ),
        (
            quote!(
                #[unit(range(flavour = 3))]
                struct T(u8);
            ),
            "expected `what`",
        ),
    ];
    for (input, reason) in cases {
        let msg = unit_refusal(input);
        assert!(
            msg.contains(reason)
                && (msg.contains("`T`")
                    || msg.contains("not an ability")
                    || msg.contains("given once")
                    || msg.contains("expected")),
            "{reason}: {msg}"
        );
    }
}

/// An integer interval writes its ends, and drops a comparison with the integer's own end.
#[test]
fn a_ranged_span_writes_its_ends_and_drops_a_trivial_comparison() {
    let out = ranged_out(quote! {
        #[unit(range(min = -12, max = 12))]
        struct S(i8);
    });
    for want in [
        "const MIN : Self = Self (- 12)",
        "const MAX : Self = Self (12)",
        "if raw >= - 12 && raw <= 12 {",
        "const RANGE : & 'static str = \"within -12..=12\"",
    ] {
        assert!(out.contains(want), "missing `{want}` in {out}");
    }
    let from_zero = ranged_out(quote! {
        #[unit(range(min = 0, max = 254))]
        struct S(u8);
    });
    assert!(
        from_zero.contains("if raw <= 254 {") && !from_zero.contains("raw >= 0"),
        "{from_zero}"
    );
    let to_top = ranged_out(quote! {
        #[unit(range(min = 1, max = 255))]
        struct S(u8);
    });
    assert!(
        to_top.contains("if raw >= 1 {") && !to_top.contains("raw <= 255"),
        "{to_top}"
    );
}
