//! The range-checked form of `#[derive(Unit)]`: `#[unit(range(..))]`.

use proc_macro2::{Span, TokenStream as TokenStream2};
use quote::{ToTokens, quote};
use syn::meta::ParseNestedMeta;
use syn::parse::ParseStream;
use syn::{Expr, Ident, Lit, LitInt, LitStr, Token, Type, spanned::Spanned};

use crate::{unit::Target, units_crate};

/// The primitive integers, with their widths.
pub(crate) const INTEGERS: [(&str, u32); 12] = [
    ("u8", 8),
    ("u16", 16),
    ("u32", 32),
    ("u64", 64),
    ("u128", 128),
    ("usize", usize::BITS),
    ("i8", 8),
    ("i16", 16),
    ("i32", 32),
    ("i64", 64),
    ("i128", 128),
    ("isize", isize::BITS),
];

/// The range a type holds, as its attribute states it.
#[derive(Clone)]
enum Range {
    /// `what = "..", valid = |raw| expr`: the predicate over the raw named `raw`.
    Valid {
        what: LitStr,
        raw: Ident,
        valid: Box<Expr>,
    },
    /// `bits = W`: `0..=(1 << W) - 1`.
    Bits(LitInt),
    /// `min = -1.0, max = 1.0, neutral = 0.0`: a closed `f64` interval and its default. Without
    /// `neutral` there is no default and a NaN becomes `min`. Written `min` and `max` alone, it
    /// reads as a `Span` until the raw type is known.
    Interval {
        min: Bound,
        max: Bound,
        neutral: Option<Bound>,
        /// `max_exclusive = ..` states the upper end as one the interval stops short of.
        exclusive: bool,
    },
    /// `min = 1, max = 8`: a closed integer interval.
    Span { min: Bound, max: Bound },
}

/// A bound written in an attribute: a float or integer literal with its sign, or the path
/// `f64::MAX`.
#[derive(Clone)]
struct Bound {
    tokens: TokenStream2,
    value: f64,
    /// The integer a signed integer literal is, `None` for a float.
    int: Option<i128>,
    /// How the bound reads in a message: the number, or `f64::MAX` (never its 309 digits).
    words: String,
}

impl Bound {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        if input.peek(Token![-]) && input.peek2(Ident) {
            let negative: Token![-] = input.parse()?;
            let mut bound = Self::parse(input)?;
            if bound.int.is_some() || bound.value == 0.0 {
                return Err(syn::Error::new(
                    negative.span(),
                    "a bound is a float literal or a signed path",
                ));
            }
            let tokens = bound.tokens;
            bound.tokens = quote!(-#tokens);
            bound.value = -bound.value;
            bound.words = format!("-{}", bound.words);
            return Ok(bound);
        }
        if input.peek(Ident) {
            let path = input.parse::<syn::Path>()?;
            let names: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
            if path.leading_colon.is_some() || path.segments.iter().any(|s| !s.arguments.is_empty())
            {
                return Err(syn::Error::new(
                    path.span(),
                    "a bound is a float literal or the path `f64::MAX` or `f64::MIN_POSITIVE`",
                ));
            }
            let (value, name) = match names.as_slice() {
                [f, m] if f == "f64" && m == "MAX" => (f64::MAX, "MAX"),
                [f, m] if f == "f64" && m == "MIN_POSITIVE" => (f64::MIN_POSITIVE, "MIN_POSITIVE"),
                _ => {
                    return Err(syn::Error::new(
                        path.span(),
                        "a bound is a float literal or the path `f64::MAX` or `f64::MIN_POSITIVE`",
                    ));
                }
            };
            let name = Ident::new(name, path.span());
            return Ok(Self {
                tokens: quote!(f64::#name),
                value,
                int: None,
                words: format!("f64::{name}"),
            });
        }
        let negative = input.parse::<Option<Token![-]>>()?;
        let lit = input.parse::<Lit>()?;
        let sign = if negative.is_some() { -1 } else { 1 };
        match &lit {
            Lit::Float(float) => {
                let magnitude: f64 = float.base10_parse()?;
                let value = f64::from(sign) * magnitude;
                Ok(Self {
                    tokens: quote!(#negative #lit),
                    value,
                    int: None,
                    words: float_words(value),
                })
            }
            Lit::Int(int) => {
                let magnitude: i128 = int.base10_parse()?;
                let value = magnitude * i128::from(sign);
                Ok(Self {
                    tokens: quote!(#negative #lit),
                    value: value as f64,
                    int: Some(value),
                    words: value.to_string(),
                })
            }
            other => Err(syn::Error::new(
                other.span(),
                "a bound is a float or integer literal or the path `f64::MAX`",
            )),
        }
    }
}

/// A float as a message shows it: the shortest decimal, or the exponent form for a magnitude
/// below `1e-4`, so that the smallest normal `f64` is not written with 300 zeros.
fn float_words(value: f64) -> String {
    if value != 0.0 && value.abs() < 1e-4 {
        format!("{value:e}")
    } else {
        value.to_string()
    }
}

/// `range(..)`, read.
pub(crate) struct RangeAttr {
    range: Range,
}

pub(crate) fn refusal(span: impl Spanned, ty: &Ident, why: &str) -> syn::Error {
    syn::Error::new(span.span(), format!("`{ty}` cannot derive Unit: {why}"))
}

/// `|raw| expr`: the predicate's one binding and its body.
fn closure(input: ParseStream) -> syn::Result<(Ident, Expr)> {
    input.parse::<Token![|]>()?;
    let raw = input.parse::<Ident>()?;
    input.parse::<Token![|]>()?;
    Ok((raw, input.parse::<Expr>()?))
}

/// Reads the keys inside `range(..)`: one of the four range forms.
pub(crate) fn parse(meta: &ParseNestedMeta, ty: &Ident) -> syn::Result<RangeAttr> {
    let span = meta.path.span();
    let (mut what, mut valid, mut bits) = (None, None, None);
    let (mut min, mut max, mut neutral) = (None, None, None);
    let mut max_exclusive = None;
    meta.parse_nested_meta(|key| {
        let once = |taken: bool| {
            if taken {
                Err(key.error("each `range` key is given once"))
            } else {
                Ok(())
            }
        };
        if key.path.is_ident("what") {
            once(what.is_some())?;
            what = Some(key.value()?.parse::<LitStr>()?);
        } else if key.path.is_ident("valid") {
            once(valid.is_some())?;
            valid = Some(closure(key.value()?)?);
        } else if key.path.is_ident("bits") {
            once(bits.is_some())?;
            bits = Some(key.value()?.parse::<LitInt>()?);
        } else if key.path.is_ident("min") {
            once(min.is_some())?;
            min = Some(Bound::parse(key.value()?)?);
        } else if key.path.is_ident("max") {
            once(max.is_some())?;
            max = Some(Bound::parse(key.value()?)?);
        } else if key.path.is_ident("max_exclusive") {
            once(max_exclusive.is_some())?;
            max_exclusive = Some(Bound::parse(key.value()?)?);
        } else if key.path.is_ident("neutral") {
            once(neutral.is_some())?;
            neutral = Some(Bound::parse(key.value()?)?);
        } else {
            return Err(key.error(
                "expected `what`, `valid`, `bits`, `min`, `max`, `max_exclusive` or `neutral`",
            ));
        }
        Ok(())
    })?;
    if let Some(end) = max_exclusive {
        let (Some(min), None, None, None, None) = (min, &max, &what, &valid, &bits) else {
            return Err(refusal(
                span,
                ty,
                "`max_exclusive` goes with `min` (and `neutral`) only, and replaces `max`",
            ));
        };
        if [&min, &end]
            .into_iter()
            .chain(neutral.as_ref())
            .any(|b| b.int.is_some())
        {
            return Err(refusal(
                span,
                ty,
                "the bounds of an `f64` interval are float literals",
            ));
        }
        if min.value >= end.value {
            return Err(refusal(span, ty, "`min` is below `max_exclusive`"));
        }
        if let Some(n) = &neutral
            && (n.value < min.value || n.value >= end.value)
        {
            return Err(refusal(
                span,
                ty,
                "`neutral` lies within `min..max_exclusive`",
            ));
        }
        return Ok(RangeAttr {
            range: Range::Interval {
                min,
                max: end,
                neutral,
                exclusive: true,
            },
        });
    }
    let range = match (what, valid, bits, min, max, neutral) {
        (None, None, None, Some(min), Some(max), None) => Range::Span { min, max },
        (None, None, None, Some(min), Some(max), Some(neutral)) => {
            if [&min, &max, &neutral].iter().any(|b| b.int.is_some()) {
                return Err(refusal(
                    span,
                    ty,
                    "the bounds of an `f64` interval are float literals",
                ));
            }
            if !(min.value <= neutral.value && neutral.value <= max.value) {
                return Err(refusal(span, ty, "`neutral` lies within `min..=max`"));
            }
            Range::Interval {
                min,
                max,
                neutral: Some(neutral),
                exclusive: false,
            }
        }
        (what, valid, bits, None, None, None) => match (what, valid, bits) {
            (Some(what), Some((raw, valid)), None) => Range::Valid {
                what,
                raw,
                valid: Box::new(valid),
            },
            (None, None, Some(width)) => Range::Bits(width),
            (_, _, Some(_)) => {
                return Err(refusal(
                    span,
                    ty,
                    "`bits` states the range: it takes no `what` or `valid`",
                ));
            }
            _ => {
                return Err(refusal(
                    span,
                    ty,
                    "the range is `what = \"..\", valid = |raw| ..` together, or `bits = W`",
                ));
            }
        },
        _ => {
            return Err(refusal(
                span,
                ty,
                "the literal range is `min` and `max` together (an integer) or `min`, `max` and `neutral` together (an `f64`), and no other range key",
            ));
        }
    };
    Ok(RangeAttr { range })
}

/// The primitive a raw type is named by, when it is one identifier.
pub(crate) fn primitive(raw: &Type) -> Option<String> {
    let Type::Path(path) = raw else { return None };
    path.path
        .get_ident()
        .filter(|_| path.qself.is_none())
        .map(Ident::to_string)
}

pub(crate) fn expand(target: &Target, attr: &RangeAttr) -> syn::Result<TokenStream2> {
    let Target { ty, raw } = *target;
    let name = primitive(raw);
    let range = match &attr.range {
        // `min` and `max` alone over an `f64` are an interval without a neutral value.
        Range::Span { min, max } if name.as_deref() == Some("f64") => {
            if min.int.is_some() || max.int.is_some() {
                return Err(refusal(
                    raw,
                    ty,
                    "the bounds of an `f64` interval are float literals",
                ));
            }
            if min.value > max.value {
                return Err(refusal(raw, ty, "`min` is at most `max`"));
            }
            Range::Interval {
                min: min.clone(),
                max: max.clone(),
                neutral: None,
                exclusive: false,
            }
        }
        other => other.clone(),
    };
    let integer = name
        .as_deref()
        .and_then(|n| INTEGERS.iter().find(|(int, _)| *int == n));
    let is_f64 = name.as_deref() == Some("f64");
    let (what, binding, valid, width) = match &range {
        Range::Valid { what, raw, valid } => {
            (what.value(), raw.clone(), valid.to_token_stream(), None)
        }
        Range::Span { min, max } => {
            let Some((_, bits)) = integer else {
                return Err(refusal(
                    raw,
                    ty,
                    "`min` and `max` without `neutral` need an integer raw",
                ));
            };
            let (low, high) = span_bounds(
                ty,
                raw,
                name.as_deref().unwrap_or_default(),
                *bits,
                min,
                max,
            )?;
            let lower = low.map(|low| quote!(raw >= #low));
            let upper = high.map(|high| quote!(raw <= #high));
            (
                format!("within {}..={}", min.words, max.words),
                Ident::new("raw", Span::call_site()),
                match (lower, upper) {
                    (Some(lower), Some(upper)) => quote!(#lower && #upper),
                    (Some(only), None) | (None, Some(only)) => only,
                    (None, None) => {
                        return Err(refusal(raw, ty, "its range is the whole integer"));
                    }
                },
                None,
            )
        }
        Range::Interval {
            min,
            max,
            exclusive,
            ..
        } => {
            if !is_f64 {
                return Err(refusal(
                    raw,
                    ty,
                    "`min`, `max` and `neutral` need an `f64` raw",
                ));
            }
            let (low, high) = (&min.tokens, &max.tokens);
            if *exclusive {
                (
                    format!(
                        "within {} (included) and {} (excluded)",
                        min.words, max.words
                    ),
                    Ident::new("raw", Span::call_site()),
                    quote!(raw >= #low && raw < #high),
                    None,
                )
            } else {
                (
                    format!("within {}..={}", min.words, max.words),
                    Ident::new("raw", Span::call_site()),
                    quote!(raw >= #low && raw <= #high),
                    None,
                )
            }
        }
        Range::Bits(width) => {
            let Some((_, bits)) = integer else {
                return Err(refusal(raw, ty, "`bits` needs an integer raw"));
            };
            if name.as_deref().is_some_and(|n| n.starts_with('i')) {
                return Err(refusal(
                    raw,
                    ty,
                    "`bits` needs an unsigned raw: a signed one has no low-bits range",
                ));
            }
            let w: u32 = width.base10_parse()?;
            if w == 0 || w >= *bits {
                return Err(refusal(
                    width,
                    ty,
                    "a bits field is at least one bit and narrower than its integer",
                ));
            }
            (
                format!("within {w} bits"),
                Ident::new("raw", Span::call_site()),
                quote!(raw <= Self::MAX.0),
                Some(width),
            )
        }
    };
    let new_doc = format!(
        "Returns `Some` if the value is {what}, and `None` otherwise.\n\nThe value is never changed to fit."
    );
    // `raw + 0.0` holds -0.0 as +0.0 and leaves every other float as it is.
    let stored = if is_f64 {
        quote!(#binding + 0.0)
    } else {
        quote!(#binding)
    };
    let units = units_crate();
    let quantity = is_f64.then(|| {
        quote! {
            impl #units::Quantity for #ty {
                #[inline]
                fn get(self) -> f64 {
                    self.0
                }
            }
        }
    });
    let bits = width.map(|width| {
        let max_doc = format!("The largest value, with all {width} bits set.");
        quote! {
            const _: () = ::core::assert!(
                #width < <#raw>::BITS,
                "a bits field must be narrower than its integer"
            );

            impl #ty {
                /// The smallest value, zero.
                pub const MIN: Self = Self(0);

                #[doc = #max_doc]
                pub const MAX: Self = Self(((1 as #raw) << #width) - 1);

                /// Returns the value made of the low bits of `raw`, discarding the others.
                ///
                /// Use it for a field cut out of a bit-packed word. Use [`new`](Self::new)
                /// to refuse a number that does not fit.
                #[inline]
                #[must_use]
                pub const fn masked(raw: #raw) -> Self {
                    Self(raw & Self::MAX.0)
                }
            }
        }
    });
    let interval = match &range {
        Range::Interval {
            min,
            max,
            neutral,
            exclusive,
        } => Some(interval(ty, min, max, neutral.as_ref(), *exclusive)),
        _ => None,
    };
    let span = match &range {
        Range::Span { min, max } => Some(span_consts(ty, min, max)),
        _ => None,
    };
    Ok(quote! {
        impl #units::RangeChecked for #ty {
            type Raw = #raw;
            const NAME: &'static str = ::core::stringify!(#ty);
            const RANGE: &'static str = #what;
        }

        impl #ty {
            #[doc = #new_doc]
            #[inline]
            #[must_use]
            pub const fn new(#binding: #raw) -> ::core::option::Option<Self> {
                if #valid {
                    ::core::option::Option::Some(Self(#stored))
                } else {
                    ::core::option::Option::None
                }
            }

            /// Returns the value.
            #[inline]
            #[must_use]
            pub const fn get(self) -> #raw {
                self.0
            }
        }

        /// Converts the number to the type.
        ///
        /// # Errors
        ///
        /// Returns an `OutOfRange` holding the number if it is not in the
        /// range.
        impl ::core::convert::TryFrom<#raw> for #ty {
            type Error = #units::OutOfRange<Self>;

            #[inline]
            fn try_from(raw: #raw) -> ::core::result::Result<Self, Self::Error> {
                Self::new(raw).ok_or(#units::OutOfRange(raw))
            }
        }

        /// Returns the wrapped value.
        impl ::core::convert::From<#ty> for #raw {
            #[inline]
            fn from(value: #ty) -> #raw {
                value.0
            }
        }

        #quantity
        #bits
        #span
        #interval
    })
}

/// The tokens of each bound `raw` is compared with, `None` where the bound is the integer's own
/// end (a comparison with it is always true, and lints), and the refusals of a bound the
/// integer cannot hold.
fn span_bounds(
    ty: &Ident,
    raw: &Type,
    name: &str,
    bits: u32,
    min: &Bound,
    max: &Bound,
) -> syn::Result<(Option<TokenStream2>, Option<TokenStream2>)> {
    let (Some(low), Some(high)) = (min.int, max.int) else {
        return Err(refusal(
            raw,
            ty,
            "the bounds of an integer range are integer literals",
        ));
    };
    let signed = name.starts_with('i');
    // A `u128` bound past `i128::MAX` is refused, and its upper end is never dropped.
    let (end_low, end_high) = match (signed, bits) {
        (true, 128) => (i128::MIN, i128::MAX),
        (true, bits) => (-(1_i128 << (bits - 1)), (1_i128 << (bits - 1)) - 1),
        (false, 128) => (0, i128::MAX),
        (false, bits) => (0, (1_i128 << bits) - 1),
    };
    if low > high {
        return Err(refusal(raw, ty, "`min` is at most `max`"));
    }
    if low < end_low || high > end_high {
        return Err(refusal(
            raw,
            ty,
            "`min` and `max` lie within the raw integer",
        ));
    }
    Ok((
        (low != end_low).then(|| min.tokens.clone()),
        (high != end_high || name == "u128").then(|| max.tokens.clone()),
    ))
}

/// `MIN` and `MAX` of an integer range.
fn span_consts(ty: &Ident, min: &Bound, max: &Bound) -> TokenStream2 {
    let (low, high) = (&min.tokens, &max.tokens);
    let min_doc = format!("The smallest value, {}.", min.words);
    let max_doc = format!("The largest value, {}.", max.words);
    quote! {
        impl #ty {
            #[doc = #min_doc]
            pub const MIN: Self = Self(#low);
            #[doc = #max_doc]
            pub const MAX: Self = Self(#high);
        }
    }
}

/// What a closed `f64` interval adds: its ends, the saturating constructor, `Unit`, order,
/// `Display`, `NEUTRAL` and `Default` at it, `Neg` for a symmetric range and the inherent
/// `min`, `max` and `clamp`.
fn interval(
    ty: &Ident,
    min: &Bound,
    max: &Bound,
    neutral: Option<&Bound>,
    exclusive: bool,
) -> TokenStream2 {
    let units = units_crate();
    let (low, high) = (&min.tokens, &max.tokens);
    let min_doc = format!("The smallest value, {}.", min.words);
    let max_doc = if exclusive {
        format!("The largest value, the one just below {}.", max.words)
    } else {
        format!("The largest value, {}.", max.words)
    };
    let max_value = if exclusive {
        quote!(f64::next_down(#high))
    } else {
        quote!(#high)
    };
    let past_max = if exclusive {
        quote!(raw >= #high)
    } else {
        quote!(raw > #high)
    };
    let (nan, nan_doc) = match neutral {
        Some(n) => (
            quote!(Self::NEUTRAL),
            format!("the neutral value, {}", n.words),
        ),
        None => (
            quote!(Self::MIN),
            format!("the smallest value, {}", min.words),
        ),
    };
    let clamped_doc = if exclusive {
        format!(
            "Returns `raw` limited to `{}` up to the largest value below `{}`.\n\nNaN gives {nan_doc}. An infinity gives the nearer end.",
            min.words, max.words
        )
    } else {
        format!(
            "Returns `raw` limited to `{}..={}`.\n\nNaN gives {nan_doc}. An infinity gives the nearer end.",
            min.words, max.words
        )
    };
    let neutral_items = neutral.map(|n| {
        let mid = &n.tokens;
        let neutral_doc = format!(
            "The neutral value, {}: the default, and what [`clamped`](Self::clamped) returns for NaN.",
            n.words
        );
        quote! {
            impl #ty {
                #[doc = #neutral_doc]
                pub const NEUTRAL: Self = Self(#mid);
            }

            /// Returns [`NEUTRAL`](Self::NEUTRAL).
            impl ::core::default::Default for #ty {
                #[inline]
                fn default() -> Self {
                    Self::NEUTRAL
                }
            }
        }
    });
    let symmetric = !exclusive && min.value == -max.value;
    let neg = symmetric.then(|| {
        quote! {
            impl ::core::ops::Neg for #ty {
                type Output = Self;
                #[inline]
                fn neg(self) -> Self {
                    Self(0.0 - self.0)
                }
            }
        }
    });
    quote! {
        impl #ty {
            #[doc = #min_doc]
            pub const MIN: Self = Self(#low);
            #[doc = #max_doc]
            pub const MAX: Self = Self(#max_value);
            /// Returns the smaller of `self` and `other`.
            #[inline]
            #[must_use]
            pub const fn min(self, other: Self) -> Self {
                if other.0 < self.0 { other } else { self }
            }

            /// Returns the larger of `self` and `other`.
            #[inline]
            #[must_use]
            pub const fn max(self, other: Self) -> Self {
                if other.0 > self.0 { other } else { self }
            }

            /// Returns `self` limited to `min..=max`.
            ///
            /// # Panics
            ///
            /// Panics if `min > max`, like `f64::clamp`.
            #[inline]
            #[must_use]
            #[track_caller]
            pub const fn clamp(self, min: Self, max: Self) -> Self {
                ::core::assert!(
                    min.0 <= max.0,
                    "clamp: the lower end is above the upper end"
                );
                if self.0 < min.0 {
                    min
                } else if self.0 > max.0 {
                    max
                } else {
                    self
                }
            }

            #[doc = #clamped_doc]
            #[inline]
            #[must_use]
            pub const fn clamped(raw: f64) -> Self {
                if raw.is_nan() {
                    #nan
                } else if raw < #low {
                    Self::MIN
                } else if #past_max {
                    Self::MAX
                } else {
                    Self(raw + 0.0)
                }
            }
        }

        impl #units::Interval for #ty {
            const START: f64 = #low;
            const END: f64 = #max_value;
        }

        /// `from_raw` is [`clamped`](Self::clamped), and `from_raw_checked` is
        /// [`new`](Self::new).
        impl #units::Unit for #ty {
            #[inline]
            fn from_raw(raw: f64) -> Self {
                Self::clamped(raw)
            }

            #[inline]
            fn from_raw_checked(raw: f64) -> ::core::option::Option<Self> {
                Self::new(raw)
            }
        }

        impl ::core::cmp::PartialOrd for #ty {
            #[inline]
            fn partial_cmp(&self, other: &Self) -> ::core::option::Option<::core::cmp::Ordering> {
                self.0.partial_cmp(&other.0)
            }
        }

        impl ::core::fmt::Display for #ty {
            #[inline]
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                ::core::fmt::Display::fmt(&self.0, f)
            }
        }

        #neutral_items

        #neg
    }
}
