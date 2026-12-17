# tutti-tempo

[![crates.io](https://img.shields.io/crates/v/tutti-tempo.svg)](https://crates.io/crates/tutti-tempo)
[![docs.rs](https://docs.rs/tutti-tempo/badge.svg)](https://docs.rs/tutti-tempo)
[![license](https://img.shields.io/crates/l/tutti-tempo.svg)](#license)

A tempo map: converts between beats, seconds and audio frames through tempo changes and ramps.

**Scope:** value types: a value's range and checks, conversions between quantities, the plain maths of a quantity and constants named with DSP terms. DSP and playback logic (applying a value to a signal, interpolation and stepping policies, loop playback, design margins) lives in the crate that runs it.

A map is a list of tempo points: at each one the tempo changes at once or glides to the next point's tempo. Building a map allocates; asking it a question does not. The crate also has `TempoSegment`, which converts between frames and beats at one fixed tempo, and `first_frame_at_or_after`, which says which frame a given beat falls on. Built on [`tutti-units`](https://docs.rs/tutti-units), which the crate re-exports as `tutti_tempo::tutti_units`, so you can name the unit types without adding it; if you do add it, use the same version. `no_std` with `alloc`.

## Example

```rust
use tutti_tempo::{TempoMap, TempoPoint};
use tutti_units::{Beat, Bpm, Frame, SampleRate};

// 120 to 180 BPM over four beats, tempo linear in time, lasts 1.6 s.
let map = TempoMap::new([
    TempoPoint::ramp_time(Beat::ZERO, Bpm::new(120.0).unwrap()),
    TempoPoint::step(Beat::new(4.0), Bpm::new(180.0).unwrap()),
])?;
let rate = SampleRate::HZ_48000;
assert_eq!(map.view(rate).frame_at_or_after(Beat::new(4.0)), Frame::new(76_800));
# Ok::<(), tutti_tempo::TempoError>(())
```

Part of [tutti-units](https://github.com/tutti-audio/tutti-units): units of measure for audio code.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion
in this crate by you, as defined in the Apache-2.0 license, shall be dual licensed as above,
without any additional terms or conditions.
