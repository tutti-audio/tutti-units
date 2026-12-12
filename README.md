# tutti-units

[![CI](https://github.com/tutti-audio/tutti-units/actions/workflows/ci.yml/badge.svg)](https://github.com/tutti-audio/tutti-units/actions/workflows/ci.yml)
[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)
[![rust 1.100+](https://img.shields.io/badge/rust-1.100%2B-orange.svg)](rust-toolchain.toml)

Typed quantities for audio code: time, level, gain, pitch, tempo, ratios, counts and frames.

A frequency, a level in decibels and a time in seconds are all `f64` to the compiler, so
nothing stops a cutoff in milliseconds reaching a filter that wants hertz. Here each is its own
type, with only the operators that make sense for it: two times add, a time and a rate give a
frame count, two decibel levels do not multiply. A value with a range (a mix, a pan, a sample
rate) refuses what is out of range instead of clamping it. The crates are `no_std` and do not
allocate.

```rust
use tutti_units::{Db, Hz, Mix, SampleRate, Seconds};

let rate = SampleRate::new(48_000.0).unwrap();
let attack = Seconds::new(0.010);
assert_eq!(attack.to_samples(rate).get(), 480);

let cutoff = Hz::new(1_000.0);
let level = Db::new(-6.0);
assert!(Mix::new(1.5).is_none()); // out of range: refused, never clamped
# let _ = (cutoff, level);
```

## Crates

| Crate | What it is |
|---|---|
| [`tutti-units`](crates/tutti-units) | The unit types and their algebra. `no_std`, no allocation. |
| [`tutti-param`](crates/tutti-param) | `Param<U>`: a unit-typed value a control thread sets and audio code reads, never locking or allocating; `Stepped` for switches and modes. `no_std` with `alloc`; needs 64-bit atomics. |
| [`tutti-units-derive`](crates/tutti-units-derive) | `#[derive(Ranged)]`, used through `tutti-units`. |
| [`tutti-param-derive`](crates/tutti-param-derive) | `#[derive(Stepped)]`, used through `tutti-param`. |

`tutti-param` depends on `tutti-units`. Add the parent crates; the derive crates come with them.
For code on the audio thread itself (handing values to it, counting what it drops), see the
sibling repository [tutti-rt](https://github.com/tutti-audio/tutti-rt).

## Minimum Rust version

Rust 1.100, the toolchain `rust-toolchain.toml` pins. Raising it is a minor release.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in
these crates by you, as defined in the Apache-2.0 license, shall be dual licensed as above,
without any additional terms or conditions.
