# tutti-curve

[![crates.io](https://img.shields.io/crates/v/tutti-curve.svg)](https://crates.io/crates/tutti-curve)
[![docs.rs](https://docs.rs/tutti-curve/badge.svg)](https://docs.rs/tutti-curve)
[![license](https://img.shields.io/crates/l/tutti-curve.svg)](#license)

Easing curves and automation: a few ways a value can move between two points, and a list of timed points that describes how a setting changes over a song.

**Scope:** curve value types only: a law's shape and the value of a piece or a lane at a progress or a beat. A signal-processing algorithm, a player or runtime state does not belong here.

A `Law` is one of seven easing shapes (linear, hold, power in, power out, power in-out, exponential, smootherstep); it is a small `Copy` value and evaluating it does not allocate. A `Trajectory` is a parameter's value over time: breakpoints on a beat timeline, each with a value in a unit from `tutti-units` and the law used to reach the next. Built on [`tutti-units`](https://docs.rs/tutti-units), which the crate re-exports as `tutti_curve::tutti_units`, so you can name the unit types without adding it; if you do add it, use the same version. `no_std` with `alloc`; `serde` behind a feature.

## Example

```rust
use tutti_curve::{Breakpoint, Exponent, Law, Trajectory};
use tutti_units::{Beat, Hz};

// An automation lane: a parameter's value over time.
let mut lane = Trajectory::new();
lane.add_breakpoint(
    Breakpoint::new(Beat::ZERO, Hz::ZERO).unwrap().with_law(Law::PowerIn(Exponent::new(2.0).unwrap())),
);
lane.add_breakpoint(Breakpoint::new(Beat::new(4.0), Hz::new(1.0)).unwrap());
// A quadratic ease-in: a quarter of the way up at the halfway beat.
assert_eq!(lane.value_at(Beat::new(2.0)), Some(Hz::new(0.25)));
```

Part of [tutti-units](https://github.com/tutti-audio/tutti-units): units of measure for audio code.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion
in this crate by you, as defined in the Apache-2.0 license, shall be dual licensed as above,
without any additional terms or conditions.
