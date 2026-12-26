//! `#[derive(Unit)]`, re-exported by `tutti-units`, and `#[derive(Stepped)]` and
//! `#[derive(Controls)]`, re-exported by `tutti-param`.
//!
//! Add `tutti-units` and derive through it; do not depend on this crate directly. The code the
//! `Unit` derive writes names `::tutti_units` and `::core`, so the crate that uses it needs only
//! `tutti-units` (named exactly that). The code the other two write names `::tutti_param`,
//! so a crate that derives them depends on `tutti-param` (named exactly that).
//!
//! The `#[unit(..)]` attribute is documented on the derive, which `tutti-units` re-exports as
//! `tutti_units::Unit`.
#![forbid(unsafe_code)]

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;

/// Derives the constructor, accessors and operators of a tuple struct that wraps one number.
///
/// The `#[unit(..)]` attribute lists what to generate: operators for a quantity of `f64`, a
/// saturating sum for an integer count, or a `range(..)` for a type that refuses values outside
/// it. Every type of `tutti-units` is written with it.
///
/// It is written on a tuple struct `Name(Raw)` with one private field and no generics. The
/// struct must also derive `Clone`, `Copy`, `Debug` and `PartialEq` (a derive cannot add derives
/// to the struct it is written on), and for an integer field also `Default`, `Eq`,
/// `PartialOrd`, `Ord` and `Hash`. Add `serde(transparent)` behind the type's own `serde` feature
/// if the integer is to be serialized.
///
/// The derive refuses, with an error that names the type and the reason, anything that is not a
/// tuple struct with exactly one private field, a generic type, a repeated or unknown
/// `#[unit(..)]` item, and an ability that does not fit the field's type.
///
/// # The attribute
///
/// Each item of `#[unit(..)]` is either the name of an ability (a group of impls to generate,
/// such as `Ordered` or `Additive`) or `range(..)`. A type may carry several `#[unit(..)]`
/// attributes: they merge, and an ability or a `range(..)` repeated across them is refused as it
/// is within one. That is how a crate makes an ability depend on a feature of its own:
///
/// ```text
/// #[unit(Serde(feature = "serde"))]
/// #[unit(Ordered, Bounded, Atomic)]
/// ```
///
/// ```text
/// #[unit(Ordered, Bounded, Affine(Dur), Serde, Atomic)]          // a quantity over f64
/// #[unit(Counted, Saturating, Atomic)]                           // a count over an integer
/// #[unit(range(what = "..", valid = |raw| expr))]   // a range given by a test
/// #[unit(range(min = a, max = b))]                  // an integer interval
/// #[unit(range(min = a, max = b, neutral = n))]     // an f64 interval with a default
/// #[unit(range(min = a, max = b))]                  // an f64 interval with none (f64 field)
/// #[unit(range(bits = W))]                          // an unsigned integer of W bits
/// ```
///
/// ## A quantity over `f64`
///
/// The field is an `f64` and there is no `range(..)`. The derive generates `new`, `get`,
/// `finite`, and the impls of `Quantity`, `Unit` and `Display`. `new` is total, since the
/// type's arithmetic can make a NaN anyway; `finite` is the constructor for a number that
/// enters from outside (a document, a parser, a foreign value), and returns `None` for NaN and
/// an infinity. There is no `From<f64>` and
/// no `From<Self> for f64`: a number becomes a unit with `new` and leaves it with `get`. The
/// type has the operators that its abilities name and no others:
///
/// | Ability | Generates |
/// | --- | --- |
/// | `Default` | the constant `ZERO` and `Default`; list it only where zero is the natural starting value |
/// | `Ordered` | `PartialOrd`, comparing the numbers |
/// | `Bounded` | `min`, `max` and `clamp`, taking and returning the type |
/// | `Additive` | `Add`, `Sub`, `AddAssign`, `SubAssign` and `Sum` (starting from zero) |
/// | `Signed` | `Neg` |
/// | `Scalable` | multiplication and division by an `f64`, with the `*Assign` forms; do not use it for a logarithmic quantity such as decibels, where multiplying would square the amplitude |
/// | `Ratio` | `Self / Self`, giving an `f64` |
/// | `Modular` | `Rem` |
/// | `Affine(Dur)` | for a position type: `Self - Self` giving `Dur`, `Self + Dur` and `Self - Dur` with the `*Assign` forms, and no `Self + Self`; `Dur` must be a tuple struct whose field is visible where the position type is written |
/// | `Serde` | `Serialize` and `Deserialize` as an `f64`; NaN and infinity are refused in both directions, reading back through `finite` |
/// | `Atomic` | a compile-time check that the type is `NoUninit`, the bound of a `tutti_rt_metrics::gauge` value; you derive `NoUninit` beside `#[repr(transparent)]` |
/// | `Circular` | sets `Unit::CIRCULAR` to `true`, for a value that is an angle on a circle, so that a move between two values takes the shorter way round |
///
/// `Serde` requires the `serde` crate as a dependency of the crate where you write the derive,
/// named `serde`. Bare `Serde` generates no `cfg`; to make serde optional write
/// `Serde(feature = "serde")`, which puts `#[cfg(feature = "serde")]` and
/// `#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]` on every generated serde impl, so docs.rs
/// shows the feature.
///
/// `Atomic` makes the type a value a gauge can keep. The derive cannot write the `NoUninit`
/// impl (it is `unsafe`, and the crates forbid unsafe code), so you derive it with the `bytemuck`
/// crate, with its `derive` feature, beside `#[repr(transparent)]`; `Atomic` then refuses to
/// compile if the type is not `NoUninit`. A range-checked type needs the same: a gauge reads
/// back a value its writer stored, so the value is in range.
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
/// The field is a primitive integer and there is no `range(..)`. The derive generates `Display`.
/// `Counted` adds `ZERO`, `new` and `get`. `Saturating` (which needs `Counted`) adds `+`, `+=`
/// and `Sum`, which stop at the largest value instead of wrapping; a count has no `-` or `*`.
/// `Atomic` implements `tutti_rt_metrics::Count`, so the count can be kept in an atomic
/// counter; it requires a `u64` or `usize` field, and a `usize` is read back as `usize::MAX` if
/// the stored number does not fit.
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
/// ## A type that holds a range
///
/// `range(..)` generates `new`, which returns `None` for a value outside the range, `get`,
/// `TryFrom` (whose error is `OutOfRange<Self>`, one error type for every such type), a `From`
/// conversion back to the field's type, and the impl of `RangeChecked`. For an `f64` field it
/// also generates the impl of `Quantity`. Only `Atomic` and `Serde` may be listed with it:
/// `Atomic` needs `NoUninit` as above, and `Serde` refuses a value outside the range when
/// deserializing, with the text of the error. Test every such type at its edges: a value inside the range
/// builds, and one outside it, NaN and the infinities included, is refused.
///
/// The type must derive `Clone`, `Copy`, `Debug` and `PartialEq` beside `Unit`, as the examples
/// show: `get` takes `self` by value, which needs `Copy`.
///
/// `range(what = "..", valid = |raw| expr)` gives the range as a description and a test. The
/// description is shown after the words "is not" in the message of the error, so write it as
/// `within 1..=8` or `finite and above zero`. `valid` is a `const` expression that returns `true`
/// for a value in the range, and it must return `false` for NaN and for infinity. `OutOfRange<Self>`
/// is `Eq` exactly when the field is, so a float, or a unit such as `Db`, can use the derive. The
/// field's type must be written as a single name, so `use` it first.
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
/// `range(min = a, max = b)`, with integer literals and an integer field, gives the range in
/// place of `what` and `valid`. `new` returns `None` outside `a..=b`, and the derive also
/// generates the constants `MIN` and `MAX`. A range that covers every value of the integer type
/// is an error.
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
/// `range(bits = W)` in place of `what` and `valid` is the range `0..=(1 << W) - 1` of an
/// unsigned integer field. It also generates the constants `MIN` (zero) and `MAX`, and
/// `masked`, which discards all but the low `W` bits of a number; use it for a value cut out of
/// a bit field, and `new` for any other.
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
/// `range(min = -1.0, max = 1.0, neutral = 0.0)`, with float literals (or `f64::MAX` or `f64::MIN_POSITIVE`) and an
/// `f64` field, gives a closed interval in place of `what` and `valid`. `new` returns `None`
/// outside it. The derive also generates:
///
/// - the constants `MIN`, `MAX` and `NEUTRAL` (`neutral` given only);
/// - `clamped`, which limits any `f64` to the interval (NaN gives the neutral value and an
///   infinity gives the nearer end), and `Unit::from_raw`, which is `clamped`. `clamped` is the
///   escape for a hot path, for a value the code computes and cannot refuse; a value that
///   crosses an API goes through `new`;
/// - `min`, `max` and `clamp`, taking and returning the type;
/// - `PartialOrd`, `Display`, `Default` (the neutral value) and, when `min` is `-max`, `Neg`.
///
/// Do not derive `Default` or `PartialOrd` yourself, and leave `neutral` out where no value is the
/// one to rest at: `range(min = a, max = b)` over an `f64` field gives the same interval without
/// `NEUTRAL` and without `Default`, and `clamped` (and so `from_raw`) turns NaN into `MIN`. The
/// error text of `new` names the bounds, a very small one in exponent form. The type never holds negative zero: `new`,
/// `from_raw` and `clamped` store `-0.0` as `+0.0`.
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
/// Without `neutral` the type has no `Default`, and a NaN becomes `MIN`:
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

/// `#[derive(Stepped)]` for a fieldless enum: its steps are its variants in declaration
/// order, whatever their discriminants, and the last variant holds for any index past it.
///
/// The derive refuses, with an error that names the type and the reason, a struct, a union, a
/// generic enum, an empty enum and an enum with a variant that has fields. The enum must be
/// `Copy`, `PartialEq`, `Send` and `Sync`, which `Stepped` requires.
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
/// assert_eq!(Wave::from_step(40), Wave::Square); // holds at the last step
/// ```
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

/// Derives `Controls` for a struct or an enum whose fields hold parameters.
///
/// A field with `#[controls(skip)]` is left out. The trait's documentation in `tutti-param`
/// explains the names.
///
/// The derive refuses, with an error that names the type and the reason, a struct without named
/// fields, a union, an empty enum, and a variant with several fields without names.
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
#[proc_macro_derive(Controls, attributes(controls))]
pub fn derive_controls(input: TokenStream) -> TokenStream {
    controls::expand(input.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
