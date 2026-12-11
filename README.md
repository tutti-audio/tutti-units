# tutti-units

Typed quantities for audio code: time, level, gain, pitch, ratios, counts and frames, each with
only the operators that make sense for it, and range-checked values that refuse what is out of
range instead of clamping it.

| Crate | What it is |
|---|---|
| `tutti-units` | The unit types and their algebra. |
| `tutti-units-derive` | `#[derive(Ranged)]`, used through `tutti-units`. |
| `tutti-param` | `Param<U>`: a unit-typed value one thread sets and the audio thread reads; `Stepped` for switches and modes. |
| `tutti-param-derive` | `#[derive(Stepped)]`, used through `tutti-param`. |

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in
these crates by you, as defined in the Apache-2.0 license, shall be dual licensed as above,
without any additional terms or conditions.
