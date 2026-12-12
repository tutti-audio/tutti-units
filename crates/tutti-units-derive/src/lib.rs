//! `#[derive(Unit)]`, re-exported by [`tutti-units`](https://docs.rs/tutti-units), and
//! `#[derive(Stepped)]`, re-exported by [`tutti-param`](https://docs.rs/tutti-param).
//!
//! Add `tutti-units` and derive through it; do not depend on this crate directly. The code the
//! `Unit` derive writes names `::tutti_units` and `::core`, so the deriving crate needs only
//! `tutti-units` (named exactly that). The code the `Stepped` derive writes names `::tutti_param`,
//! so a crate that derives it depends on `tutti-param` (named exactly that).
//!
//! The grammar of `#[unit(..)]` is documented on the derive, which `tutti-units` re-exports as
//! [`tutti_units::Unit`](https://docs.rs/tutti-units/latest/tutti_units/derive.Unit.html).
#![forbid(unsafe_code)]

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::quote;

/// Writes a unit's impls from its `#[unit(..)]` list: a quantity's `new`, `get`, [`Quantity`](https://docs.rs/tutti-units/latest/tutti_units/trait.Quantity.html),
/// [`Unit`](https://docs.rs/tutti-units/latest/tutti_units/trait.Unit.html) and `Display` and the algebra it names, a count's `ZERO` and saturating sum, or, with
/// `range(..)`, a range-checked type's constructor and `RangeChecked` impl. Every type of this
/// crate is written with it.
///
/// It is written on a tuple struct `Name(Raw)` with one private field and no generics. The
/// struct lists the derives it has beside `Unit`: `Clone`, `Copy`, `Debug` and `PartialEq` (a
/// derive cannot add derives to the struct it is written on, and the list keeps the struct honest
/// about what it is), and for an integer raw also `Default`, `Eq`, `PartialOrd`, `Ord` and `Hash`
/// and `serde(transparent)` behind the type's own `serde` gate. A struct, a union, an enum with named
/// fields, a generic type, a public field, a repeated or unknown attribute item and an ability
/// that does not fit the raw are compile errors that name the type and the reason.
///
/// # The attribute
///
/// `#[unit(item, ..)]`, whose items are abilities and `range(..)`. A type may carry several
/// `#[unit(..)]` attributes: they merge, and an ability or a `range(..)` repeated across them is
/// refused as it is within one. That is how a crate gates an ability behind a feature of its own:
///
/// ```text
/// #[cfg_attr(feature = "serde", unit(Serde))]
/// #[unit(Ordered, Bounded, Atomic)]
/// ```
///
/// ```text
/// #[unit(Ordered, Bounded, Affine(Dur), Serde, Atomic)]          // a quantity over f64
/// #[unit(Counted, Saturating, Atomic)]                           // a count over an integer
/// #[unit(range(what = "..", valid = |raw| expr))]   // a checked raw
/// #[unit(range(min = a, max = b))]                  // a checked integer interval
/// #[unit(range(min = a, max = b, neutral = n))]     // a checked f64 interval
/// #[unit(range(bits = W))]                          // a checked unsigned integer
/// ```
///
/// ## A quantity over `f64`
///
/// The raw is `f64` and there is no `range(..)`. The derive writes `new`, `get`, [`Quantity`](https://docs.rs/tutti-units/latest/tutti_units/trait.Quantity.html),
/// [`Unit`](https://docs.rs/tutti-units/latest/tutti_units/trait.Unit.html), `Display` and `finite_or`; there is no `From<f64>` and no `From<Self> for f64`, so a
/// bare number becomes a unit by `new` and leaves by `get`. The unit has exactly the operators
/// the abilities name:
///
/// | Ability | Writes |
/// | --- | --- |
/// | `Default` | `ZERO` and `Default`, zero: listed only where zero is the type's obvious resting value |
/// | `Ordered` | `PartialOrd` by magnitude |
/// | `Bounded` | `min`, `max` and `clamp` in the unit's own type |
/// | `Additive` | `Add`, `Sub`, `AddAssign`, `SubAssign` and `Sum` from zero |
/// | `Signed` | `Neg` |
/// | `Scalable` | `Mul<f64>`, `Div<f64>` and their assigns; never for a logarithmic unit |
/// | `Ratio` | `Div<Self> -> f64` |
/// | `Modular` | `Rem` |
/// | `Affine(Dur)` | `pos - pos -> Dur`, `pos ± Dur` and the assigns, no `pos + pos`; `Dur`'s field must be visible where the type is written |
/// | `Serde` | `Serialize` and `Deserialize` as the raw float, refusing NaN both ways and keeping an infinity, always written when named: the impls carry no `cfg`, so a crate with a `serde` feature names it through `cfg_attr` (a range-checked type's is described below) |
/// | `Atomic` | `tutti_rt_atomic_cell::AtomicWord`: the raw's bits, so a value round-trips bit for bit |
/// | `Circular` | `Unit::CIRCULAR` is true: the value is a position on a circle (a bearing), so a move between two takes the shorter way round |
///
/// `Serde` names `serde` and `Atomic` names `tutti-rt-atomic-cell`: the deriving crate has them
/// among its dependencies. The derive writes no `cfg` for either, so a crate that offers serde as
/// a feature lists `Serde` through `cfg_attr`, as above; `Atomic` needs `tutti-rt-atomic-cell` in
/// the deriving crate's dependencies whatever its features are.
///
/// ## A count over an integer
///
/// The raw is a primitive integer and there is no `range(..)`. The derive writes `Display`, and
/// `Counted` writes `ZERO`, `new` and `get`; `Saturating` (which needs `Counted`) writes `+`,
/// `+=` and `Sum`, clamped at the raw's maximum; a count has no `-` or `*`. `Atomic` writes
/// `tutti_rt_atomic_cell::Count` for a `u64` or `usize` raw: one tally, which a `usize` reads as
/// `usize::MAX` past its width.
///
/// ```
/// use tutti_units::Unit;
///
/// /// A count of frames dropped.
/// #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Unit)]
/// #[unit(Counted, Saturating)]
/// pub struct Dropped(u32);
///
/// assert_eq!(Dropped::new(u32::MAX) + Dropped::new(1), Dropped::new(u32::MAX));
/// assert_eq!(Dropped::ZERO.to_string(), "0");
/// ```
///
/// ## A range-checked type
///
/// `range(..)` writes `new`, `get`, `TryFrom<Raw>`, `From<Self> for Raw`,
/// [`RangeChecked`](https://docs.rs/tutti-units/latest/tutti_units/trait.RangeChecked.html) (the raw, the type's name and the range's words) and
/// [`Quantity`](https://docs.rs/tutti-units/latest/tutti_units/trait.Quantity.html) over an `f64` raw. The refused raw is
/// [`OutOfRange<Self>`](https://docs.rs/tutti-units/latest/tutti_units/struct.OutOfRange.html), one generic error for every range-checked
/// type: the derive writes no error type, and the calling crate needs only `tutti-units`. No other ability is written
/// beside it but `Atomic`, which decodes a word through `new`, so a word outside the range reads
/// `None`, and `Serde`, which writes the raw and reads it back through `TryFrom<Raw>`: a document cannot hold a refused raw, and loading one
/// fails with the error's text. Test every type at its edges: a raw inside the range
/// builds, and one outside it, NaN and the infinities included, is refused.
///
/// The type derives `Clone`, `Copy`, `Debug` and `PartialEq` beside `Unit`, as the examples show:
/// `get` takes `self` by value, which needs `Copy`.
///
/// `range(what = "..", valid = |raw| expr)` names the range's words (they read after "is not"
/// in the error) and the predicate, a `const` expression over the raw that a NaN or an
/// infinity must fail. `OutOfRange<Self>` is `Eq` exactly when the raw is, so a float raw, or a
/// unit raw such as `Db`, can use the derive. The raw is one name: import a type before naming
/// it here.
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
/// A unit raw keeps its own algebra, so its error is not `Eq`:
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
/// `range(min = a, max = b)` (integer literals, an integer raw) in place of `what` and `valid`
/// states a closed integer interval once: `new` refuses outside it, and the derive writes
/// `pub const MIN` and `MAX`, the interval's ends. A bound that is the integer's own end is not
/// compared, and an interval that is the whole integer is refused.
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
/// `range(bits = W)` in place of `what` and `valid` is the range `0..=(1 << W) - 1`
/// of an unsigned integer raw. It adds `pub const MIN` (zero), `pub const MAX` and
/// `pub const fn masked(raw)`, which keeps the low `W` bits of a raw the wire has just framed.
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
/// The raw is unsigned and a width as wide as the integer does not compile:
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
/// A signed raw has no low-bits range and does not compile:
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
/// `range(min = -1.0, max = 1.0, neutral = 0.0)` (float literals or `f64::MAX`, an
/// `f64` raw) in place of `what` and `valid` states a closed interval once: `new` refuses outside
/// it, and the derive writes `pub const MIN` and `MAX`, a const `clamped` (a NaN is the neutral,
/// an infinity its nearer end), the [`Unit`](https://docs.rs/tutti-units/latest/tutti_units/trait.Unit.html) impl (`from_raw` is `clamped`), the const `min`, `max`
/// and `clamp`, `PartialOrd`, `Display`, `Default` at the neutral and, when `min` is `-max`, `Neg`.
/// Every `f64` raw gets its [`Quantity`](https://docs.rs/tutti-units/latest/tutti_units/trait.Quantity.html). The type derives neither `Default` nor `PartialOrd`. An
/// `f64` raw never holds negative zero: `new`, `from_raw` and `clamped` store `raw + 0.0`, so a
/// -0.0 reads as +0.0.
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
#[proc_macro_derive(Unit, attributes(unit))]
pub fn derive_unit(input: TokenStream) -> TokenStream {
    unit::expand(input.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// `#[derive(Stepped)]` for a fieldless enum: its steps are its variants in declaration
/// order, whatever their discriminants, and the last variant holds for any index past it.
///
/// A struct, a union, a generic enum, an empty enum and a variant with fields are compile
/// errors that name the type and the reason. The enum must be `Copy`, `PartialEq`, `Send`
/// and `Sync`, which `Stepped` requires.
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
mod range;
mod stepped;
mod unit;

#[cfg(test)]
mod tests;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
