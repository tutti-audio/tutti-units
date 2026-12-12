# tutti-tempo

[![crates.io](https://img.shields.io/crates/v/tutti-tempo.svg)](https://crates.io/crates/tutti-tempo)
[![docs.rs](https://docs.rs/tutti-tempo/badge.svg)](https://docs.rs/tutti-tempo)
[![license](https://img.shields.io/crates/l/tutti-tempo.svg)](#license)

A tempo map: converts between beats, seconds and audio frames through tempo changes and ramps.

It is an immutable value built from sorted tempo points, each holding its tempo until the next or ramping to it, and every query is a binary search and a few flops with no allocation. It also holds the playhead that counts frames and derives beats (`FrameClock`, wrapping at a `tutti_units::LoopRange`) and the one rule for which frame a beat lands on. Built on [`tutti-units`](https://docs.rs/tutti-units); `no_std` with `alloc`.

## Example

```rust
use tutti_tempo::{TempoMap, TempoPoint};
use tutti_units::{Beat, Bpm, Frame, SampleRate};

// 120 to 180 BPM over four beats, tempo linear in time, lasts 1.6 s.
let map = TempoMap::new([
    TempoPoint::ramp_time(Beat::new(0.0), Bpm::new(120.0).unwrap()),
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
