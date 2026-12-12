# tutti-param-derive

[![crates.io](https://img.shields.io/crates/v/tutti-param-derive.svg)](https://crates.io/crates/tutti-param-derive)
[![docs.rs](https://docs.rs/tutti-param-derive/badge.svg)](https://docs.rs/tutti-param-derive)
[![license](https://img.shields.io/crates/l/tutti-param-derive.svg)](#license)

`#[derive(Stepped)]` for a fieldless enum that is a switch or a mode: its steps are its variants in declaration order, whatever their discriminants, and decoding an index past the end gives the last variant, so reading it on the audio thread cannot fail.

The derive is re-exported by [`tutti-param`](https://crates.io/crates/tutti-param) and should be used through it: the code it writes names `::tutti_param`, so the deriving crate depends on it. A shape it cannot write (a struct, a generic enum, an empty enum, a variant with fields) is a compile error that names the type and the reason.

## Example

```rust
use tutti_param::Stepped;

#[derive(Clone, Copy, Debug, PartialEq, Stepped)]
enum Filter {
    LowPass,
    HighPass,
    BandPass,
}

assert_eq!(Filter::COUNT, 3);
assert_eq!(Filter::HighPass.step(), 1);
assert_eq!(Filter::from_step(2), Filter::BandPass);
assert_eq!(Filter::from_step(99), Filter::BandPass);
```

Part of [tutti-units](https://github.com/tutti-audio/tutti-units): units of measure for audio code.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion
in this crate by you, as defined in the Apache-2.0 license, shall be dual licensed as above,
without any additional terms or conditions.
