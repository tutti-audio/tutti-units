# tutti-scala

[![crates.io](https://img.shields.io/crates/v/tutti-scala.svg)](https://crates.io/crates/tutti-scala)
[![docs.rs](https://docs.rs/tutti-scala/badge.svg)](https://docs.rs/tutti-scala)
[![license](https://img.shields.io/crates/l/tutti-scala.svg)](#license)

Parses the two files of the [Scala](https://www.huygens-fokker.org/scala/) tuning program: a scale (`.scl`) into a `tutti_music::Temperament`, and a keyboard mapping (`.kbm`) into a `tutti_music::KeyMapping`.

It reads bytes and opens no file: the app reads the file from wherever it keeps it. It never panics on any input, and what it allocates is bounded by the input's own length, not by a count the file states. It is `no_std` with `alloc`.

## Example

```rust
use tutti_scala::{parse_kbm, parse_scl};

let scale = parse_scl(b"! fifths.scl\nA fifth and an octave\n 2\n!\n 3/2\n 2/1\n")?;
let temperament = scale.temperament()?;
assert!((temperament.cents(1).get() - 701.955).abs() < 1e-3);

// One degree a key, degree 0 on middle C, which sounds at 256 Hz.
let mapping = parse_kbm(b"0\n0\n127\n60\n60\n256.0\n2\n")?;
let above = mapping.pitch(&temperament, 61).unwrap();
let middle = mapping.pitch(&temperament, 60).unwrap();
assert!(((above - middle).to_cents().get() - 701.955).abs() < 1e-3);
# Ok::<(), Box<dyn std::error::Error>>(())
```

The formats are described at [Scala scale file format](https://www.huygens-fokker.org/scala/scl_format.html) and in the "Mappings" section of the [Scala help](https://www.huygens-fokker.org/scala/help.htm). Where those pages say nothing, the parser refuses the file and does not guess; the crate docs list each case.

Part of [tutti-units](https://github.com/tutti-audio/tutti-units): units of measure for audio code.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion
in this crate by you, as defined in the Apache-2.0 license, shall be dual licensed as above,
without any additional terms or conditions.
