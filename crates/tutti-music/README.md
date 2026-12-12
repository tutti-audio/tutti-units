# tutti-music

[![crates.io](https://img.shields.io/crates/v/tutti-music.svg)](https://crates.io/crates/tutti-music)
[![docs.rs](https://docs.rs/tutti-music/badge.svg)](https://docs.rs/tutti-music)
[![license](https://img.shields.io/crates/l/tutti-music.svg)](#license)

Musical vocabulary for audio code: notes, time signatures and meter maps, loop ranges, the clock that places beats on frames, and SMPTE timecode, so a note, a bar, a frame and a timecode are each their own type.

It builds on [`tutti-units`](https://docs.rs/tutti-units) and holds no audio: use it on its own, for example in a score editor or a sequencer that never renders. It is `no_std` with `alloc`.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion
in this crate by you, as defined in the Apache-2.0 license, shall be dual licensed as above,
without any additional terms or conditions.
