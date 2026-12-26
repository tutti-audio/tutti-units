# tutti-music

[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)
[![rust 1.100+](https://img.shields.io/badge/rust-1.100%2B-orange.svg)](https://github.com/tutti-audio/tutti-units/blob/main/Cargo.toml)

Work with notes, chords, bars of a song and video timecode, without mixing them up.

- Find the pitch of a note, or the note nearest to a frequency.
- Build chords, scales and tunings other than a piano's.
- Tell which bar of a song a moment falls in, even when the rhythm changes.
- Label a moment of film or video with its timecode.

## Example

```toml
[dependencies]
tutti-music = { git = "https://github.com/tutti-audio/tutti-units" }
tutti-units = { git = "https://github.com/tutti-audio/tutti-units" }
```

A song is counted in *beats*, grouped into *bars*. With four beats to a bar, beat 8 (counting
from 0) opens the third bar:

```rust
use tutti_music::{BarNumber, BeatsPerBar, TimeSignature};
use tutti_units::Beat;

fn main() {
    let pos = TimeSignature::from_numbers(4, 4).unwrap().bar_at(Beat::new(8.0));
    assert_eq!(pos.bar, BarNumber::new(3));
    assert_eq!(pos.beat_in_bar, BeatsPerBar::new(1).unwrap());
}
```

The [documentation of the crate](https://github.com/tutti-audio/tutti-units/blob/main/crates/tutti-music/src/lib.rs)
says which type to use for what. Build it with `cargo doc --open -p tutti-music`.

The crate is `no_std` (with `alloc`) and plays no sound. The optional `serde` feature saves and
loads its values. It needs Rust 1.100 or later.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion
in this crate by you, as defined in the Apache-2.0 license, shall be dual licensed as above,
without any additional terms or conditions.
