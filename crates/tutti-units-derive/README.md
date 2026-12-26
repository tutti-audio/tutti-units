# tutti-units-derive

[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)
[![rust 1.100+](https://img.shields.io/badge/rust-1.100%2B-orange.svg)](https://github.com/tutti-audio/tutti-units/blob/main/Cargo.toml)

Write your own unit types for audio code, with only the operators you choose, in a few lines.

- `#[derive(Unit)]` makes a unit, such as a length in metres, from a struct with one number in it.
- It can also make a type that refuses values outside a range.
- `#[derive(Stepped)]` turns an enum such as a waveform choice into the steps of a switch.
- `#[derive(Controls)]` lists the parameters of a struct by name.

Do not depend on this crate directly. Add `tutti-units`, which re-exports `Unit`, or `tutti-param`, which re-exports the other two. The generated code names those crates.

```toml
[dependencies]
tutti-units = { git = "https://github.com/tutti-audio/tutti-units" }
```

## Example

```rust
use tutti_units::{OutOfRange, Unit};

/// A tilt, `-1..=1`.
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[unit(range(min = -1.0, max = 1.0, neutral = 0.0))]
pub struct Tilt(f64);

/// A strength above zero. With no `neutral` the type has no `Default`, and NaN becomes `MIN`.
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[unit(range(min = f64::MIN_POSITIVE, max = f64::MAX))]
pub struct Strength(f64);

/// A number of cycles.
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[unit(Ordered, Bounded, Additive, Signed, Scalable, Ratio)]
pub struct Cycles(f64);

fn main() {
    assert_eq!(Tilt::new(2.0), None); // refused, never clamped
    assert_eq!(Tilt::try_from(2.0), Err(OutOfRange::<Tilt>(2.0)));
    assert_eq!(Tilt::new(0.5).unwrap().get(), 0.5);
    // `Unit::from_raw` limits the value: NaN gives the neutral value and an infinity the nearer end.
    assert_eq!(Tilt::from_raw(f64::NAN), Tilt::default());
    assert_eq!(Tilt::from_raw(f64::INFINITY), Tilt::MAX);

    assert_eq!(Strength::new(0.0), None);
    assert_eq!(Strength::from_raw(f64::NAN), Strength::MIN);

    assert_eq!(Cycles::new(440.0) / Cycles::new(220.0), 2.0);
}
```

The documentation of `Unit` lists everything `#[unit(..)]` accepts. Build it with `cargo doc --open -p tutti-units-derive`.

### Stepped

```rust
use tutti_param::Stepped;

#[derive(Clone, Copy, Debug, PartialEq, Stepped)]
enum Filter {
    LowPass,
    HighPass,
    BandPass,
}

fn main() {
    assert_eq!(Filter::COUNT, 3);
    assert_eq!(Filter::HighPass.to_step(), 1);
    assert_eq!(Filter::from_step(2), Filter::BandPass);
    assert_eq!(Filter::from_step(99), Filter::BandPass);
}
```

It needs Rust 1.100 or later.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion
in this crate by you, as defined in the Apache-2.0 license, shall be dual licensed as above,
without any additional terms or conditions.
