# tutti-param

[![crates.io](https://img.shields.io/crates/v/tutti-param.svg)](https://crates.io/crates/tutti-param)
[![docs.rs](https://docs.rs/tutti-param/badge.svg)](https://docs.rs/tutti-param)
[![license](https://img.shields.io/crates/l/tutti-param.svg)](#license)

A value shared between a user interface and the audio callback, with its unit in its type: a `Param<Hz>` is a cutoff and cannot be given a decibel value.

**Scope:** value types: a cell that carries one unit-typed value between threads, and the keys and encodings that name it. DSP and playback logic (applying a value to a signal, smoothing, interpolation and stepping policies) lives in the crate that runs it.

- `Param<V>` holds one value that one thread can change while another reads it. The value is a unit or a `Stepped` value (stored as its step index) in a shared atomic `f64`. `load` and `store` never lock, allocate or wait, so both are safe in the audio callback. Cloning shares the value; `make_unique` stops sharing: it gives this `Param` its own copy of the current value, and the other clones keep the old one, for rendering a snapshot while the live knobs keep moving.
- `ParamCell` is the same shared value as a plain `f64`, with no unit type, for code that holds parameters of different units in one list. `ParamCell::to_unshared` returns a new private cell holding the current value, as `make_unique` does for a `Param`.
- `Param::to_cell` returns the shared cell as a `ParamCell`, which converts to and from an `Arc<AtomicF64>`; this crate re-exports `atomic_float` as `tutti_param::atomic_float`.
- `Stepped` is a value with a fixed number of states (a `bool`, a `u8`, or an enum with `#[derive(Stepped)]`): a switch or a mode stored as its step number. Reading a step never fails: an index past the end gives the last state.
- `ParamValue` is a type that can be stored in a `Param`: a unit, or a `Stepped` value. `checked_from_cell` rejects an `f64` that is not a valid value, and `from_cell` reads any `f64`. `ParamValue::CIRCULAR` is true for an angle. `DeclaredUnit` describes the unit of a param without the unit as a type.
- `ParamRange` is the range of one parameter at run time (`new(start..=end)`, `with_steps`, `contains`, `normalize`, `unnormalize`): a plugin parameter's own plain range, linear to and from `Normalized`, stepped to the nearest step. It is built at run time, e.g. `ParamRange::new(Pan::MIN.get()..=Pan::MAX.get())`.
- `ParamKey<D, U>` names one parameter of the type `D`, with its unit `U` in the type: `const CUTOFF: ParamKey<Svf, Hz> = ParamKey::from_name("cutoff")`, with `at(i)` for element `i` of an array of parameters and `id()` for the untyped `ParamId`.
- `Controls` lists the parameters of a struct by name, for code that does not know the struct: a generic editor, automation or a saved project. `#[derive(Controls)]` writes it, and a nested struct, a `Vec`, an `Option` or an enum gives a path such as `bands.0.level`.
- It needs native 64-bit atomics (`AtomicF64` is built on `AtomicU64`) and refuses to build for targets without them. The values alone are in `tutti-units`, which builds there.
- It is `no_std` with `alloc` and has no `unsafe` code. Units come from [tutti-units](https://crates.io/crates/tutti-units), which the crate re-exports as `tutti_param::tutti_units`, so you can name the unit types without adding it; if you do add it, use the same version.

## Example

```rust
use tutti_param::{Param, ParamKey, ParamValue, Stepped};
use tutti_units::Hz;

// Setup thread: allocates the shared value.
let cutoff = Param::new(Hz::new(1_000.0));
let in_callback = cutoff.clone();

// A knob moves; the audio callback reads the new value on its next block.
cutoff.store(Hz::new(2_000.0));
assert_eq!(in_callback.load(), Hz::new(2_000.0));

// A mode is one of a few steps, stored as its index.
#[derive(Clone, Copy, Debug, PartialEq, Stepped)]
enum Slope {
    Gentle,
    Steep,
}
assert_eq!(Slope::Steep.to_step(), 1);
assert_eq!(Slope::from_step(9), Slope::Steep); // holds at the last step
let slope = Param::new(Slope::Gentle); // a mode is a param too
slope.store(Slope::Steep);
assert_eq!(slope.clone().load(), Slope::Steep);

// A type declares a key per param; the unit decides which values are valid.
struct Svf;
impl Svf {
    const CUTOFF: ParamKey<Svf, Hz> = ParamKey::from_name("cutoff");
}
assert_eq!(Svf::CUTOFF.id(), tutti_param::ParamId::from_name("cutoff"));
assert_eq!(Hz::checked_from_cell(f64::NAN), None);
assert_eq!(Slope::checked_from_cell(1.0), Some(Slope::Steep));
```

Part of [tutti-units](https://github.com/tutti-audio/tutti-units): units of measure for audio code.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion
in this crate by you, as defined in the Apache-2.0 license, shall be dual licensed as above,
without any additional terms or conditions.
