# tutti-param

[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)
[![rust 1.100+](https://img.shields.io/badge/rust-1.100%2B-orange.svg)](https://github.com/tutti-audio/tutti-units/blob/main/Cargo.toml)

Turn a knob while sound is playing, without clicks from a stalled audio thread.

- Change a setting in one part of a program and read it in the part that makes the sound.
- Each setting knows its unit, so a frequency cannot be given a volume.
- Switches and modes work like knobs.
- Make two settings one, such as a knob of an instrument and the knob of a filter inside it.
- List the settings of a synth or an effect by name, for an editor or a saved project.
- Learn which of thousands of settings were changed, to send only those to a device or a plugin.

## Example

```toml
[dependencies]
tutti-param = { git = "https://github.com/tutti-audio/tutti-units" }
```

The *cutoff* of a filter is the frequency where it starts to take sound away. Here a knob moves
it, and the audio side reads the new value:

```rust
use tutti_param::Param;
use tutti_param::tutti_units::Hz;

fn main() {
    let cutoff = Param::new(Hz::new(1_000.0));
    let in_callback = cutoff.clone();

    cutoff.store(Hz::new(2_000.0));
    assert_eq!(in_callback.load(), Hz::new(2_000.0));
}
```

A switch is an enum of your own, stored as the number of its step:

```rust
use tutti_param::{Param, Stepped};

#[derive(Clone, Copy, Debug, PartialEq, Stepped)]
enum Slope {
    Gentle,
    Steep,
}

fn main() {
    assert_eq!(Slope::from_step(9), Slope::Steep); // past the end gives the last
    let slope = Param::new(Slope::Gentle);
    slope.store(Slope::Steep);
    assert_eq!(slope.clone().load(), Slope::Steep);
}
```

A key names one setting of one type, and its unit decides which numbers are valid:

```rust
use tutti_param::{ParamId, ParamKey, ParamValue};
use tutti_param::tutti_units::Hz;

struct Svf;

impl Svf {
    const CUTOFF: ParamKey<Svf, Hz> = ParamKey::from_name("cutoff");
}

fn main() {
    assert_eq!(Svf::CUTOFF.id(), ParamId::from_name("cutoff"));
    assert_eq!(Hz::checked_from_cell(f64::NAN), None);
}
```

A *bank* is for many settings that something else needs to hear of, such as the faders of a
mixing desk. Its one reader learns which were changed, and can follow what the desk says without
sending it back. A value the other side says unasked is followed with the stamp of the last moment
it is known to have caught up with, never one taken as the value arrives:

```rust
use tutti_param::bank;
use tutti_param::tutti_units::Normalized;

fn main() {
    let (faders, mut changed) = bank((0..3000).map(|_| 0.0));
    faders.param::<Normalized>(7).expect("a fader").store(Normalized::MAX);

    let mut to_desk = Vec::new();
    changed.drain(|fader, position| {
        to_desk.push((fader, position));
        true // sent
    });
    assert_eq!(to_desk, [(7, 1.0)]);

    let sent = changed.stamp(); // goes with the values; the desk gives it back once it has them

    // A hand moves fader 12. What the desk says unasked is as new as what it last answered for.
    let caught_up = sent;
    assert!(changed.follow(12, 0.25, caught_up));
}
```

With the `notify` feature a change also wakes the thread that sends, so that it need not look by
itself; [`examples/mixing_desk.rs`](examples/mixing_desk.rs) does that. Every write counts, also
of the value a setting had, and a change the sender had no room for is not notified again.

The [documentation of the crate](https://github.com/tutti-audio/tutti-units/blob/main/crates/tutti-param/src/lib.rs)
says which type to use for what. Build it with `cargo doc --open -p tutti-param`.

The crate is `no_std` (with `alloc`) and needs native 64-bit atomics. It needs Rust 1.100 or
later.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion
in this crate by you, as defined in the Apache-2.0 license, shall be dual licensed as above,
without any additional terms or conditions.
