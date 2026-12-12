# tutti-tempo

[![crates.io](https://img.shields.io/crates/v/tutti-tempo.svg)](https://crates.io/crates/tutti-tempo)
[![docs.rs](https://docs.rs/tutti-tempo/badge.svg)](https://docs.rs/tutti-tempo)
[![license](https://img.shields.io/crates/l/tutti-tempo.svg)](#license)

A tempo map: converts between beats, seconds and audio frames through tempo changes and ramps.

It is an immutable value built from sorted tempo points, each holding its tempo until the next or ramping to it, and every query is a binary search and a few flops with no allocation. It also holds the playhead that counts frames and derives beats (`FrameClock`, `LoopRange`) and the one rule for which frame a beat lands on. Built on [`tutti-units`](https://docs.rs/tutti-units); `no_std` with `alloc`.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion
in this crate by you, as defined in the Apache-2.0 license, shall be dual licensed as above,
without any additional terms or conditions.
