# tutti-units

[![CI](https://github.com/tutti-audio/tutti-units/actions/workflows/ci.yml/badge.svg)](https://github.com/tutti-audio/tutti-units/actions/workflows/ci.yml)
[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)
[![rust 1.88+](https://img.shields.io/badge/rust-1.88%2B-orange.svg)](Cargo.toml)

Typed quantities for audio code: time, level, gain, pitch, tempo, ratios, counts and frames.

A frequency, a level in decibels and a time in seconds are all `f64` to the compiler, so
nothing stops a cutoff in milliseconds reaching a filter that wants hertz. Here each is its own
type, with only the operators that make sense for it: two times add, a time and a rate give a
frame count, two decibel levels do not multiply. A value with a range (a mix, a pan, a sample
rate) refuses what is out of range instead of clamping it. `tutti-units` is `no_std` and does not
allocate; the others are `no_std` with `alloc`.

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
| [`tutti-param`](crates/tutti-param) | `Param<V>`: a unit-typed or stepped value a control thread sets and audio code reads, never locking or allocating; `Stepped` for switches and modes. `no_std` with `alloc`; needs 64-bit atomics. |
| [`tutti-music`](crates/tutti-music) | Notes, note values, time signatures and meter maps, bar numbers, chords, scales and keys, and SMPTE timecode. `no_std` with `alloc`. |
| [`tutti-tempo`](crates/tutti-tempo) | `TempoMap`: beats, seconds and frames through tempo changes and ramps; the frame clock, the loop range and the one beat-to-frame rule. `no_std` with `alloc`. |
| [`tutti-curve`](crates/tutti-curve) | Easing laws, fade laws and `Trajectory`: breakpoints on a beat axis, each with a value in a unit and the law of the piece it starts. `no_std` with `alloc`. |
| [`tutti-units-derive`](crates/tutti-units-derive) | `#[derive(Unit)]`, used through `tutti-units`, and `#[derive(Stepped)]`, used through `tutti-param`. |

`tutti-param`, `tutti-music`, `tutti-tempo` and `tutti-curve` each depend on `tutti-units` and on no other of them (`tutti-tempo`'s doctests use `tutti-music` as a dev-dependency). Add the parent crates; the derive crate comes with them.
For code on the audio thread itself (handing values to it, counting what it drops), see the
sibling repository [tutti-rt](https://github.com/tutti-audio/tutti-rt).

## Minimum Rust version

Rust 1.88, built and tested by the `msrv` CI job. `rust-toolchain.toml` pins a newer toolchain for development. Raising it is a minor release.

## Releasing

`tutti-units` depends on `tutti-rt-atomic-cell` from the sibling repository
[tutti-rt](https://github.com/tutti-audio/tutti-rt), a git dependency until that crate is
published, and crates.io refuses a crate with a git dependency. tutti-rt's crates are published
first; then `tutti-units`, and after it the crates that depend on it (release-plz publishes them in
dependency order).

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in
these crates by you, as defined in the Apache-2.0 license, shall be dual licensed as above,
without any additional terms or conditions.
