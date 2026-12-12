# tutti-param

[![crates.io](https://img.shields.io/crates/v/tutti-param.svg)](https://crates.io/crates/tutti-param)
[![docs.rs](https://docs.rs/tutti-param/badge.svg)](https://docs.rs/tutti-param)
[![license](https://img.shields.io/crates/l/tutti-param.svg)](#license)

A parameter that one thread sets and audio code reads, with the unit in its type: a `Param<Hz>` is a cutoff and cannot be given a decibel value. And the description of a struct's params as data: their ids, units and how they are read, with no graph in it.

- `Param<U>` is a shared atomic `f64`. `load` and `store` never lock, allocate or wait, so both are safe on the audio thread. Cloning shares the cell; `make_unique` stops sharing: it replaces the cell with a fresh private one holding the current value, and the other holders keep the old cell, for rendering a snapshot while the live knobs keep moving.
- `ParamCell` is the same cell without its unit, read and written as `f64`, for code that holds parameters of mixed units in one table. `ParamCell::to_unshared` returns a fresh private cell holding the current value, as `make_unique` does for a `Param`.
- `Param::to_cell` returns the shared cell as a `ParamCell`, which converts to and from an `atomic_float::AtomicF64`; this crate re-exports as `tutti_param::atomic_float`.
- `Stepped` is a value that is one of a fixed number of steps (a `bool`, a `u8`, or an enum with `#[derive(Stepped)]`): a switch or a mode stored as its step index. The decode from an index is total, so a read on the audio thread cannot fail.
- `Params` describes a struct whose fields are params: a table of `Row`s (name, `ParamId`, declared unit, `Reading`) and the struct's conversion to and from the `f64` cells the rows name. `Reading` says how a consumer reads a row (`Read` ramp, whole or fast; `Valid` finite or not-NaN; `Ring`, what it does to a ring-out). `#[derive(Params)]`, in tutti, writes it; a hand impl follows the same contract.
- `ParamValue` is what a param's value is, a unit or a `Stepped` value, and how its cell's `f64` stands for it: `from_cell_checked` judges a write (a range-checked unit by its own `new`, a plain unit by being finite, a step by being whole) and `from_cell` reads a cell already held. `ParamValue::CIRCULAR` is true for a bearing. `DeclaredUnit` is the erased unit of a row, and `Held` a field type that stores a wrapper over the unit the param is written in.
- `ParamKey<D, U>` is the typed address a struct `D` declares for a param in the unit `U`: `const CUTOFF: ParamKey<Svf, Hz> = ParamKey::of("cutoff")`, with `at(i)` for the lane of a counted param and `id()` for the erased `ParamId`. `Hosts<D>` says that a type carries the params `D` declares; `Ids` is the tree of ids a struct declares, which a declaration asserts distinct in a `const`.
- It needs 64-bit atomics (`AtomicF64` is built on `AtomicU64`), so it does not build for targets without them.
- It is `no_std` with `alloc` and `#![forbid(unsafe_code)]`; units come from [tutti-units](https://crates.io/crates/tutti-units).

## Example

```rust
use tutti_param::{Param, ParamKey, ParamValue, Stepped};
use tutti_units::Hz;

// Setup thread: allocates the cell.
let cutoff = Param::new(Hz::new(1_000.0));
let on_audio_thread = cutoff.clone();

// A knob moves; the audio thread reads the new value on its next block.
cutoff.store(Hz::new(2_000.0));
assert_eq!(on_audio_thread.load(), Hz::new(2_000.0));

// A mode is one of a few steps, stored as its index.
#[derive(Clone, Copy, Debug, PartialEq, Stepped)]
enum Slope {
    Gentle,
    Steep,
}
assert_eq!(Slope::Steep.to_step(), 1);
assert_eq!(Slope::from_step(9), Slope::Steep); // holds at the last step

// A struct declares a key per param; a write is judged by the unit.
struct Svf;
impl Svf {
    const CUTOFF: ParamKey<Svf, Hz> = ParamKey::of("cutoff");
}
assert_eq!(Svf::CUTOFF.id(), tutti_units::ParamId::of("cutoff"));
assert_eq!(Hz::from_cell_checked(f64::NAN), None);
assert_eq!(Slope::from_cell_checked(1.0), Some(Slope::Steep));
```

Part of [tutti-units](https://github.com/tutti-audio/tutti-units): units of measure for audio code.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion
in this crate by you, as defined in the Apache-2.0 license, shall be dual licensed as above,
without any additional terms or conditions.
