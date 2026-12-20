# tutti-units-derive

[![crates.io](https://img.shields.io/crates/v/tutti-units-derive.svg)](https://crates.io/crates/tutti-units-derive)
[![docs.rs](https://docs.rs/tutti-units-derive/badge.svg)](https://docs.rs/tutti-units-derive)
[![license](https://img.shields.io/crates/l/tutti-units-derive.svg)](#license)

`#[derive(Unit)]` derives a unit-of-measure type from a tuple struct with one field, such as `struct Hz(f64)`. You choose the operators it supports with `#[unit(..)]`; operators you do not list do not exist. Every unit type in `tutti-units` is written with it.

- An `f64` quantity gets a total `new`, `get`, `finite` (`None` for NaN and infinity: the constructor for a number from outside, which `Serde` reads back through), `Quantity`, `Unit` and `Display`, and what it lists: `Ordered` (`<`), `Bounded` (`min`, `max`, `clamp`), `Additive` (`+` and `-`), `Signed` (unary `-`), `Scalable` (`*` and `/` by an `f64`), `Ratio` (a unit divided by the same unit gives an `f64`), `Modular` (`%`), `Affine(Dur)` (a position minus a position is a duration `Dur`), `Default` (zero), `Circular` (an angle on a circle), `Serde` (serialization) and `Atomic` (a check that the type can be a gauge's value: you derive `bytemuck::NoUninit` beside `#[repr(transparent)]`). Several `#[unit(..)]` attributes merge, so `Serde(feature = "serde")` makes its impls depend on a feature and notes it on docs.rs.
- An integer count gets `Display`, and `Counted` (`ZERO`, `new` and `get`), `Saturating` (`+` that stops at the largest value instead of overflowing) and `Atomic` where it lists them.
- With `range(..)` the type holds only the values of a range: `new` returns `None` for a value outside it instead of clamping, and the derive also generates `get`, `TryFrom`, `From<Self>` for the field's type and `RangeChecked`, whose `tutti_units::OutOfRange<Self>` error carries the rejected value. An integer range (`min = 1, max = 8`, or `bits = W`) also generates `MIN` and `MAX`. A closed `f64` interval also generates `MIN`, `MAX`, `clamped`, ordering, `Display` and `Default`.

`#[derive(Stepped)]` derives `tutti_param::Stepped` for an enum whose variants have no fields, such as a switch or a mode: variant `n` in the order written (not its discriminant) is step `n`, and any index at or past the end gives the last variant.

Add [`tutti-units`](https://crates.io/crates/tutti-units), which re-exports `Unit`, or [`tutti-param`](https://crates.io/crates/tutti-param), which re-exports `Stepped`, and do not depend on this crate directly: the code `Unit` writes names `::tutti_units`, so the crate that uses it needs only `tutti-units`, and the code `Stepped` writes names `::tutti_param`. The derive refuses, with an error that names the type and the reason, anything that is not a tuple struct with one private field, a generic type, an unknown ability, and an ability that does not fit the field's type.

## Example

```rust
use tutti_units::{OutOfRange, Unit};

/// A tilt, `-1..=1`.
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[unit(range(min = -1.0, max = 1.0, neutral = 0.0))]
pub struct Tilt(f64);

assert_eq!(Tilt::new(2.0), None); // refused, never clamped
assert_eq!(Tilt::try_from(2.0), Err(OutOfRange::<Tilt>(2.0)));
assert_eq!(Tilt::new(0.5).unwrap().get(), 0.5);
// `Unit::from_raw` limits the value: NaN gives the neutral value and an infinity the nearer end.
assert_eq!(Tilt::from_raw(f64::NAN), Tilt::default());
assert_eq!(Tilt::from_raw(f64::INFINITY), Tilt::MAX);

/// A strength above zero. With no `neutral` the type has no `Default`, and NaN becomes `MIN`.
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[unit(range(min = f64::MIN_POSITIVE, max = f64::MAX))]
pub struct Strength(f64);

assert_eq!(Strength::new(0.0), None);
assert_eq!(Strength::from_raw(f64::NAN), Strength::MIN);

/// A number of cycles.
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[unit(Ordered, Bounded, Additive, Signed, Scalable, Ratio)]
pub struct Cycles(f64);

assert_eq!(Cycles::new(440.0) / Cycles::new(220.0), 2.0);
```

See the documentation of [`Unit`](https://docs.rs/tutti-units/latest/tutti_units/derive.Unit.html), as re-exported by `tutti-units`, for the whole attribute grammar.

### Stepped

```rust
use tutti_param::Stepped;

#[derive(Clone, Copy, Debug, PartialEq, Stepped)]
enum Filter {
    LowPass,
    HighPass,
    BandPass,
}

assert_eq!(Filter::COUNT, 3);
assert_eq!(Filter::HighPass.to_step(), 1);
assert_eq!(Filter::from_step(2), Filter::BandPass);
assert_eq!(Filter::from_step(99), Filter::BandPass);
```

Part of [tutti-units](https://github.com/tutti-audio/tutti-units): units of measure for audio code.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion
in this crate by you, as defined in the Apache-2.0 license, shall be dual licensed as above,
without any additional terms or conditions.
