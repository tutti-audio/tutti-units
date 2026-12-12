# tutti-units

[![crates.io](https://img.shields.io/crates/v/tutti-units.svg)](https://crates.io/crates/tutti-units)
[![docs.rs](https://docs.rs/tutti-units/badge.svg)](https://docs.rs/tutti-units)
[![license](https://img.shields.io/crates/l/tutti-units.svg)](#license)

Numbers with units for audio code: hertz, decibels, seconds, beats, tempo and sample counts, each its own type, so a frequency cannot be passed where a duration is meant, and a gain in decibels cannot be multiplied as if it were a linear amplitude.

- Each type converts to the others by a named method (`Db::to_amplitude`, `Seconds::to_samples_ceil`), and offers only the arithmetic that means something for it. A type's docs name each operator it leaves out and the method that replaces it.
- A quantity that must stay in a range (`SampleRate`, `Bpm`, `Pan`, ...) is checked: `new` returns `None` for a value it cannot hold and never clamps. `#[derive(Unit)]` with `#[unit(range(..))]` writes the same shape for your own type, and with `#[unit(Ordered, Additive, ..)]` a plain quantity with the algebra it names.
- Counts of things (`Samples`, `Blocks`, `Calls`, `Losses`, ...) are integers of their own type, so a count of frames is never added to a count of messages.
- It has no dependency on an audio backend and does not allocate, so you can use it on its own, for example in a plain DSP library. The counts and the float quantities also implement `Count` and `AtomicWord` from [tutti-rt](https://github.com/tutti-audio/tutti-rt), so an audio thread can publish them through an atomic.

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

// A checked quantity refuses what it cannot hold.
assert_eq!(SampleRate::new(0.0), None);

// Pitch offsets convert by name too.
assert_eq!(Cents::new(1200.0).to_semitones(), Semitones::new(12.0));
```

See the [documentation](https://docs.rs/tutti-units) for the full API and the operators each type leaves out.

Part of [tutti-units](https://github.com/tutti-audio/tutti-units): units of measure for audio code.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion
in this crate by you, as defined in the Apache-2.0 license, shall be dual licensed as above,
without any additional terms or conditions.
