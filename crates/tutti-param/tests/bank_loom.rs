//! Every interleaving of a bank's writers with its reader.
//!
//! `CARGO_BUILD_RUSTFLAGS="--cfg loom" cargo test -p tutti-param --test bank_loom`
#![cfg(loom)]

use core::sync::atomic::Ordering;

use loom::thread;
use tutti_param::{ParamBank, ParamWrites, bank};

fn write(params: &ParamBank, index: usize, value: f64) -> thread::JoinHandle<()> {
    let cell = params.cell(index).expect("a cell");
    thread::spawn(move || cell.store(value, Ordering::Release))
}

fn drain(writes: &mut ParamWrites, heard: &mut Vec<(usize, f64)>) {
    writes.drain(|index, value| {
        heard.push((index, value));
        true
    });
}

fn load(params: &ParamBank, index: usize) -> f64 {
    params.cell(index).expect("a cell").load(Ordering::Acquire)
}

/// The app writes `app` over `before` while the reader follows a value of elsewhere and then
/// drains. The write is given out and is in the cell, whatever the order.
fn follow_against_a_write(before: f64, app: f64) {
    loom::model(move || {
        let (params, mut writes) = bank([before]);
        let writer = write(&params, 0, app);
        let mut heard = Vec::new();
        writes.follow(0, 3.0);
        drain(&mut writes, &mut heard);
        writer.join().expect("it writes");
        drain(&mut writes, &mut heard);
        assert_eq!(heard.last(), Some(&(0, app)), "{heard:?}");
        assert_eq!(load(&params, 0), app, "{heard:?}");
    });
}

#[test]
fn a_write_at_the_moment_of_a_follow_is_not_lost() {
    follow_against_a_write(1.0, 2.0);
}

/// The app writes the number the cell has already.
#[test]
fn a_write_of_the_same_value_is_not_lost() {
    follow_against_a_write(1.0, 1.0);
}

/// The follow comes after a drain: it may replace a write that is accepted, but the cell and what
/// was accepted differ only if the follow came last.
#[test]
fn a_follow_after_a_drain_replaces_only_what_was_accepted() {
    loom::model(|| {
        let (params, mut writes) = bank([1.0]);
        let writer = write(&params, 0, 2.0);
        let mut heard = Vec::new();
        drain(&mut writes, &mut heard);
        let has_followed = writes.follow(0, 3.0);
        writer.join().expect("it writes");
        drain(&mut writes, &mut heard);
        assert_eq!(heard.last(), Some(&(0, 2.0)), "{heard:?}");
        let cell = load(&params, 0);
        assert!(
            cell == 2.0 || (has_followed && cell == 3.0),
            "{cell} {heard:?}"
        );
    });
}

/// A cell under the second word of a bank of two levels, while its neighbour is being drained.
#[test]
fn a_write_during_a_drain_of_two_levels_is_given() {
    loom::model(|| {
        let (params, mut writes) = bank((0..65).map(|_| 0.0));
        params
            .cell(0)
            .expect("a cell")
            .store(1.0, Ordering::Release);
        let writer = write(&params, 64, 2.0);
        let mut heard = Vec::new();
        drain(&mut writes, &mut heard);
        writer.join().expect("it writes");
        drain(&mut writes, &mut heard);
        assert_eq!(heard, [(0, 1.0), (64, 2.0)]);
        assert!(!params.has_writes());
    });
}

/// A wire's node and the app write one cell while it is drained.
#[test]
fn two_writers_of_one_cell_leave_one_value() {
    loom::model(|| {
        let (params, mut writes) = bank([0.0]);
        let writers = [write(&params, 0, 1.0), write(&params, 0, 2.0)];
        let mut heard = Vec::new();
        drain(&mut writes, &mut heard);
        for writer in writers {
            writer.join().expect("it writes");
        }
        drain(&mut writes, &mut heard);
        let last = heard.last().expect("both wrote").1;
        assert!(last == 1.0 || last == 2.0);
        assert_eq!(load(&params, 0), last, "{heard:?}");
    });
}

/// A drain of a write does not write over the next one: the cell holds the app's last value as
/// soon as its store returns, without another drain.
#[test]
fn a_drain_leaves_a_later_write_in_the_cell() {
    loom::model(|| {
        let (params, mut writes) = bank([0.0]);
        params
            .cell(0)
            .expect("a cell")
            .store(1.0, Ordering::Release);
        let writer = write(&params, 0, 2.0);
        drain(&mut writes, &mut Vec::new());
        writer.join().expect("it writes");
        assert_eq!(load(&params, 0), 2.0);
    });
}
