# tutti-units

[![CI](https://github.com/tutti-audio/tutti-units/actions/workflows/ci.yml/badge.svg)](https://github.com/tutti-audio/tutti-units/actions/workflows/ci.yml)
[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)
[![rust 1.100+](https://img.shields.io/badge/rust-1.100%2B-orange.svg)](Cargo.toml)

Types for audio quantities such as hertz, decibels, seconds and beats, so that a Rust program cannot mix them up.

- Keep frequencies, levels, times and sample counts apart, checked when you compile.
- Refuse impossible settings, such as a sample rate of zero or a pan past hard right.
- Convert between time, frames, beats, pitch and level by named methods.
- Work with notes, scales, tempo changes and SMPTE timecode.
- Safe to use in a real-time audio callback.

## Example

```toml
[dependencies]
tutti-units = { git = "https://github.com/tutti-audio/tutti-units" }
```

```rust
use tutti_units::{Db, Mix, SampleRate, Seconds};

fn main() {
    let rate = SampleRate::new(48_000.0).unwrap();
    let attack = Seconds::new(0.010);
    assert_eq!(attack.to_samples(rate).get(), 480);

    // Levels in decibels add.
    assert_eq!(Db::new(-6.0) + Db::new(3.0), Db::new(-3.0));
    // Out of range is refused, never silently changed.
    assert!(Mix::new(1.5).is_none());
}
```

If you also use another tutti-audio crate, give this dependency the `rev` that crate is built with, or Cargo builds two copies whose types do not match.

## The crates

| Looking for | Use |
|---|---|
| Hertz, decibels, seconds, frames, sample rates, pitch intervals, beats and tempo | [`tutti-units`](crates/tutti-units) |
| Changing a setting from your interface while the audio callback reads it | [`tutti-param`](crates/tutti-param) |
| Notes, chords, scales, keys, tunings, time signatures, bar numbers and SMPTE timecode | [`tutti-music`](crates/tutti-music) |
| Turning beats into seconds or frames when the tempo changes | [`tutti-tempo`](crates/tutti-tempo) |
| The derive macro for a unit of your own (use it through `tutti-units`) | [`tutti-units-derive`](crates/tutti-units-derive) |

`tutti-param`, `tutti-music` and `tutti-tempo` re-export `tutti-units` as `<crate>::tutti_units`. If you add `tutti-units` yourself, use the same version.

For the code that runs inside an audio callback, see [tutti-rt](https://github.com/tutti-audio/tutti-rt). To read tuning files of the Scala program (`.scl` and `.kbm`), see [tutti-scala](https://github.com/tutti-audio/tutti-scala).

## Good to know

The crates work without the standard library (`no_std`). `tutti-units` does not allocate; the others need `alloc`, and `tutti-param` needs a target with 64-bit atomics.

Rust 1.100 or later; that minimum is raised only in a minor release. To work on this repository, see [CONTRIBUTING.md](CONTRIBUTING.md).

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in
these crates by you, as defined in the Apache-2.0 license, shall be dual licensed as above,
without any additional terms or conditions.
