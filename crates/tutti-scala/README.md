# tutti-scala

[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)
[![rust 1.100+](https://img.shields.io/badge/rust-1.100%2B-orange.svg)](https://github.com/tutti-audio/tutti-units/blob/main/Cargo.toml)

Use the tuning files of the [Scala](https://www.huygens-fokker.org/scala/) program, to tune an instrument unlike a piano.

- Read a scale (`.scl` file): the pitches a tuning is made of.
- Read a keyboard mapping (`.kbm` file): which key plays which pitch.
- Safe on files from strangers: no input makes it panic.

## Example

```toml
[dependencies]
tutti-scala = { git = "https://github.com/tutti-audio/tutti-units" }
```

A scale of a *fifth* and an octave, read from the bytes of a file. A *cent* is a hundredth of the
step between two piano keys:

```rust
use tutti_scala::{parse_kbm, parse_scl};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let scale = parse_scl(b"! fifths.scl\nA fifth and an octave\n 2\n!\n 3/2\n 2/1\n")?;
    let temperament = scale.temperament()?;
    assert!((temperament.cents(1).get() - 701.955).abs() < 1e-3);

    // One step a key, step 0 on middle C (key 60), which sounds at 256 Hz.
    let mapping = parse_kbm(b"0\n0\n127\n60\n60\n256.0\n2\n")?;
    let above = mapping.pitch(&temperament, 61).unwrap();
    let middle = mapping.pitch(&temperament, 60).unwrap();
    assert!(((above - middle).to_cents().get() - 701.955).abs() < 1e-3);
    Ok(())
}
```

The formats are described in [Scala scale file format](https://www.huygens-fokker.org/scala/scl_format.html)
and in the "Mappings" section of the [Scala help](https://www.huygens-fokker.org/scala/help.htm).
Where those say nothing, a file is refused rather than guessed at. Build the documentation with
`cargo doc --open -p tutti-scala`.

The crate is `no_std` (with `alloc`) and opens no file. It needs Rust 1.100 or later.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion
in this crate by you, as defined in the Apache-2.0 license, shall be dual licensed as above,
without any additional terms or conditions.
