# tutti-music

[![crates.io](https://img.shields.io/crates/v/tutti-music.svg)](https://crates.io/crates/tutti-music)
[![docs.rs](https://docs.rs/tutti-music/badge.svg)](https://docs.rs/tutti-music)
[![license](https://img.shields.io/crates/l/tutti-music.svg)](#license)

Notes, chords, scales, time signatures, bar numbers and SMPTE timecode, each as its own Rust type.

**Scope:** value types: a value's range and checks, conversions between quantities, the plain maths of a quantity and constants named with DSP terms. DSP and playback logic (applying a value to a signal, interpolation and stepping policies, loop playback, design margins) lives in the crate that runs it.

It builds on [`tutti-units`](https://docs.rs/tutti-units), which it re-exports as `tutti_music::tutti_units`, so you can name the unit types without adding it; if you do add it, use the same version. It holds no audio: use it on its own, for example in a score editor or a sequencer that never renders. It is `no_std` with `alloc`.

What is in it:

- **Notes**: `Note` and `PitchClass`, twelve-tone equal temperament.
- **Harmony**: `PitchClassSet`, a set of the twelve pitch classes, and the `Chord`, `Scale` and `Key` (with its `Mode`) built on it.
- **Tuning**: `Temperament`, the degrees of a scale in cents up to its period: equal steps, 5-limit just intonation, Pythagorean, or any list of cents or ratios. `KeyMapping` says which MIDI key plays which degree, and at what reference frequency.
- **Durations**: `NoteDuration`, a note value with a plain, dotted or triplet modifier, converted to beats.
- **Meter**: `TimeSignature`, the `MeterMap` of changes of signature, and `BarNumber`.
- **Timecode**: `SmpteFrameRate` and the `SmpteTimecode` it counts, drop-frame labels included.

## Example

```rust
use tutti_music::{BarNumber, BeatsPerBar, TimeSignature};
use tutti_units::Beat;

// In 4/4, beat 8.0 opens the third bar.
let pos = TimeSignature::from_numbers(4, 4).unwrap().bar_at(Beat::new(8.0));
assert_eq!(pos.bar, BarNumber::new(3));
assert_eq!(pos.beat_in_bar, BeatsPerBar::new(1).unwrap());
```

Part of [tutti-units](https://github.com/tutti-audio/tutti-units): units of measure for audio code.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion
in this crate by you, as defined in the Apache-2.0 license, shall be dual licensed as above,
without any additional terms or conditions.
