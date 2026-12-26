# tutti-units

[![CI](https://github.com/tutti-audio/tutti-units/actions/workflows/ci.yml/badge.svg)](https://github.com/tutti-audio/tutti-units/actions/workflows/ci.yml)
[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)
[![rust 1.100+](https://img.shields.io/badge/rust-1.100%2B-orange.svg)](Cargo.toml)

Typed quantities for audio code: time, level, gain, pitch, tempo, ratios, counts and frames.

A frequency, a level in decibels and a time in seconds are all `f64` to the compiler, so
nothing stops a cutoff in milliseconds reaching a filter that wants hertz. Here each is its own
type, with only the operators that make sense for it: two times add, a time and a rate give a
frame count, two decibel levels do not multiply. A value with a range (a mix, a pan, a sample
rate) refuses what is out of range instead of clamping it. `tutti-units` is `no_std` and does not
allocate; `tutti-param`, `tutti-music`, `tutti-scala` and `tutti-tempo` are `no_std` with `alloc`.

```rust
use tutti_units::{Db, Hz, Mix, SampleRate, Seconds};

let rate = SampleRate::new(48_000.0).unwrap();
let attack = Seconds::new(0.010);
assert_eq!(attack.to_samples(rate).get(), 480);

// Levels in decibels add; a cutoff in hertz is its own type.
let cutoff = Hz::new(1_000.0);
assert_eq!(cutoff.get(), 1_000.0);
let level = Db::new(-6.0) + Db::new(3.0);
assert_eq!(level, Db::new(-3.0));
assert!(Mix::new(1.5).is_none()); // out of range: refused, never clamped
```

A hertz value and a decibel value cannot be added, and the compiler says so:

```rust,compile_fail,E0308
use tutti_units::{Db, Hz};

let _ = Hz::new(1_000.0) + Db::new(-6.0);
```

## What belongs here

This repository is value types only: a quantity, its range and checks, the conversions between quantities (a time and a rate give a frame count, a frequency and a rate give a phase increment, decibels give a gain) and the plain maths of its own quantity (`Phase::sin`, `Azimuth::shortest_arc_to`). A constant that is a fact about a quantity may carry a DSP name (`PhaseIncrement::NYQUIST`, half a cycle a frame). A value a user sets and an app stores stays here even when an algorithm reads it, for example `Ballistics`, an attack and a release time. Every crate here follows this rule, `tutti-music`, `tutti-tempo`, `tutti-curve` and `tutti-param` included.

It holds no logic: nothing that applies a value to a signal, no interpolation or stepping policy, no loop playback or per-frame clock, and no design margin, filter or smoothing figure. An algorithm's figures, margins and clamps live in its crate in [tutti-dsp](https://github.com/tutti-audio/tutti-dsp) (a one-pole coefficient is `tutti-dsp-section`'s); a playback clock or loop lives with the player. Views of audio data are [tutti-buffers](https://github.com/tutti-audio/tutti-buffers)'; real-time primitives are [tutti-rt](https://github.com/tutti-audio/tutti-rt)'s.

In the stack, `tutti-units` depends only on `tutti-rt-metrics` from tutti-rt, behind its `metrics` feature, which is off by default; tutti-buffers, tutti-midi-spec, tutti-midi-platform, tutti-midi and tutti-dsp are built on it.

## Crates

| Crate | What it is |
|---|---|
| [`tutti-units`](crates/tutti-units) | The unit types and their algebra. `no_std`, no allocation. |
| [`tutti-param`](crates/tutti-param) | `Param<V>`: a value that one thread can change while another reads it without blocking, with the unit in its type; `Stepped` for switches and modes; `Controls` for the parameters of a struct by name. `no_std` with `alloc`; needs 64-bit atomics. |
| [`tutti-music`](crates/tutti-music) | Notes, note values, time signatures and bar numbers, chords, scales and keys, temperaments and key mappings, and SMPTE timecode. `no_std` with `alloc`. |
| [`tutti-scala`](crates/tutti-scala) | Parses Scala scale files (`.scl`) and keyboard mappings (`.kbm`) into `tutti-music`'s temperaments and key mappings. `no_std` with `alloc`. |
| [`tutti-tempo`](crates/tutti-tempo) | `TempoMap`, which converts between beats, seconds and audio frames through tempo changes and ramps. `no_std` with `alloc`. |
| [`tutti-units-derive`](crates/tutti-units-derive) | `#[derive(Unit)]`, used through `tutti-units`, and `#[derive(Stepped)]` and `#[derive(Controls)]`, used through `tutti-param`. |

Add the crate you want; each of `tutti-param`, `tutti-music` and `tutti-tempo` uses only `tutti-units` (`tutti-tempo`'s doctests use `tutti-music` as a dev-dependency), `tutti-scala` uses `tutti-music` and `tutti-units`, and the derive crate comes with them. `tutti-param`, `tutti-music`, `tutti-scala` and `tutti-tempo` each re-export `tutti-units` as `<crate>::tutti_units`, so you can name the unit types without adding it; if you do add it, use the same version.
For code that runs inside an audio callback (passing values to it, counting what it could not
process), see the sibling repository [tutti-rt](https://github.com/tutti-audio/tutti-rt).

## Minimum Rust version

Rust 1.100, the toolchain `rust-toolchain.toml` pins. Raising it is a minor release.

## Releasing

`tutti-units` depends on `tutti-rt-metrics` from the sibling repository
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
