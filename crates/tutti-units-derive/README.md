# tutti-units-derive

[![crates.io](https://img.shields.io/crates/v/tutti-units-derive.svg)](https://crates.io/crates/tutti-units-derive)
[![docs.rs](https://docs.rs/tutti-units-derive/badge.svg)](https://docs.rs/tutti-units-derive)
[![license](https://img.shields.io/crates/l/tutti-units-derive.svg)](#license)

`#[derive(Ranged)]` for a range-checked value type: a one-field tuple struct whose `new` refuses a raw it cannot hold instead of clamping. It writes `new`, a const `of` for literals, `get`, `TryFrom<Raw>`, `From<Self> for Raw` and the error type that carries the refused raw. For a closed `f64` interval it also writes `MIN`, `MAX`, a saturating `clamped`, ordering, `Display` and `Default`.

Add [`tutti-units`](https://crates.io/crates/tutti-units), which re-exports the derive, and do not depend on this crate directly: the code it writes names `::tutti_units`, so the deriving crate needs only `tutti-units`. A shape it cannot write (an enum, a generic type, a public field, a missing attribute) is a compile error that names the type and the reason.

## Example

```rust
use tutti_units::{Ranged, Unit};

/// A tilt, `-1..=1`.
#[derive(Clone, Copy, Debug, PartialEq, Ranged)]
#[ranged(error = TiltOutOfRange, min = -1.0, max = 1.0, neutral = 0.0)]
pub struct Tilt(f64);

assert_eq!(Tilt::new(2.0), None); // refused, never clamped
assert_eq!(Tilt::try_from(2.0), Err(TiltOutOfRange(2.0)));
assert_eq!(Tilt::of(0.5).get(), 0.5);
// `Unit::from_raw` saturates: a NaN reads the neutral, an infinity the nearer end.
assert_eq!(Tilt::from_raw(f64::NAN), Tilt::default());
assert_eq!(Tilt::from_raw(f64::INFINITY), Tilt::MAX);
```

See the [documentation](https://docs.rs/tutti-units) of the re-export for every form of the attribute.

Part of [tutti-units](https://github.com/tutti-audio/tutti-units): units of measure for audio code.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion
in this crate by you, as defined in the Apache-2.0 license, shall be dual licensed as above,
without any additional terms or conditions.
