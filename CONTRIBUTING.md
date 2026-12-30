# Contributing

For people who change this repository. To use the crates, start at the [README](README.md).

## What belongs here

This repository is value types only: a quantity, its range and checks, the conversions between quantities (a time and a rate give a frame count, a frequency and a rate give a phase increment, decibels give a gain) and the plain maths of its own quantity (`Phase::sin`, `Azimuth::shortest_arc_to`). A constant that is a fact about a quantity may carry a DSP name (`PhaseIncrement::NYQUIST`, half a cycle a frame). A value a user sets and an app stores stays here even when an algorithm reads it, for example `Ballistics`, an attack and a release time. Every crate here follows this rule, `tutti-music`, `tutti-tempo` and `tutti-param` included.

It holds no logic: nothing that applies a value to a signal, no interpolation or stepping policy, no loop playback or per-frame clock, and no design margin, filter or smoothing figure. An algorithm's figures, margins and clamps live in its crate in [tutti-dsp](https://github.com/tutti-audio/tutti-dsp) (a one-pole coefficient is `tutti-dsp-section`'s); a playback clock or loop lives with the player. Views of audio data are [tutti-buffers](https://github.com/tutti-audio/tutti-buffers)'; real-time primitives are [tutti-rt](https://github.com/tutti-audio/tutti-rt)'s.

## Dependencies

In the stack, `tutti-units` depends only on `tutti-rt-metrics` from tutti-rt, behind its `metrics` feature, which is off by default; tutti-buffers, tutti-midi-spec, tutti-midi-platform, tutti-midi and tutti-dsp are built on it.

`tutti-units` also depends on `libm` for its maths, so that a result does not depend on the platform; on `thiserror` for the error types; on `tutti-units-derive` for `#[derive(Unit)]`; on `bytemuck` for `#[derive(NoUninit)]` on the float types and `#[derive(Zeroable)]` on `Samples`, `Frame` and `FrameOffset`; and on `serde` behind its feature.

Each of `tutti-param`, `tutti-music` and `tutti-tempo` uses only `tutti-units` of the crates here (`tutti-tempo`'s doctests use `tutti-music` as a dev-dependency), and the derive crate comes with them. `tutti-param`'s `notify` feature adds `tutti-rt-notify` from tutti-rt, and needs `std`.

## Checks

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo clippy --workspace --all-targets --no-default-features --locked -- -D warnings
cargo test --workspace --all-features --locked
CARGO_BUILD_RUSTFLAGS="--cfg tutti_param_loom" cargo test -p tutti-param --features notify --test bank_loom --test share_loom --release --locked
cargo test -p tutti-units --no-default-features --locked
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features --locked
cargo deny check
```

CI also builds for wasm and for targets without the standard library, checks the minimum dependency versions and what each published crate holds; see `.github/workflows/ci.yml`.

## Minimum Rust version

Rust 1.100, the toolchain `rust-toolchain.toml` pins. Raising it is a minor release.

## Releasing

`tutti-units` depends on `tutti-rt-metrics` from the sibling repository
[tutti-rt](https://github.com/tutti-audio/tutti-rt), a git dependency until that crate is
published, and crates.io refuses a crate with a git dependency. tutti-rt's crates are published
first; then `tutti-units`, and after it the crates that depend on it (release-plz publishes them in
dependency order).
