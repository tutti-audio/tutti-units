# tutti-units-derive

[![crates.io](https://img.shields.io/crates/v/tutti-units-derive.svg)](https://crates.io/crates/tutti-units-derive)
[![docs.rs](https://docs.rs/tutti-units-derive/badge.svg)](https://docs.rs/tutti-units-derive)
[![license](https://img.shields.io/crates/l/tutti-units-derive.svg)](#license)

`#[derive(Unit)]` for a unit of measure: a one-field tuple struct whose `#[unit(..)]` lists the algebra it has and nothing more. An `f64` quantity gets `new`, `get`, `Quantity`, `Unit` and `Display`, and each ability it names (`Ordered`, `Bounded`, `Additive`, `Signed`, `Scalable`, `Ratio`, `Modular`, `Affine(Dur)`, `Default`, `Serde`, `Atomic`; several `#[unit(..)]` attributes merge, so `#[cfg_attr(feature = "serde", unit(Serde))]` gates one). An integer count gets `Display` and `Counted`, `Saturating` and `Atomic` where it lists them. With `range(..)` it is a range-checked value type instead: `new` refuses a raw it cannot hold instead of clamping, and the derive writes `get`, `TryFrom<Raw>`, `From<Self> for Raw` and `RangeChecked`, which names the raw and the range for `tutti_units::OutOfRange<Self>`, the one error that carries the refused raw. An integer range (`min = 1, max = 8`, or `bits = W`) also writes `MIN` and `MAX`. For a closed `f64` interval it writes `MIN`, `MAX`, a saturating `clamped`, ordering, `Display` and `Default`.

`#[derive(Stepped)]` for a fieldless enum that is a switch or a mode: its steps are its variants in declaration order, whatever their discriminants, and decoding an index past the end gives the last variant, so reading it on the audio thread cannot fail.

Add [`tutti-units`](https://crates.io/crates/tutti-units), which re-exports `Unit`, or [`tutti-param`](https://crates.io/crates/tutti-param), which re-exports `Stepped`, and do not depend on this crate directly: the code `Unit` writes names `::tutti_units`, so the deriving crate needs only `tutti-units`, and the code `Stepped` writes names `::tutti_param`. A shape `Unit` cannot write (an enum, a generic type, a public field, an unknown ability, an ability that does not fit the raw) is a compile error that names the type and the reason.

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
// `Unit::from_raw` saturates: a NaN reads the neutral, an infinity the nearer end.
assert_eq!(Tilt::from_raw(f64::NAN), Tilt::default());
assert_eq!(Tilt::from_raw(f64::INFINITY), Tilt::MAX);

/// Frequency in Hertz.
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[unit(Ordered, Bounded, Additive, Signed, Scalable, Ratio)]
pub struct Cycles(f64);

assert_eq!(Cycles::new(440.0) / Cycles::new(220.0), 2.0);
```

See the [documentation](https://docs.rs/tutti-units) of the re-export for the whole attribute grammar.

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
