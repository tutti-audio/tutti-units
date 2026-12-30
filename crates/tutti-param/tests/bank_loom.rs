//! Every interleaving of a bank's writers with its reader.
//!
//! `CARGO_BUILD_RUSTFLAGS="--cfg tutti_param_loom" cargo test -p tutti-param --features notify
//! --test bank_loom`
#![cfg(tutti_param_loom)]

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
        let stamp = writes.stamp();
        writes.follow(0, 3.0, stamp);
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
        let stamp = writes.stamp();
        let has_followed = writes.follow(0, 3.0, stamp);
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

/// A drain that accepts nothing, over two levels, while a cell beside it is written.
#[test]
fn a_refusal_of_two_levels_loses_no_write() {
    loom::model(|| {
        let (params, mut writes) = bank((0..65).map(|_| 0.0));
        params
            .cell(64)
            .expect("a cell")
            .store(1.0, Ordering::Release);
        let writer = write(&params, 0, 2.0);
        writes.drain(|_, _| false);
        writer.join().expect("it writes");
        assert!(params.has_writes());
        let mut heard = Vec::new();
        drain(&mut writes, &mut heard);
        heard.sort_by_key(|&(index, _)| index);
        assert_eq!(heard, [(0, 2.0), (64, 1.0)]);
    });
}

/// The reader follows a value and then sends the cell again, while the app writes.
#[test]
fn sending_again_loses_no_write() {
    loom::model(|| {
        let (params, mut writes) = bank([1.0]);
        let writer = write(&params, 0, 2.0);
        let mut heard = Vec::new();
        let stamp = writes.stamp();
        writes.follow(0, 3.0, stamp);
        writes.resend(0);
        drain(&mut writes, &mut heard);
        writer.join().expect("it writes");
        drain(&mut writes, &mut heard);
        assert_eq!(heard.last(), Some(&(0, 2.0)), "{heard:?}");
        assert_eq!(load(&params, 0), 2.0, "{heard:?}");
    });
}

/// A write at the moment the reader sets its notifier: the reader sees it, or is woken.
#[cfg(feature = "notify")]
#[test]
fn a_write_while_the_notifier_is_set_is_seen_or_notified() {
    use std::future::Future;
    use std::pin::pin;
    use std::task::{Context, Waker};
    use tutti_rt_notify::Notifiers;

    loom::model(|| {
        let (params, writes) = bank([0.0]);
        let (notifiers, _tick) = Notifiers::new();
        let (notifier, mut listener) = notifiers.notifier();
        let writer = write(&params, 0, 1.0);
        assert!(writes.set_notifier(notifier).is_ok());
        let is_seen = params.has_writes();
        writer.join().expect("it writes");
        let mut cx = Context::from_waker(Waker::noop());
        let is_notified = pin!(listener.notified()).poll(&mut cx).is_ready();
        assert!(is_seen || is_notified);
    });
}

fn patch(params: &ParamBank, index: usize, value: f64) -> thread::JoinHandle<bool> {
    let cell = params.cell(index).expect("a cell");
    let seen = cell.seen();
    thread::spawn(move || cell.store_if_unchanged(seen, value))
}

/// A drain of a write that is waiting puts the app's value in the cell while a
/// `store_if_unchanged` is between its two swaps.
#[test]
fn a_store_if_unchanged_during_a_drain_is_given() {
    loom::model(|| {
        let (params, mut writes) = bank([0.0]);
        params
            .cell(0)
            .expect("a cell")
            .store(1.0, Ordering::Release);
        let patcher = patch(&params, 0, 2.0);
        let mut heard = Vec::new();
        drain(&mut writes, &mut heard);
        assert!(patcher.join().expect("it stores"), "{heard:?}");
        drain(&mut writes, &mut heard);
        assert_eq!(heard.last(), Some(&(0, 2.0)), "{heard:?}");
        assert_eq!(load(&params, 0), 2.0, "{heard:?}");
    });
}

/// The app writes while a `store_if_unchanged` is made of what was seen before. Where it does not
/// store, the app's value stays; either way the cell and what is given agree.
///
/// The app's value stays also where it does store, as it came after what was seen, and the test
/// cannot ask for that: loom 0.7 lets a compare and swap read a value that another thread's plain
/// store has already replaced, and then lets the swap's value be the last one.
#[test]
fn a_write_and_a_store_if_unchanged_leave_the_cell_and_the_reader_agreed() {
    loom::model(|| {
        let (params, mut writes) = bank([1.0]);
        let patcher = patch(&params, 0, 2.0);
        let writer = write(&params, 0, 3.0);
        let mut heard = Vec::new();
        drain(&mut writes, &mut heard);
        let has_stored = patcher.join().expect("it stores");
        writer.join().expect("it writes");
        drain(&mut writes, &mut heard);
        let cell = load(&params, 0);
        assert_eq!(heard.last(), Some(&(0, cell)), "{heard:?}");
        assert!(cell == 3.0 || (has_stored && cell == 2.0), "{heard:?}");
    });
}

/// The app writes the very number a `store_if_unchanged` is storing, while the reader follows.
/// The cell and what is given agree. Where the call gave way to the follow, it can have put the
/// followed number over the app's write, which it cannot tell from its own.
#[test]
fn a_write_of_the_patch_s_value_beside_a_follow_leaves_one_value() {
    loom::model(|| {
        let (params, mut writes) = bank([1.0]);
        let patcher = patch(&params, 0, 2.0);
        let writer = write(&params, 0, 2.0);
        let stamp = writes.stamp();
        writes.follow(0, 3.0, stamp);
        let has_stored = patcher.join().expect("it stores");
        writer.join().expect("it writes");
        let mut heard = Vec::new();
        drain(&mut writes, &mut heard);
        let cell = load(&params, 0);
        assert_eq!(heard, [(0, cell)]);
        assert!(cell == 2.0 || (!has_stored && cell == 3.0), "{cell}");
    });
}

/// The reader follows at the moment of a `store_if_unchanged`: it stores and its value is
/// given, or it does not and the followed value stays, which the reader may then be given.
#[test]
fn a_store_if_unchanged_beside_a_follow_ends_on_one_of_them() {
    loom::model(|| {
        let (params, mut writes) = bank([1.0]);
        let patcher = patch(&params, 0, 2.0);
        let stamp = writes.stamp();
        let has_followed = writes.follow(0, 3.0, stamp);
        let has_stored = patcher.join().expect("it stores");
        let mut heard = Vec::new();
        drain(&mut writes, &mut heard);
        if has_stored {
            assert_eq!(heard, [(0, 2.0)]);
            assert_eq!(load(&params, 0), 2.0);
        } else {
            assert!(
                has_followed && (heard.is_empty() || heard == [(0, 3.0)]),
                "{heard:?}"
            );
            assert_eq!(load(&params, 0), 3.0);
        }
    });
}

/// The reader followed a value, and the app writes its old number while a `store_if_unchanged`
/// is made of what was seen. Where it does not store, the app's number stays; either way the
/// cell and what is given agree.
#[test]
fn a_write_of_the_value_before_a_follow_beside_a_store_if_unchanged() {
    loom::model(|| {
        let (params, mut writes) = bank([1.0]);
        let stamp = writes.stamp();
        writes.follow(0, 3.0, stamp);
        let patcher = patch(&params, 0, 2.0);
        let writer = write(&params, 0, 1.0);
        let mut heard = Vec::new();
        drain(&mut writes, &mut heard);
        let has_stored = patcher.join().expect("it stores");
        writer.join().expect("it writes");
        drain(&mut writes, &mut heard);
        let cell = load(&params, 0);
        assert_eq!(heard.last(), Some(&(0, cell)), "{heard:?}");
        assert!(cell == 1.0 || (has_stored && cell == 2.0), "{heard:?}");
    });
}
