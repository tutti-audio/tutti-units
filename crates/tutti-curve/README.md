# tutti-curve

[![crates.io](https://img.shields.io/crates/v/tutti-curve.svg)](https://crates.io/crates/tutti-curve)
[![docs.rs](https://docs.rs/tutti-curve/badge.svg)](https://docs.rs/tutti-curve)
[![license](https://img.shields.io/crates/l/tutti-curve.svg)](#license)

Easing curves and automation: a few ways a value can move between two points, and a list of timed points that describes how a setting changes over a song.

A `Law` is a closed set of seven easing functions (linear, hold, power in, power out, power in-out, exponential, smootherstep) that is one small `Copy` value, so a segment can carry it and a real-time callback can evaluate it without allocating. A `Trajectory` is breakpoints on a beat axis, each with a value in a unit from `tutti-units` and the law of the piece it starts. Built on [`tutti-units`](https://docs.rs/tutti-units); `no_std` with `alloc`; `serde` behind a feature.

## Example

```rust
use tutti_curve::{Breakpoint, Exponent, Law, Trajectory};
use tutti_units::{Beat, Hz};

let mut lane = Trajectory::new();
lane.add_breakpoint(
    Breakpoint::new(Beat::new(0.0), Hz::new(0.0)).unwrap().with_law(Law::PowerIn(Exponent::new(2.0).unwrap())),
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
