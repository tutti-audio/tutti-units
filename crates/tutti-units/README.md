# tutti-units

[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)
[![rust 1.100+](https://img.shields.io/badge/rust-1.100%2B-orange.svg)](https://github.com/tutti-audio/tutti-units/blob/main/Cargo.toml)

Types for audio quantities such as hertz, decibels, seconds and beats, so that a Rust program cannot mix them up.

- A frequency cannot be passed where a time is expected, and decibels cannot be multiplied like a plain factor.
- A setting with a range, such as a sample rate or a pan, refuses a value outside it.
- Named methods convert between time and frames, pitch and frequency, decibels and amplitude.
- Safe in a real-time audio callback: nothing allocates, and it works without the standard library.

## Example

```toml
[dependencies]
tutti-units = { git = "https://github.com/tutti-audio/tutti-units" }
```

```rust
use tutti_units::{Cents, Db, SampleRate, Samples, Seconds, Semitones};

fn main() {
    // A level in decibels becomes a factor to multiply a signal by.
    let trim = Db::new(-6.0);
    assert!((trim.to_amplitude().get() - 0.501_187).abs() < 1e-5);
    // Two gain stages in a row add their decibels.
    assert_eq!(trim + trim, Db::new(-12.0));

    // A time becomes a number of frames. The method name says how it rounds.
    let rate = SampleRate::HZ_48000;
    let block = Seconds::new(0.010_51); // 504.48 frames
    assert_eq!(block.to_samples_floor(rate), Samples::new(504));
    assert_eq!(block.to_samples_ceil(rate), Samples::new(505));

    // A sample rate cannot be zero.
    assert_eq!(SampleRate::new(0.0), None);

    // Pitch intervals convert by name too.
    assert_eq!(Cents::new(1200.0).to_semitones(), Semitones::new(12.0));
}
```

The [documentation of the crate](https://github.com/tutti-audio/tutti-units/blob/main/crates/tutti-units/src/lib.rs) says which type to use for what. Build it with `cargo doc --open -p tutti-units`.

The optional `serde` feature saves and loads values, and `metrics` lets counts be kept in [tutti-rt](https://github.com/tutti-audio/tutti-rt)'s counters. It needs Rust 1.100 or later; that minimum is raised only in a minor release.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion
in this crate by you, as defined in the Apache-2.0 license, shall be dual licensed as above,
without any additional terms or conditions.
