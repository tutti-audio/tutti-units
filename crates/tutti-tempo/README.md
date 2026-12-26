# tutti-tempo

[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)
[![rust 1.100+](https://img.shields.io/badge/rust-1.100%2B-orange.svg)](https://github.com/tutti-audio/tutti-units/blob/main/Cargo.toml)

Find where each beat of a song falls in time, even when the song speeds up or slows down.

- Change the *tempo*, the speed of the music in beats per minute, at once or gradually.
- Turn a beat into seconds or into audio samples, and back.
- Keep echoes and sequencers in time while the speed changes.
- Safe to ask questions in a real-time audio callback: no allocation.

## Example

```toml
[dependencies]
tutti-tempo = { git = "https://github.com/tutti-audio/tutti-units" }
tutti-units = { git = "https://github.com/tutti-audio/tutti-units" }
```

The music plays at 120 beats per minute for four beats, then at 180. A *frame* is one time
step of audio, and there are 48 000 in a second here:

```rust
use tutti_tempo::{TempoMap, TempoPoint};
use tutti_units::{Beat, Bpm, Frame, SampleRate, Seconds};

fn main() -> Result<(), tutti_tempo::TempoError> {
    let map = TempoMap::new([
        TempoPoint::step(Beat::ZERO, Bpm::new(120.0).unwrap()),
        TempoPoint::step(Beat::new(4.0), Bpm::new(180.0).unwrap()),
    ])?;
    assert_eq!(map.seconds_at(Beat::new(4.0)), Seconds::new(2.0));

    let mut view = map.view(SampleRate::HZ_48000);
    // 2 s at 120, then one beat of a third of a second.
    assert_eq!(view.frame_at_or_after(Beat::new(5.0)), Frame::new(112_000));
    Ok(())
}
```

The [documentation of the crate](https://github.com/tutti-audio/tutti-units/blob/main/crates/tutti-tempo/src/lib.rs)
says which type to use for what. Build it with `cargo doc --open -p tutti-tempo`.

The crate is `no_std` (with `alloc`). The optional `serde` feature saves and loads tempo maps.
It needs Rust 1.100 or later.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion
in this crate by you, as defined in the Apache-2.0 license, shall be dual licensed as above,
without any additional terms or conditions.
