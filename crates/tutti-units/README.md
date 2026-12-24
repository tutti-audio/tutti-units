# tutti-units

[![crates.io](https://img.shields.io/crates/v/tutti-units.svg)](https://crates.io/crates/tutti-units)
[![docs.rs](https://docs.rs/tutti-units/badge.svg)](https://docs.rs/tutti-units)
[![license](https://img.shields.io/crates/l/tutti-units.svg)](#license)

Types for audio quantities such as hertz, decibels, seconds, beats and numbers of frames, so that a frequency cannot be passed where a duration is expected, and decibels cannot be multiplied as if they were a linear amplitude.

**Scope:** value types: quantities, their ranges and checks, the conversions between them, the plain maths of a quantity (`Phase::sin`, `Azimuth::shortest_arc_to`) and constants named with DSP terms (`PhaseIncrement::NYQUIST`). DSP and playback logic (applying a value to a signal, interpolation and stepping policies, loop playback, design margins) lives in the crate that runs it.

- Each type converts to the others by a named method (`Db::to_amplitude`, `Seconds::to_samples_ceil`), and offers only the arithmetic that means something for it. Where a type leaves out an operator and has a method for the operation that is meant, its docs say so.
- A quantity that must stay in a range (`SampleRate`, `Bpm`, `Pan`, ...) only holds values in a range: `new` returns `None` for a value outside it and never clamps. `#[derive(Unit)]` can create such a type for your own quantities: `#[unit(range(..))]` for a type that holds a range, and `#[unit(Ordered, Additive, ..)]` for a plain number with the operators you list.
- Counts of things (`Samples`, `Losses`) are integers of their own type, so a count of frames is never added to a count of lost events.
- It has no dependency on an audio backend and does not allocate, so you can use it on its own, for example in a plain DSP library. The float types are `NoUninit`, and with the `metrics` feature (on by default) the counts implement `Count`, both of `tutti-rt-metrics`, so a value can be shared between threads in a counter or a gauge; `tutti-units` then re-exports that crate. With `default-features = false` it depends on nothing that uses atomics.

## Example

```rust
use tutti_units::{Cents, Db, SampleRate, Samples, Seconds, Semitones};

// dB to linear gain. `Db` is logarithmic, so this is a conversion, not a cast.
let trim = Db::new(-6.0);
assert!((trim.to_amplitude().get() - 0.501_187).abs() < 1e-5);

// Cascaded gain stages add in dB. Multiplying by a float is left out: it would
// square the amplitude instead of scaling it.
assert_eq!(trim + trim, Db::new(-12.0));

// Seconds to frames. The rounding is in the name, because allocating a delay line
// and counting elapsed frames want different answers from one span.
let rate = SampleRate::HZ_48000;
let block = Seconds::new(0.010_51); // 504.48 frames
assert_eq!(block.to_samples_floor(rate), Samples::new(504));
assert_eq!(block.to_samples_ceil(rate), Samples::new(505));

// A `SampleRate` cannot be zero or negative: `new` returns `None`.
assert_eq!(SampleRate::new(0.0), None);

// Pitch offsets convert by name too.
assert_eq!(Cents::new(1200.0).to_semitones(), Semitones::new(12.0));
```

See the [documentation](https://docs.rs/tutti-units) for the full API.

Part of [tutti-units](https://github.com/tutti-audio/tutti-units): units of measure for audio code.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion
in this crate by you, as defined in the Apache-2.0 license, shall be dual licensed as above,
without any additional terms or conditions.
