//! The abilities of `#[unit(..)]`: each writes the traits or methods its name promises.

use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::Ident;

use crate::unit::{Form, Target};
use crate::units_crate;

/// One ability a unit lists.
pub(crate) enum Ability {
    /// `Default`, the zero of the quantity.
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
    /// `Serialize` and `Deserialize` behind the `serde` feature: a float's refusing NaN, a
    /// range-checked type's as its raw, read back through `TryFrom<Raw>`.
    Serde,
    /// `AtomicWord` of a float and `Count` of a count, from `tutti-rt-atomic-cell`.
    Atomic,
    /// `Unit::CIRCULAR` is true: the value is a position on a circle.
    Circular,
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
            ("Serde", None) => Self::Serde,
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
            Self::Serde => "Serde",
            Self::Atomic => "Atomic",
            Self::Circular => "Circular",
        }
    }

    /// Whether a unit of this form may list the ability.
    pub(crate) fn fits(&self, form: Form) -> bool {
        match (self, form) {
            (Self::Atomic | Self::Serde, Form::Ranged) => true,
            (Self::Atomic, _) => true,
            (Self::Circular, form) => form == Form::Float,
            (Self::Counted | Self::Saturating, Form::Count) => true,
            (Self::Counted | Self::Saturating, _) => false,
            (_, Form::Float) => true,
            _ => false,
        }
    }
}

/// What every unit without a range has: a float's `new`, `get`, `Quantity`, `Unit`, `Display`
/// and `finite_or`, a count's `Display`. There is no `From<raw>` and no `From<Self> for raw`:
/// a bare number becomes a unit by `new` and leaves by `get`, named at the call site.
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
            /// Wraps a raw float already denominated in this unit.
            ///
            /// No conversion is performed — see the type's own docs for the
            /// range it expects and for any named converter that reaches it
            /// from another unit.
            #[inline]
            pub const fn new(v: f64) -> Self { Self(v) }

            /// Returns the raw float, discarding the unit.
            ///
            /// Reach for this at a boundary the unit types do not cross (C ABI,
            /// IPC, WIT), not to do arithmetic the type deliberately omits.
            #[inline]
            pub const fn get(self) -> f64 { self.0 }
        }

        impl #ty {
            /// This value when it is finite, else `fallback`, exactly: no clamping, and a
            /// finite `-0.0` is kept.
            #[inline]
            #[must_use]
            pub fn finite_or(self, fallback: Self) -> Self {
                if self.0.is_finite() { self } else { fallback }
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
            impl ::core::default::Default for #ty {
                /// Zero.
                #[inline]
                fn default() -> Self { Self(0.0) }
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
                /// Returns the smaller of the two, in this unit.
                #[inline]
                #[must_use]
                pub fn min(self, other: Self) -> Self {
                    Self(<f64>::min(self.0, other.0))
                }
                /// Returns the larger of the two, in this unit.
                #[inline]
                #[must_use]
                pub fn max(self, other: Self) -> Self {
                    Self(<f64>::max(self.0, other.0))
                }
                /// Clamps into `min..=max`, in this unit.
                ///
                /// # Panics
                ///
                /// Panics if `min > max`, matching the primitive's `clamp`.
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
                /// No count at all.
                pub const ZERO: #ty = #ty(0);

                /// Wraps a raw count.
                #[inline]
                #[must_use]
                pub const fn new(v: #raw) -> Self {
                    Self(v)
                }

                /// Returns the raw count.
                #[inline]
                #[must_use]
                pub const fn get(self) -> #raw {
                    self.0
                }
            }
        },
        Ability::Saturating => quote! {
            /// Counts sum. Saturating: a count overflows only on a corrupt input,
            /// and a clamped total beats a wrapped one near zero.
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

            /// The total of several counts, saturating as `+` does.
            impl ::core::iter::Sum for #ty {
                fn sum<I: ::core::iter::Iterator<Item = Self>>(iter: I) -> Self {
                    iter.fold(Self::ZERO, |a, b| a + b)
                }
            }
        },
        Ability::Serde => serde(target, form),
        Ability::Atomic => atomic(target, form),
        // Written into the `Unit` impl by `base`.
        Ability::Circular => quote! {},
    }
}

/// `Serialize` and `Deserialize` of a unit: a range-checked type's raw, read back through its
/// `TryFrom`, or a float's raw, refusing NaN both ways.
fn serde(target: Target, form: Form) -> TokenStream2 {
    if form == Form::Ranged {
        return serde_ranged(target);
    }
    let Target { ty, .. } = target;
    let never_nan = format!("a {ty} is never NaN");
    quote! {
        /// Writes the raw float, refusing NaN, so a state that saves also loads. An
        /// infinity is written, as the algebra keeps it.
        #[cfg(feature = "serde")]
        #[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
        impl ::serde::Serialize for #ty {
            fn serialize<S: ::serde::Serializer>(
                &self,
                serializer: S,
            ) -> ::core::result::Result<S::Ok, S::Error> {
                if self.0.is_nan() {
                    ::core::result::Result::Err(::serde::ser::Error::custom(#never_nan))
                } else {
                    serializer.serialize_f64(self.0)
                }
            }
        }

        /// Reads the raw float, refusing NaN: a stored quantity is a number. An
        /// infinity is kept, as the algebra keeps it.
        #[cfg(feature = "serde")]
        #[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
        impl<'de> ::serde::Deserialize<'de> for #ty {
            fn deserialize<D: ::serde::Deserializer<'de>>(
                deserializer: D,
            ) -> ::core::result::Result<Self, D::Error> {
                let raw = <f64 as ::serde::Deserialize>::deserialize(deserializer)?;
                if raw.is_nan() {
                    ::core::result::Result::Err(::serde::de::Error::custom(#never_nan))
                } else {
                    ::core::result::Result::Ok(Self(raw))
                }
            }
        }
    }
}

/// `Serialize` and `Deserialize` of a range-checked type: the raw is written, and a raw the
/// range refuses fails to deserialize with the error's text, so a document cannot hold one.
fn serde_ranged(target: Target) -> TokenStream2 {
    let Target { ty, raw, .. } = target;
    quote! {
        #[cfg(feature = "serde")]
        #[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
        impl ::serde::Serialize for #ty {
            fn serialize<S: ::serde::Serializer>(
                &self,
                serializer: S,
            ) -> ::core::result::Result<S::Ok, S::Error> {
                ::serde::Serialize::serialize(&<#raw as ::core::convert::From<Self>>::from(*self), serializer)
            }
        }

        #[cfg(feature = "serde")]
        #[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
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

/// `AtomicWord` of an `f64` unit (the raw's bits, so a value round-trips bit for bit at full
/// width; a range-checked unit decodes through its own `new`, which refuses a word outside its
/// range) or `Count` of a `u64` or `usize` count (one tally, which a `usize` reads as
/// `usize::MAX` past its width).
fn atomic(target: Target, form: Form) -> TokenStream2 {
    let Target { ty, .. } = target;
    match form {
        Form::Float | Form::Ranged => {
            let decode = if form == Form::Ranged {
                quote!(Self::new(f64::from_bits(word)))
            } else {
                quote!(::core::option::Option::Some(Self(f64::from_bits(word))))
            };
            quote! {
                impl ::tutti_rt_atomic_cell::AtomicWord for #ty {
                    #[inline]
                    fn to_word(self) -> u64 {
                        self.0.to_bits()
                    }

                    #[inline]
                    fn from_word(word: u64) -> ::core::option::Option<Self> {
                        #decode
                    }
                }
            }
        }
        Form::Count => {
            let wide = crate::range::primitive(target.raw).as_deref() == Some("usize");
            let (to, from, doc) = if wide {
                (
                    quote!(self.0 as u64),
                    quote!(Self(usize::try_from(count).unwrap_or(usize::MAX))),
                    "The count as a counter's one tally. A tally past `usize::MAX` reads as `usize::MAX`.",
                )
            } else {
                (
                    quote!(self.0),
                    quote!(Self(count)),
                    "The count as a counter's one tally.",
                )
            };
            quote! {
                #[doc = #doc]
                impl ::tutti_rt_atomic_cell::Count for #ty {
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
