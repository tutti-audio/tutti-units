//! A bank: which cells are written, what follows, and what the audio thread may do.

use core::sync::atomic::Ordering;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::thread;

use assert_no_alloc::{AllocDisabler, assert_no_alloc};
use tutti_param::{Controls, ParamList, ParamWrites, atomic_float::AtomicF64, bank};
use tutti_units::{Hz, Normalized};

#[global_allocator]
static ALLOCATOR: AllocDisabler = AllocDisabler;

fn written(writes: &mut ParamWrites) -> Vec<(usize, f64)> {
    let mut out = Vec::new();
    writes.drain(|index, value| {
        out.push((index, value));
        true
    });
    out
}

/// Cells at the edges of the words of each level, in a bank of three levels.
#[test]
fn each_written_cell_is_given_once_with_its_last_value() {
    const LEN: usize = 300_000;
    let (params, mut writes) = bank((0..LEN).map(|_| 0.0));
    assert_eq!((params.len(), params.is_empty()), (LEN, false));
    assert!(!params.has_writes() && written(&mut writes).is_empty());
    let at = [299_999, 4096, 0, 63, 64, 4095, 262_144, 262_143];
    for (value, &index) in at.iter().enumerate() {
        let cell = params.cell(index).expect("a cell");
        cell.store(-1.0, Ordering::Release);
        cell.store(value as f64, Ordering::Release);
    }
    assert!(params.has_writes());
    let mut expected: Vec<_> = at.iter().enumerate().map(|(v, &i)| (i, v as f64)).collect();
    expected.sort_by_key(|&(index, _)| index);
    assert_eq!(written(&mut writes), expected);
    assert!(!params.has_writes() && written(&mut writes).is_empty());
}

#[test]
fn a_bank_with_no_cell_has_none() {
    let (params, mut writes) = bank([]);
    assert!(params.is_empty() && !params.has_writes());
    assert!(params.cell(0).is_none() && params.param::<Hz>(0).is_none());
    assert!(!writes.follow(0, 1.0));
    assert!(written(&mut writes).is_empty());
}

#[test]
fn every_handle_of_a_cell_writes_it_and_a_copy_does_not() {
    let (params, mut writes) = bank([440.0, 0.0]);
    let param = params.param::<Hz>(0).expect("a cell");
    assert_eq!(param.load(), Hz::new(440.0));

    param.clone().store(Hz::new(1.0));
    assert_eq!(written(&mut writes), [(0, 1.0)]);
    param.to_cell().store(2.0, Ordering::Release);
    assert_eq!(written(&mut writes), [(0, 2.0)]);
    // As a generic editor finds it.
    let listed = param.params();
    listed[0].cell().store(3.0, Ordering::Release);
    assert_eq!(written(&mut writes), [(0, 3.0)]);
    assert!(listed[0].cell().ptr_eq(&params.cell(0).expect("a cell")));

    let mut unique = param.clone();
    unique.make_unique();
    unique.store(Hz::new(9.0));
    param.to_cell().to_unshared().store(9.0, Ordering::Release);
    let bare: Arc<AtomicF64> = params.cell(1).expect("a cell").into();
    bare.store(9.0, Ordering::Release);
    assert!(written(&mut writes).is_empty());
    assert_eq!(params.cell(1).expect("a cell").load(Ordering::Acquire), 9.0);
}

#[test]
fn a_refused_cell_stays_written() {
    let (params, mut writes) = bank([0.0; 3]);
    for index in 0..3 {
        params
            .cell(index)
            .expect("a cell")
            .store(1.0, Ordering::Release);
    }
    writes.drain(|index, _| index != 1);
    assert!(params.has_writes());
    assert!(
        !writes.follow(1, 0.5),
        "the app's value is not accepted yet"
    );
    assert_eq!(written(&mut writes), [(1, 1.0)]);
    assert!(writes.follow(1, 0.5));
}

#[test]
fn following_is_no_write_and_an_unaccepted_write_wins() {
    let (params, mut writes) = bank([0.0, 0.0]);
    let [first, second] = [0, 1].map(|i| params.param::<Normalized>(i).expect("a cell"));
    second.store(Normalized::MAX);
    assert!(writes.follow(0, 0.5));
    assert!(!writes.follow(1, 0.5));
    assert_eq!(first.load().get(), 0.5);
    assert_eq!(second.load(), Normalized::MAX);
    assert_eq!(written(&mut writes), [(1, 1.0)]);
    assert!(!params.has_writes());
}

#[test]
fn a_panic_in_accept_loses_no_write() {
    let (params, mut writes) = bank((0..200).map(|_| 0.0));
    for index in [3, 4, 130] {
        params
            .cell(index)
            .expect("a cell")
            .store(1.0, Ordering::Release);
    }
    let mut first = true;
    let panicked = catch_unwind(AssertUnwindSafe(|| {
        writes.drain(|index, _| {
            assert!(index != 4 || !std::mem::take(&mut first), "once");
            true
        });
    }));
    assert!(panicked.is_err());
    assert_eq!(written(&mut writes), [(4, 1.0), (130, 1.0)]);
}

#[test]
fn the_audio_thread_writes_drains_and_follows_without_allocating() {
    let (params, mut writes) = bank((0..5000).map(|_| 0.0));
    let cell = params.param::<Hz>(4999).expect("a cell");
    #[cfg(feature = "notify")]
    let _kept = {
        let (notifiers, tick) = tutti_rt_notify::Notifiers::new();
        let (notifier, listener) = notifiers.notifier();
        params.add_notifier(notifier);
        (notifiers, tick, listener)
    };
    let mut given = 0;
    assert_no_alloc(|| {
        cell.store(Hz::new(1.0));
        writes.drain(|_, _| {
            given += 1;
            true
        });
        writes.follow(4999, 2.0);
        assert!(!params.has_writes());
    });
    assert_eq!(given, 1);
}

/// A node writes a cell from a wire while the app writes it too.
#[test]
fn two_writers_and_a_reader_end_on_one_value() {
    let (params, mut writes) = bank([0.0; 130]);
    let over = AtomicBool::new(false);
    let mut heard = [0.0; 130];
    thread::scope(|scope| {
        let writers: Vec<_> = [1.0, 2.0]
            .into_iter()
            .map(|from| {
                let params = params.clone();
                scope.spawn(move || {
                    for round in 0..2000 {
                        let cell = params.cell(round % 130).expect("a cell");
                        cell.store(from * 10_000.0 + round as f64, Ordering::Release);
                    }
                })
            })
            .collect();
        let reader = scope.spawn(|| {
            while !over.load(Ordering::Acquire) {
                writes.drain(|index, value| {
                    heard[index] = value;
                    true
                });
                writes.follow(7, -1.0);
            }
        });
        for writer in writers {
            writer.join().expect("it writes");
        }
        over.store(true, Ordering::Release);
        reader.join().expect("it reads");
    });
    writes.drain(|index, value| {
        heard[index] = value;
        true
    });
    for (index, &value) in heard.iter().enumerate() {
        let cell = params.cell(index).expect("a cell").load(Ordering::Acquire);
        // A follow after the last accepted write stays; nothing else differs.
        assert!(
            cell == value || (index == 7 && cell == -1.0),
            "{index}: {cell} {value}"
        );
        assert!(value >= 10_000.0);
    }
}

#[cfg(feature = "notify")]
#[test]
fn a_write_notifies_every_notifier_and_a_follow_none() {
    use std::future::Future;
    use std::pin::pin;
    use std::task::{Context, Waker};
    use tutti_rt_notify::{Listener, Notifiers};

    fn is_notified(listener: &mut Listener) -> bool {
        let mut cx = Context::from_waker(Waker::noop());
        pin!(listener.notified()).poll(&mut cx).is_ready()
    }

    let (params, mut writes) = bank([0.0]);
    let (notifiers, _tick) = Notifiers::new();
    let mut listeners: Vec<_> = (0..3)
        .map(|_| {
            let (notifier, listener) = notifiers.notifier();
            params.add_notifier(notifier);
            listener
        })
        .collect();
    assert!(writes.follow(0, 1.0));
    assert!(!listeners.iter_mut().any(is_notified));
    params
        .cell(0)
        .expect("a cell")
        .store(2.0, Ordering::Release);
    assert!(listeners.iter_mut().all(is_notified));
    writes.drain(|_, _| false);
    assert!(
        !listeners.iter_mut().any(is_notified),
        "a refusal is no write"
    );
}

/// Listing a bank as controls, as a plugin's parameters are listed.
#[test]
fn a_bank_can_be_listed_by_name() {
    struct Desk(tutti_param::ParamBank);
    impl Controls for Desk {
        fn list(&self, list: &mut ParamList) {
            for index in 0..self.0.len() {
                let fader = self.0.param::<Normalized>(index).expect("a cell");
                list.field(&format!("fader {index}"), &fader);
            }
        }
    }
    let (params, mut writes) = bank([0.0, 0.0]);
    Desk(params).params()[1]
        .cell()
        .store(0.25, Ordering::Release);
    assert_eq!(written(&mut writes), [(1, 0.25)]);
}
