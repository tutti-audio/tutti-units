//! A `Param` of a stepped value: the cell holds its step index, and another thread reads and
//! writes it through the same handle.

use core::sync::atomic::Ordering;

use tutti_param::{Param, Stepped};

#[derive(Clone, Copy, Debug, Default, PartialEq, Stepped)]
enum Wave {
    #[default]
    Sine,
    Saw,
    Square,
}

/// A value written on one thread is the value read on another, and the cell holds its step.
#[test]
fn a_stepped_enum_param_round_trips_across_threads() {
    let wave = Param::new(Wave::Sine);
    let writer = wave.clone();
    std::thread::spawn(move || writer.store(Wave::Square))
        .join()
        .unwrap();
    assert_eq!(wave.load(), Wave::Square);
    assert_eq!(wave.load_raw(), f64::from(Wave::Square.to_step()));

    let reader = wave.clone();
    wave.store(Wave::Saw);
    assert_eq!(
        std::thread::spawn(move || reader.load()).join().unwrap(),
        Wave::Saw
    );
}

/// A `bool` is two steps: `false` is 0 and `true` is 1 in the cell.
#[test]
fn a_bool_param_round_trips_across_threads() {
    let on = Param::new(false);
    assert_eq!(on.load_raw(), 0.0);
    let writer = on.clone();
    std::thread::spawn(move || writer.store(true))
        .join()
        .unwrap();
    assert!(on.load());
    assert_eq!(on.load_raw(), 1.0);
    let reader = on.clone();
    assert!(std::thread::spawn(move || reader.load()).join().unwrap());
}

/// A cell written as `f64` reads as the nearest step and holds at the last: the stepped read is
/// total.
#[test]
fn a_stepped_param_reads_a_written_cell_as_the_nearest_step() {
    let wave = Param::new(Wave::Sine);
    let cell = wave.to_cell();
    cell.store(1.4, Ordering::Relaxed);
    assert_eq!(wave.load(), Wave::Saw);
    cell.store(40.0, Ordering::Relaxed);
    assert_eq!(wave.load(), Wave::Square);
    cell.store(f64::NAN, Ordering::Relaxed);
    assert_eq!(wave.load(), Wave::Sine);
}

/// `Default` is the value's default, and `make_unique` keeps a stepped value.
#[test]
fn a_stepped_param_defaults_and_detaches() {
    let mut a = Param::<Wave>::default();
    assert_eq!(a.load(), Wave::Sine);
    let b = a.clone();
    a.store(Wave::Saw);
    a.make_unique();
    b.store(Wave::Square);
    assert_eq!(a.load(), Wave::Saw);
}
