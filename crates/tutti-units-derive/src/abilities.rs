//! The abilities of `#[unit(..)]`: each writes the traits or methods its name promises.

use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::{Ident, LitStr};

use crate::unit::{Form, Target};
use crate::units_crate;

/// One ability a unit lists.
pub(crate) enum Ability {
    /// `ZERO` and `Default`, the zero of the quantity.
    Default,
    /// `PartialOrd` by magnitude.
    Ordered,
    /// `min`, `max` and `clamp` in the unit's own type.
    Bounded,
    /// `Add`, `Sub`, `AddAssign`, `SubAssign` and `Sum`.
    Additive,
    /// `Neg`.
    Signed,
    /// `Mul<f64>`, `Div<f64>` and their assigns.
    Scalable,
    /// `Div<Self> -> f64`.
    Ratio,
    /// `Rem`.
    Modular,
    /// The position of a displacement type: `pos - pos`, `pos ± dur` and the assigns.
    Affine(Ident),
    /// `ZERO`, `new` and `get` of an integer count.
    Counted,
    /// A count's saturating `+`, `+=` and `Sum`.
    Saturating,
    /// `Serialize` and `Deserialize`: a float's refusing NaN and infinity through `finite`, a
    /// range-checked type's as its raw, read back through `TryFrom<Raw>`.
    Serde(SerdeArguments),
    /// A float's check that it is `NoUninit` (a gauge's value) and `Count` of a count, both of
    /// `tutti-rt-metrics`.
    Atomic,
    /// `Unit::CIRCULAR` is true: the value is a position on a circle.
    Circular,
}

/// What `Serde(..)` states.
#[derive(Default)]
pub(crate) struct SerdeArguments {
    /// The cargo feature the impls are written under, as `#[cfg(feature = "name")]`; without one
    /// they carry no `cfg`.
    pub(crate) feature: Option<LitStr>,
    /// Negative infinity is a value of the type: it is saved and read, as the text `"-inf"` in a
    /// format for people.
    pub(crate) negative_infinity: bool,
}

/// Every ability's name as `#[unit(..)]` spells it, for the message of a misspelling.
pub(crate) const NAMES: &str = "Default, Ordered, Bounded, Additive, Signed, Scalable, Ratio, Modular, Affine(Dur), Counted, Saturating, Serde, Atomic, Circular";

impl Ability {
    /// The ability a name spells, with its argument when it takes one.
    pub(crate) fn named(name: &str, argument: Option<Ident>) -> Option<Self> {
        Some(match (name, argument) {
            ("Affine", Some(dur)) => Self::Affine(dur),
            (_, Some(_)) | ("Affine", None) => return None,
            ("Default", None) => Self::Default,
            ("Ordered", None) => Self::Ordered,
            ("Bounded", None) => Self::Bounded,
            ("Additive", None) => Self::Additive,
            ("Signed", None) => Self::Signed,
            ("Scalable", None) => Self::Scalable,
            ("Ratio", None) => Self::Ratio,
            ("Modular", None) => Self::Modular,
            ("Counted", None) => Self::Counted,
            ("Saturating", None) => Self::Saturating,
            ("Serde", None) => Self::Serde(SerdeArguments::default()),
            ("Atomic", None) => Self::Atomic,
            ("Circular", None) => Self::Circular,
            _ => return None,
        })
    }

    pub(crate) fn name(&self) -> &'static str {
        match self {
            Self::Default => "Default",
            Self::Ordered => "Ordered",
            Self::Bounded => "Bounded",
            Self::Additive => "Additive",
            Self::Signed => "Signed",
            Self::Scalable => "Scalable",
            Self::Ratio => "Ratio",
            Self::Modular => "Modular",
            Self::Affine(_) => "Affine",
            Self::Counted => "Counted",
            Self::Saturating => "Saturating",
            Self::Serde(_) => "Serde",
            Self::Atomic => "Atomic",
            Self::Circular => "Circular",
        }
    }

    /// Whether a unit of this form may list the ability.
    pub(crate) fn fits(&self, form: Form) -> bool {
        match (self, form) {
            (Self::Atomic | Self::Serde(_), Form::Ranged) => true,
            (Self::Atomic, _) => true,
            (Self::Circular, form) => form == Form::Float,
            (Self::Counted | Self::Saturating, Form::Count) => true,
            (Self::Counted | Self::Saturating, _) => false,
            (_, Form::Float) => true,
            _ => false,
        }
    }
}

/// What every unit without a range has: a float's `new`, `get`, `finite`, `Quantity`, `Unit`,
/// `Display` a count's `Display`. There is no `From<raw>` and no `From<Self> for raw`: a bare
/// number becomes a unit by `new` and leaves by `get`, named at the call site.
pub(crate) fn base(target: Target, form: Form, circular: bool) -> TokenStream2 {
    let Target { ty, .. } = target;
    let units = units_crate();
    let display = quote! {
        impl ::core::fmt::Display for #ty {
            #[inline]
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                ::core::fmt::Display::fmt(&self.0, f)
            }
        }
    };
    if form != Form::Float {
        return display;
    }
    quote! {
        impl #ty {
            /// Creates a value from an `f64` that is already in this unit.
            ///
            /// The number is stored as it is: it is not converted or checked, and NaN
            /// and infinity are accepted.
            #[inline]
            pub const fn new(v: f64) -> Self { Self(v) }

            /// Returns the value.
            #[inline]
            pub const fn get(self) -> f64 { self.0 }
        }

        impl #ty {
            /// Creates a value from an `f64` that is already in this unit, or returns `None`
            /// if it is NaN or an infinity.
            ///
            /// This is the constructor for a number that enters from outside (a document, a
            /// parser, a foreign or app-supplied value), where [`new`](Self::new), whose
            /// arithmetic can make a NaN anyway, stays total. A finite value is kept as it is,
            /// `-0.0` included.
            #[inline]
            #[must_use]
            pub const fn finite(raw: f64) -> ::core::option::Option<Self> {
                if raw.is_finite() {
                    ::core::option::Option::Some(Self(raw))
                } else {
                    ::core::option::Option::None
                }
            }
        }

        impl #units::Quantity for #ty {
            #[inline]
            fn get(self) -> f64 { self.0 }
        }

        impl #units::Unit for #ty {
            const CIRCULAR: bool = #circular;

            #[inline]
            fn from_raw(v: f64) -> Self { Self(v) }
        }

        #display
    }
}

/// The impls one ability writes for a unit of `form`.
pub(crate) fn write(target: Target, ability: &Ability, form: Form) -> TokenStream2 {
    let Target { ty, raw, .. } = target;
    match ability {
        Ability::Default => quote! {
            impl #ty {
                /// The value zero.
                pub const ZERO: Self = Self(0.0);
            }

            impl ::core::default::Default for #ty {
                /// Returns [`ZERO`](Self::ZERO).
                #[inline]
                fn default() -> Self { Self::ZERO }
            }
        },
        Ability::Ordered => quote! {
            impl ::core::cmp::PartialOrd for #ty {
                #[inline]
                fn partial_cmp(&self, other: &Self) -> ::core::option::Option<::core::cmp::Ordering> {
                    self.0.partial_cmp(&other.0)
                }
            }
        },
        Ability::Bounded => quote! {
            impl #ty {
                /// Returns the smaller of `self` and `other`.
                #[inline]
                #[must_use]
                pub fn min(self, other: Self) -> Self {
                    Self(<f64>::min(self.0, other.0))
                }
                /// Returns the larger of `self` and `other`.
                #[inline]
                #[must_use]
                pub fn max(self, other: Self) -> Self {
                    Self(<f64>::max(self.0, other.0))
                }
                /// Returns `self` limited to `min..=max`.
                ///
                /// # Panics
                ///
                /// Panics if `min > max`, like `f64::clamp`.
                #[inline]
                #[must_use]
                pub fn clamp(self, min: Self, max: Self) -> Self {
                    Self(<f64>::clamp(self.0, min.0, max.0))
                }
            }
        },
        Ability::Additive => quote! {
            impl ::core::iter::Sum for #ty {
                fn sum<I: ::core::iter::Iterator<Item = Self>>(iter: I) -> Self {
                    iter.fold(Self(0.0), |a, b| a + b)
                }
            }
            impl ::core::ops::Add for #ty {
                type Output = Self;
                #[inline]
                fn add(self, rhs: Self) -> Self {
                    Self(self.0 + rhs.0)
                }
            }
            impl ::core::ops::Sub for #ty {
                type Output = Self;
                #[inline]
                fn sub(self, rhs: Self) -> Self {
                    Self(self.0 - rhs.0)
                }
            }
            impl ::core::ops::AddAssign for #ty {
                #[inline]
                fn add_assign(&mut self, rhs: Self) {
                    self.0 += rhs.0;
                }
            }
            impl ::core::ops::SubAssign for #ty {
                #[inline]
                fn sub_assign(&mut self, rhs: Self) {
                    self.0 -= rhs.0;
                }
            }
        },
        Ability::Signed => quote! {
            impl ::core::ops::Neg for #ty {
                type Output = Self;
                #[inline]
                fn neg(self) -> Self {
                    Self(-self.0)
                }
            }
        },
        Ability::Scalable => quote! {
            impl ::core::ops::Mul<f64> for #ty {
                type Output = Self;
                #[inline]
                fn mul(self, k: f64) -> Self {
                    Self(self.0 * k)
                }
            }
            impl ::core::ops::Div<f64> for #ty {
                type Output = Self;
                #[inline]
                fn div(self, k: f64) -> Self {
                    Self(self.0 / k)
                }
            }
            impl ::core::ops::MulAssign<f64> for #ty {
                #[inline]
                fn mul_assign(&mut self, k: f64) {
                    self.0 *= k;
                }
            }
            impl ::core::ops::DivAssign<f64> for #ty {
                #[inline]
                fn div_assign(&mut self, k: f64) {
                    self.0 /= k;
                }
            }
        },
        Ability::Ratio => quote! {
            impl ::core::ops::Div for #ty {
                type Output = f64;
                #[inline]
                fn div(self, rhs: Self) -> f64 {
                    self.0 / rhs.0
                }
            }
        },
        Ability::Modular => quote! {
            impl ::core::ops::Rem for #ty {
                type Output = Self;
                #[inline]
                fn rem(self, rhs: Self) -> Self {
                    Self(self.0 % rhs.0)
                }
            }
        },
        Ability::Affine(dur) => quote! {
            impl ::core::ops::Sub<#ty> for #ty {
                type Output = #dur;
                #[inline]
                fn sub(self, rhs: #ty) -> #dur {
                    #dur(self.0 - rhs.0)
                }
            }
            impl ::core::ops::Add<#dur> for #ty {
                type Output = #ty;
                #[inline]
                fn add(self, rhs: #dur) -> #ty {
                    #ty(self.0 + rhs.0)
                }
            }
            impl ::core::ops::Sub<#dur> for #ty {
                type Output = #ty;
                #[inline]
                fn sub(self, rhs: #dur) -> #ty {
                    #ty(self.0 - rhs.0)
                }
            }
            impl ::core::ops::AddAssign<#dur> for #ty {
                #[inline]
                fn add_assign(&mut self, rhs: #dur) {
                    self.0 += rhs.0;
                }
            }
            impl ::core::ops::SubAssign<#dur> for #ty {
                #[inline]
                fn sub_assign(&mut self, rhs: #dur) {
                    self.0 -= rhs.0;
                }
            }
        },
        Ability::Counted => quote! {
            impl #ty {
                /// The count zero.
                pub const ZERO: #ty = #ty(0);

                /// Creates a count from a number.
                #[inline]
                #[must_use]
                pub const fn new(v: #raw) -> Self {
                    Self(v)
                }

                /// Returns the number counted.
                #[inline]
                #[must_use]
                pub const fn get(self) -> #raw {
                    self.0
                }
            }
        },
        Ability::Saturating => quote! {
            /// Adds two counts, stopping at the largest value instead of wrapping.
            impl ::core::ops::Add for #ty {
                type Output = Self;
                #[inline]
                fn add(self, rhs: Self) -> Self {
                    Self(self.0.saturating_add(rhs.0))
                }
            }

            impl ::core::ops::AddAssign for #ty {
                #[inline]
                fn add_assign(&mut self, rhs: Self) {
                    self.0 = self.0.saturating_add(rhs.0);
                }
            }

            /// Adds up the counts, stopping at the largest value instead of wrapping.
            impl ::core::iter::Sum for #ty {
                fn sum<I: ::core::iter::Iterator<Item = Self>>(iter: I) -> Self {
                    iter.fold(Self::ZERO, |a, b| a + b)
                }
            }
        },
        Ability::Serde(arguments) => serde(target, form, arguments),
        Ability::Atomic => atomic(target, form),
        // Written into the `Unit` impl by `base`.
        Ability::Circular => quote! {},
    }
}

/// `Serialize` and `Deserialize` of a unit: a range-checked type's raw, read back through its
/// `TryFrom`, or a float's raw read back through `finite`, refusing NaN and infinity both ways.
/// With `negative_infinity` a float accepts that one value too.
fn serde(target: Target, form: Form, arguments: &SerdeArguments) -> TokenStream2 {
    // Under a feature each impl is `cfg`'d on it and noted on docs.rs; with none it carries no `cfg`.
    let gate = arguments
        .feature
        .as_ref()
        .map_or_else(TokenStream2::new, |name| {
            quote! {
                #[cfg(feature = #name)]
                #[cfg_attr(docsrs, doc(cfg(feature = #name)))]
            }
        });
    if form == Form::Ranged {
        return serde_ranged(target, &gate);
    }
    let Target { ty, .. } = target;
    if arguments.negative_infinity {
        return serde_with_negative_infinity(target, &gate);
    }
    let only_finite = format!("a {ty} is finite");
    quote! {
        /// Serializes the value as an `f64`.
        ///
        /// # Errors
        ///
        /// Returns an error if the value is NaN or an infinity.
        #gate
        impl ::serde::Serialize for #ty {
            fn serialize<S: ::serde::Serializer>(
                &self,
                serializer: S,
            ) -> ::core::result::Result<S::Ok, S::Error> {
                if !self.0.is_finite() {
                    ::core::result::Result::Err(::serde::ser::Error::custom(#only_finite))
                } else {
                    serializer.serialize_f64(self.0)
                }
            }
        }

        /// Deserializes the value from an `f64`.
        ///
        /// # Errors
        ///
        /// Returns an error if the input is not an `f64`, or is NaN or an infinity.
        #gate
        impl<'de> ::serde::Deserialize<'de> for #ty {
            fn deserialize<D: ::serde::Deserializer<'de>>(
                deserializer: D,
            ) -> ::core::result::Result<Self, D::Error> {
                let raw = <f64 as ::serde::Deserialize>::deserialize(deserializer)?;
                Self::finite(raw).ok_or_else(|| ::serde::de::Error::custom(#only_finite))
            }
        }
    }
}

/// `Serialize` and `Deserialize` of a float for which negative infinity is a value, such as a
/// level that can be silence. A format for people gets the text `"-inf"` for it, since JSON has no
/// number for it; a binary format gets the number, and reads only a number, since it cannot say
/// which of the two comes next. NaN and positive infinity are refused both ways.
fn serde_with_negative_infinity(target: Target, gate: &TokenStream2) -> TokenStream2 {
    let Target { ty, .. } = target;
    let refused = format!("a {ty} is neither NaN nor positive infinity");
    let expected = format!("a number or \"-inf\" for a {ty}");
    quote! {
        /// Serializes the value as an `f64`, and negative infinity as the text `"-inf"` in a
        /// human-readable format.
        ///
        /// # Errors
        ///
        /// Returns an error if the value is NaN or positive infinity.
        #gate
        impl ::serde::Serialize for #ty {
            fn serialize<S: ::serde::Serializer>(
                &self,
                serializer: S,
            ) -> ::core::result::Result<S::Ok, S::Error> {
                if self.0.is_nan() || self.0 == f64::INFINITY {
                    ::core::result::Result::Err(::serde::ser::Error::custom(#refused))
                } else if self.0 == f64::NEG_INFINITY && serializer.is_human_readable() {
                    serializer.serialize_str("-inf")
                } else {
                    serializer.serialize_f64(self.0)
                }
            }
        }

        /// Deserializes the value from an `f64`, or, in a human-readable format, from a text:
        /// `"-inf"` or a finite number.
        ///
        /// # Errors
        ///
        /// Returns an error if the input is none of these, or is NaN or positive infinity.
        #gate
        impl<'de> ::serde::Deserialize<'de> for #ty {
            fn deserialize<D: ::serde::Deserializer<'de>>(
                deserializer: D,
            ) -> ::core::result::Result<Self, D::Error> {
                // With its feature `arbitrary_precision`, `serde_json` gives a number as a map
                // of one entry: this key, and the number's text.
                struct NumberMapKey;
                impl<'de> ::serde::de::DeserializeSeed<'de> for NumberMapKey {
                    type Value = bool;
                    fn deserialize<D: ::serde::Deserializer<'de>>(
                        self,
                        deserializer: D,
                    ) -> ::core::result::Result<bool, D::Error> {
                        deserializer.deserialize_str(self)
                    }
                }
                impl<'de> ::serde::de::Visitor<'de> for NumberMapKey {
                    type Value = bool;
                    fn expecting(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                        f.write_str(#expected)
                    }
                    fn visit_str<E: ::serde::de::Error>(self, key: &str) -> ::core::result::Result<bool, E> {
                        ::core::result::Result::Ok(key == "$serde_json::private::Number")
                    }
                }

                struct NumberMapText;
                impl<'de> ::serde::de::DeserializeSeed<'de> for NumberMapText {
                    type Value = f64;
                    fn deserialize<D: ::serde::Deserializer<'de>>(
                        self,
                        deserializer: D,
                    ) -> ::core::result::Result<f64, D::Error> {
                        deserializer.deserialize_str(NumberOrNegativeInfinity)
                    }
                }

                struct NumberOrNegativeInfinity;
                impl<'de> ::serde::de::Visitor<'de> for NumberOrNegativeInfinity {
                    type Value = f64;
                    fn expecting(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                        f.write_str(#expected)
                    }
                    fn visit_f64<E: ::serde::de::Error>(self, number: f64) -> ::core::result::Result<f64, E> {
                        ::core::result::Result::Ok(number)
                    }
                    fn visit_i64<E: ::serde::de::Error>(self, number: i64) -> ::core::result::Result<f64, E> {
                        ::core::result::Result::Ok(number as f64)
                    }
                    fn visit_u64<E: ::serde::de::Error>(self, number: u64) -> ::core::result::Result<f64, E> {
                        ::core::result::Result::Ok(number as f64)
                    }
                    fn visit_i128<E: ::serde::de::Error>(self, number: i128) -> ::core::result::Result<f64, E> {
                        ::core::result::Result::Ok(number as f64)
                    }
                    fn visit_u128<E: ::serde::de::Error>(self, number: u128) -> ::core::result::Result<f64, E> {
                        ::core::result::Result::Ok(number as f64)
                    }
                    // A text is "-inf" or a finite number: some formats have every value as a
                    // text. No other text gives an infinity, not even a number too large to hold.
                    fn visit_str<E: ::serde::de::Error>(self, text: &str) -> ::core::result::Result<f64, E> {
                        if text == "-inf" {
                            return ::core::result::Result::Ok(f64::NEG_INFINITY);
                        }
                        match text.parse::<f64>() {
                            ::core::result::Result::Ok(number) if number.is_finite() => {
                                ::core::result::Result::Ok(number)
                            }
                            _ => ::core::result::Result::Err(E::invalid_value(
                                ::serde::de::Unexpected::Str(text),
                                &self,
                            )),
                        }
                    }
                    fn visit_map<A: ::serde::de::MapAccess<'de>>(
                        self,
                        mut map: A,
                    ) -> ::core::result::Result<f64, A::Error> {
                        match map.next_key_seed(NumberMapKey)? {
                            ::core::option::Option::Some(true) => map.next_value_seed(NumberMapText),
                            _ => ::core::result::Result::Err(::serde::de::Error::invalid_type(
                                ::serde::de::Unexpected::Map,
                                &self,
                            )),
                        }
                    }
                }

                let raw = if deserializer.is_human_readable() {
                    deserializer.deserialize_any(NumberOrNegativeInfinity)?
                } else {
                    <f64 as ::serde::Deserialize>::deserialize(deserializer)?
                };
                if raw.is_nan() || raw == f64::INFINITY {
                    ::core::result::Result::Err(::serde::de::Error::custom(#refused))
                } else {
                    ::core::result::Result::Ok(Self(raw))
                }
            }
        }
    }
}

/// `Serialize` and `Deserialize` of a range-checked type: the raw is written, and a raw the
/// range refuses fails to deserialize with the error's text, so a document cannot hold one.
fn serde_ranged(target: Target, gate: &TokenStream2) -> TokenStream2 {
    let Target { ty, raw, .. } = target;
    quote! {
        /// Serializes the value as its underlying number.
        #gate
        impl ::serde::Serialize for #ty {
            fn serialize<S: ::serde::Serializer>(
                &self,
                serializer: S,
            ) -> ::core::result::Result<S::Ok, S::Error> {
                ::serde::Serialize::serialize(&<#raw as ::core::convert::From<Self>>::from(*self), serializer)
            }
        }

        /// Deserializes the value from its underlying number.
        ///
        /// # Errors
        ///
        /// Returns an error if the input is not that number, or if the number is outside
        /// the range of the type.
        #gate
        impl<'de> ::serde::Deserialize<'de> for #ty {
            fn deserialize<D: ::serde::Deserializer<'de>>(
                deserializer: D,
            ) -> ::core::result::Result<Self, D::Error> {
                let raw = <#raw as ::serde::Deserialize>::deserialize(deserializer)?;
                <Self as ::core::convert::TryFrom<#raw>>::try_from(raw).map_err(::serde::de::Error::custom)
            }
        }
    }
}

/// For an `f64` unit (range-checked or not), a compile-time check that the type is `NoUninit`,
/// which is what `tutti_rt_metrics::gauge` needs of its value; the user derives `NoUninit` beside
/// `#[repr(transparent)]`, because a derive cannot write the `unsafe impl` (the crate forbids
/// unsafe code) or add a derive to the type it is written on. A value read from a gauge is one a
/// writer stored, so a range-checked unit is in range by construction. For a `u64` or `usize`
/// count, `Count` of one word, which a `usize` reads as `usize::MAX` when it does not fit. The
/// paths go through `tutti_units`: `Count` is under its `tutti_rt_metrics` re-export, which
/// its `metrics` feature gives, and the `NoUninit` check needs no feature.
fn atomic(target: Target, form: Form) -> TokenStream2 {
    let Target { ty, .. } = target;
    let cell = units_crate();
    match form {
        Form::Float | Form::Ranged => {
            quote! {
                // `Atomic` on a float unit needs `#[derive(NoUninit)]` and `#[repr(transparent)]`.
                const _: fn() = || {
                    fn needs_no_uninit<T: #cell::__NoUninit>() {}
                    needs_no_uninit::<#ty>();
                };
            }
        }
        Form::Count => {
            let wide = crate::range::primitive(target.raw).as_deref() == Some("usize");
            let (to, from, doc) = if wide {
                (
                    quote!(self.0 as u64),
                    quote!(Self(usize::try_from(count).unwrap_or(usize::MAX))),
                    "Stores the count as one 64-bit word. A word above `usize::MAX` is read back as `usize::MAX`.",
                )
            } else {
                (
                    quote!(self.0),
                    quote!(Self(count)),
                    "Stores the count as one 64-bit word.",
                )
            };
            quote! {
                #[doc = #doc]
                impl #cell::tutti_rt_metrics::Count for #ty {
                    type Words = [u64; 1];
                    #[inline]
                    fn to_words(self) -> [u64; 1] {
                        [#to]
                    }
                    #[inline]
                    fn from_words([count]: [u64; 1]) -> Self {
                        #from
                    }
                }
            }
        }
    }
}
