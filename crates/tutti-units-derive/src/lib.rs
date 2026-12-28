//! Derive macros that write unit types, switches and the parameter list of a struct.
//!
//! You reach them through other crates: `#[derive(Unit)]` through `tutti-units`, and
//! `#[derive(Stepped)]` and `#[derive(Controls)]` through `tutti-param`. Do not depend on this
//! crate directly.
//!
//! # Examples
//!
//! A unit of your own, with the operators you list and no others:
//!
//! ```
//! use tutti_units::Unit;
//!
//! #[derive(Clone, Copy, Debug, PartialEq, Unit)]
//! #[unit(Ordered, Additive)]
//! pub struct Metres(f64);
//!
//! assert_eq!(Metres::new(1.5) + Metres::new(2.0), Metres::new(3.5));
//! assert_eq!(Metres::finite(f64::NAN), None);
//! ```
//!
//! The `#[unit(..)]` attribute is described on [`Unit`](derive@Unit).
//!
//! # What the generated code names
//!
//! The code `Unit` writes names `::tutti_units` and `::core`, so your crate needs only
//! `tutti-units`, under exactly that name. The other two write `::tutti_param`, so your crate
//! needs `tutti-param`, under exactly that name.
#![forbid(unsafe_code)]

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;

/// Derives the constructor, accessors and operators of a tuple struct that wraps one number.
///
/// The `#[unit(..)]` attribute says what to generate. You choose the operators of a quantity, or a
/// saturating sum for a count, or a `range(..)` for a type that refuses values outside it. Every
/// type of `tutti-units` is written with this derive.
///
/// # Examples
///
/// A type that only holds values in a range:
///
/// ```
/// use tutti_units::Unit;
///
/// #[derive(Clone, Copy, Debug, PartialEq, Unit)]
/// #[unit(range(min = 0.0, max = 1.0, neutral = 0.5))]
/// pub struct Level(f64);
///
/// assert_eq!(Level::new(2.0), None);
/// assert_eq!(Level::default().get(), 0.5);
/// ```
///
/// # What you write
///
/// Write it on a tuple struct `Name(Raw)` with one private field and no generics. The struct must
/// also derive `Clone`, `Copy`, `Debug` and `PartialEq`, because a derive cannot add other derives.
///
/// An integer field also needs `Default`, `Eq`, `PartialOrd`, `Ord` and `Hash`. To serialize an
/// integer, add `serde(transparent)` behind your own `serde` feature.
///
/// # Errors at compile time
///
/// The derive refuses, naming the type and the reason:
///
/// - anything that is not a tuple struct with exactly one private field;
/// - a generic type;
/// - a repeated or unknown `#[unit(..)]` item;
/// - an ability that does not fit the field's type.
///
/// # The attribute
///
/// Each item of `#[unit(..)]` is the name of an *ability* (a group of impls) or `range(..)`.
///
/// A type may carry several `#[unit(..)]` attributes. They merge, and a repeat across them is
/// refused as within one. That is how one ability depends on a feature of your crate:
///
/// ```text
/// #[unit(Serde(feature = "serde"))]
/// #[unit(Ordered, Bounded, Atomic)]
/// ```
///
/// The forms are:
///
/// ```text
/// #[unit(Ordered, Bounded, Affine(Dur), Serde, Atomic)]  // a quantity over f64
/// #[unit(Counted, Saturating, Atomic)]                   // a count over an integer
/// #[unit(range(what = "..", valid = |raw| expr))]        // a range given by a test
/// #[unit(range(min = a, max = b))]                       // an integer interval
/// #[unit(range(min = a, max = b, neutral = n))]          // an f64 interval with a default
/// #[unit(range(min = a, max = b))]                       // an f64 interval with none
/// #[unit(range(bits = W))]                               // an unsigned integer of W bits
/// ```
///
/// ## A quantity over `f64`
///
/// The field is an `f64` and there is no `range(..)`. The derive generates `new`, `get`, `finite`,
/// and the impls of `Quantity`, `Unit` and `Display`.
///
/// `new` accepts any number, since the type's arithmetic can make a NaN anyway. `finite` is for a
/// number from a document, a parser or a foreign value: it returns `None` for NaN and infinity.
/// There is no `From<f64>` and no `From<Self> for f64`.
///
/// The type has the operators its abilities name, and no others:
///
/// | Ability | Generates |
/// | --- | --- |
/// | `Default` | the constant `ZERO` and `Default`; list it only where zero is the natural starting value |
/// | `Ordered` | `PartialOrd`, comparing the numbers |
/// | `Bounded` | `min`, `max` and `clamp`, taking and returning the type |
/// | `Additive` | `Add`, `Sub`, `AddAssign`, `SubAssign` and `Sum` (starting from zero) |
/// | `Signed` | `Neg` |
/// | `Scalable` | `*` and `/` by an `f64`, with the `*Assign` forms; not for a logarithmic quantity such as decibels, where multiplying would square the amplitude |
/// | `Ratio` | `Self / Self`, giving an `f64` |
/// | `Modular` | `Rem` |
/// | `Affine(Dur)` | for a position: `Self - Self` giving `Dur`, `Self + Dur` and `Self - Dur` with the `*Assign` forms, and no `Self + Self`; `Dur` is a tuple struct whose field is visible here |
/// | `Serde` | `Serialize` and `Deserialize` as an `f64`; NaN and infinity are refused both ways (see below for a type that holds negative infinity) |
/// | `Atomic` | a compile-time check that the type is `NoUninit`, the bound of a `tutti_rt_metrics::gauge` value |
/// | `Circular` | sets `Unit::CIRCULAR`, for an angle on a circle, so that a move between two values takes the shorter way round |
///
/// ## `Serde`
///
/// `Serde` needs the `serde` crate as a dependency of your crate, named `serde`. Bare `Serde` adds
/// no `cfg`.
///
/// `Serde(feature = "serde")` puts `#[cfg(feature = "serde")]` on every generated serde impl, and
/// tells docs.rs to show the feature.
///
/// `Serde(negative_infinity)` is for a type that holds negative infinity as a value, as a level in
/// decibels does for silence. That value is saved too: as the text `"-inf"` in a human-readable
/// format, since JSON has no number for it, and as the number in a binary one. NaN and positive
/// infinity stay refused. In a human-readable format a finite number is also read from a text, for
/// the formats that have every value as a text. Both arguments can be given together:
/// `Serde(feature = "serde", negative_infinity)`. A range states what a type holds, so a type with
/// `range(..)` takes no `negative_infinity`.
///
/// ## `Atomic`
///
/// `Atomic` makes the type a value that a *gauge* (a shared cell holding the latest value) can
/// keep. The derive cannot write the `unsafe` impl of `NoUninit`, so you derive it with the
/// `bytemuck` crate (its `derive` feature) beside `#[repr(transparent)]`. A type with a range needs
/// the same.
///
/// ```
/// use tutti_units::Unit;
///
/// /// A length in metres.
/// #[repr(transparent)]
/// #[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
/// #[unit(Ordered, Additive, Atomic)]
/// pub struct Length(f64);
///
/// let (mut writer, reader) = tutti_units::tutti_rt_metrics::gauge(Length::new(0.0));
/// writer.set(Length::new(2.5));
/// assert_eq!(reader.get(), Length::new(2.5));
///
/// let total = Length::new(1.5) + Length::new(2.0);
/// assert_eq!(total.get(), 3.5);
/// assert!(total > Length::new(3.0));
/// assert_eq!(Length::finite(f64::NAN), None);
/// assert_eq!(Length::finite(2.5), Some(Length::new(2.5)));
/// ```
///
/// ## A count over an integer
///
/// The field is a primitive integer and there is no `range(..)`. The derive generates `Display`,
/// plus what you list:
///
/// - `Counted`: `ZERO`, `new` and `get`.
/// - `Saturating` (needs `Counted`): `+`, `+=` and `Sum`, which stop at the largest value. A count
///   has no `-` or `*`.
/// - `Atomic`: `tutti_rt_metrics::Count`, for an atomic counter. It needs a `u64` or `usize` field,
///   and a `usize` is read back as `usize::MAX` if the stored number does not fit.
///
/// ```
/// use tutti_units::Unit;
///
/// /// A count of frames dropped.
/// #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Unit)]
/// #[unit(Counted, Saturating, Atomic)]
/// pub struct Dropped(u64);
///
/// use tutti_units::tutti_rt_metrics::Count;
/// assert_eq!(Dropped::from_words(Dropped::new(7).to_words()), Dropped::new(7));
/// assert_eq!(Dropped::new(u64::MAX) + Dropped::new(1), Dropped::new(u64::MAX));
/// assert_eq!(Dropped::ZERO.to_string(), "0");
/// ```
///
/// ## A type with a range
///
/// `range(..)` generates:
///
/// - `new`, which returns `None` for a value outside the range, and `get`;
/// - `TryFrom`, whose error is `OutOfRange<Self>`, and `From<Self>` for the field's type;
/// - `RangeChecked`, and for an `f64` field `Quantity`.
///
/// Only `Atomic` and `Serde` may be listed with it. `Serde` refuses a value outside the range when
/// deserializing, with the text of the error. Test every such type at its edges: inside builds, and
/// outside, NaN and the infinities included, is refused.
///
/// ### A range given by a test
///
/// `range(what = "..", valid = |raw| expr)` gives a description and a test. The description follows
/// "is not" in the error message, so write `within 1..=8` or `finite and above zero`.
///
/// `valid` is a `const` expression that returns `false` for NaN and infinity. The field's type must
/// be a single name, so `use` it first. `OutOfRange<Self>` is `Eq` exactly when the field is, so a
/// float, or a unit such as `Db`, can use the derive.
///
/// ```
/// use tutti_units::{OutOfRange, Unit};
///
/// /// How many voices, `1..=8`.
/// #[derive(Clone, Copy, Debug, PartialEq, Unit)]
/// #[unit(range(what = "within 1..=8", valid = |raw| raw >= 1 && raw <= 8))]
/// pub struct Voices(u8);
///
/// fn eq<T: Eq>() {}
/// eq::<OutOfRange<Voices>>();
/// assert_eq!(Voices::new(3).map(Voices::get), Some(3));
/// assert_eq!(Voices::new(0), None);
/// assert_eq!(Voices::try_from(9), Err(OutOfRange::<Voices>(9)));
/// assert_eq!(
///     Voices::try_from(9).unwrap_err().to_string(),
///     "Voices: 9 is not within 1..=8"
/// );
/// ```
///
/// A field that is a unit keeps its own operators, so its error is not `Eq`:
///
/// ```compile_fail
/// use tutti_units::{Db, OutOfRange, Unit};
///
/// /// A floor of at least -60 dB.
/// #[derive(Clone, Copy, Debug, PartialEq, Unit)]
/// #[unit(range(what = "a floor of at least -60 dB", valid = |raw| raw.get() >= -60.0))]
/// pub struct Floor(Db);
///
/// fn eq<T: Eq>() {}
/// eq::<OutOfRange<Floor>>();
/// ```
///
/// ### An integer interval
///
/// `range(min = a, max = b)`, with integer literals and an integer field, returns `None` outside
/// `a..=b`. It also generates `MIN` and `MAX`. A range that covers the whole integer type is an
/// error.
///
/// ```
/// use tutti_units::Unit;
///
/// /// A transposition in semitones.
/// #[derive(Clone, Copy, Debug, PartialEq, Unit)]
/// #[unit(range(min = -12, max = 12))]
/// pub struct Transpose(i8);
///
/// assert_eq!((Transpose::MIN.get(), Transpose::MAX.get()), (-12, 12));
/// assert_eq!(Transpose::new(13), None);
/// ```
///
/// ### A bit field
///
/// `range(bits = W)` is `0..=(1 << W) - 1` of an unsigned integer. It also generates `MIN` (zero),
/// `MAX` and `masked`. Use `masked` for a value cut out of a bit field, and `new` for any other.
///
/// ```
/// use tutti_units::{OutOfRange, Unit};
///
/// /// A 5-bit field.
/// #[derive(Clone, Copy, Debug, PartialEq, Unit)]
/// #[unit(range(bits = 5))]
/// pub struct Five(u8);
///
/// assert_eq!(Five::MIN.get(), 0);
/// assert_eq!(Five::MAX.get(), 31);
/// assert_eq!(Five::new(32), None);
/// assert_eq!(Five::masked(33).get(), 1);
/// assert_eq!(Five::try_from(32), Err(OutOfRange::<Five>(32)));
/// ```
///
/// The field must be unsigned, and a width as wide as the integer does not compile:
///
/// ```compile_fail
/// use tutti_units::Unit;
///
/// /// A field as wide as its integer.
/// #[derive(Clone, Copy, Debug, PartialEq, Unit)]
/// #[unit(range(bits = 8))]
/// pub struct Foo(u8);
/// ```
///
/// A signed field has no low-bits range and does not compile:
///
/// ```compile_fail
/// use tutti_units::Unit;
///
/// /// A signed field.
/// #[derive(Clone, Copy, Debug, PartialEq, Unit)]
/// #[unit(range(bits = 5))]
/// pub struct Signed(i8);
/// ```
///
/// ### An `f64` interval
///
/// `range(min = -1.0, max = 1.0, neutral = 0.0)` takes float literals, `f64::MAX` or
/// `f64::MIN_POSITIVE`, and an `f64` field. The interval is closed. It also generates:
///
/// - the constants `MIN`, `MAX` and, if `neutral` is given, `NEUTRAL`;
/// - `clamped`, which limits any `f64` to the interval (NaN gives the neutral value, an infinity
///   the nearer end), and `Unit::from_raw`, which is `clamped`;
/// - `min`, `max` and `clamp`, taking and returning the type;
/// - `PartialOrd`, `Display`, `Default` (the neutral value) and, when `min` is `-max`, `Neg`.
///
/// Use `clamped` on a hot path, for a value your code computes and cannot refuse. A value that
/// crosses an API goes through `new`.
///
/// Do not derive `Default` or `PartialOrd` yourself. The type never holds negative zero: `new`,
/// `from_raw` and `clamped` store `-0.0` as `+0.0`. The error text of `new` names the bounds.
///
/// ```
/// use tutti_units::Unit;
///
/// /// A tilt, `-1..=1`.
/// #[derive(Clone, Copy, Debug, PartialEq, Unit)]
/// #[unit(range(min = -1.0, max = 1.0, neutral = 0.0))]
/// pub struct Tilt(f64);
///
/// assert_eq!(Tilt::new(2.0), None);
/// assert_eq!(Tilt::from_raw(f64::NAN), Tilt::default());
/// assert_eq!(Tilt::from_raw(f64::INFINITY), Tilt::MAX);
/// assert_eq!(-Tilt::MAX, Tilt::MIN);
/// assert_eq!(Tilt::new(0.5).unwrap().max(Tilt::MIN), Tilt::new(0.5).unwrap());
/// ```
///
/// Leave `neutral` out where no value is the natural one. The type then has no `NEUTRAL` and no
/// `Default`, and a NaN becomes `MIN`:
///
/// ```
/// use tutti_units::Unit;
///
/// /// A strength above zero, up to the largest `f64`.
/// #[derive(Clone, Copy, Debug, PartialEq, Unit)]
/// #[unit(range(min = f64::MIN_POSITIVE, max = f64::MAX))]
/// pub struct Strength(f64);
///
/// assert_eq!(Strength::new(0.0), None);
/// assert_eq!(Strength::from_raw(f64::NAN), Strength::MIN);
/// assert_eq!(Strength::from_raw(f64::INFINITY), Strength::MAX);
/// ```
///
/// ```compile_fail,E0277
/// use tutti_units::Unit;
///
/// #[derive(Clone, Copy, Debug, PartialEq, Unit)]
/// #[unit(range(min = 0.0, max = 1.0))]
/// pub struct Share(f64);
///
/// let _ = Share::default();
/// ```
#[proc_macro_derive(Unit, attributes(unit))]
pub fn derive_unit(input: TokenStream) -> TokenStream {
    unit::expand(input.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Derives `Stepped` for an enum with no fields, such as a switch or a waveform choice.
///
/// Its *steps* are the variants in the order written, whatever their discriminants. An index past
/// the last gives the last variant.
///
/// # Examples
///
/// ```
/// use tutti_param::Stepped;
///
/// #[derive(Clone, Copy, Debug, PartialEq, Stepped)]
/// enum Wave {
///     Sine,
///     Saw,
///     Square,
/// }
///
/// assert_eq!(Wave::COUNT, 3);
/// assert_eq!(Wave::Saw.to_step(), 1);
/// assert_eq!(Wave::from_step(2), Wave::Square);
/// assert_eq!(Wave::from_step(40), Wave::Square);
/// ```
///
/// # Errors at compile time
///
/// The derive refuses, naming the type and the reason, a struct, a union, a generic enum, an empty
/// enum and an enum with a variant that has fields. The enum must be `Copy`, `PartialEq`, `Send`
/// and `Sync`, which `Stepped` requires.
#[proc_macro_derive(Stepped)]
pub fn derive_stepped(input: TokenStream) -> TokenStream {
    stepped::expand(input.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// The units crate's path as derived code names it: the one place the derive spells the
/// crate that owns `Quantity`.
fn units_crate() -> TokenStream2 {
    quote!(::tutti_units)
}

mod abilities;
mod attr;
mod controls;
mod range;
mod stepped;
mod unit;

#[cfg(test)]
mod tests;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

/// Derives `Controls` for a struct or enum whose fields hold parameters, to list them by name.
///
/// A field with `#[controls(skip)]` is left out. The page of the `Controls` trait in `tutti-param`
/// explains the names.
///
/// # Examples
///
/// ```
/// use tutti_param::{Controls, Param};
/// use tutti_units::{BeatDuration, Hz};
///
/// #[derive(Controls)]
/// enum Step {
///     Rate(Param<Hz>),
///     Division(Param<BeatDuration>),
/// }
///
/// let step = Step::Rate(Param::new(Hz::new(4.0)));
/// assert_eq!(step.params()[0].name(), "rate");
/// ```
///
/// # Errors at compile time
///
/// The derive refuses, naming the type and the reason, a struct without named fields, a union, an
/// empty enum, and a variant with several fields without names.
#[proc_macro_derive(Controls, attributes(controls))]
pub fn derive_controls(input: TokenStream) -> TokenStream {
    controls::expand(input.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
