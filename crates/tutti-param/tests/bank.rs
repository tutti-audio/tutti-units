//! A bank: which cells are written, what follows, and what the audio thread may do.

use core::sync::atomic::Ordering;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::thread;

use assert_no_alloc::{AllocDisabler, assert_no_alloc};
use tutti_param::{
    Controls, ParamBank, ParamList, ParamWrites, Stamp, atomic_float::AtomicF64, bank,
};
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
    let stamp = writes.stamp();
    assert!(!writes.follow(0, 1.0, stamp));
    assert!(!writes.resend(0) && !writes.is_written(0));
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

fn store(params: &ParamBank, index: usize, value: f64) {
    params
        .cell(index)
        .expect("a cell")
        .store(value, Ordering::Release);
}

fn load(params: &ParamBank, index: usize) -> f64 {
    params.cell(index).expect("a cell").load(Ordering::Acquire)
}

/// In banks of each depth, refused cells stay, are given by a later drain, and are not followed.
#[test]
fn a_refused_cell_stays_written() {
    for len in [3, 65, 5000, 300_000] {
        let (params, mut writes) = bank((0..len).map(|_| 0.0));
        let at = [0, len / 2, len - 1];
        for index in at {
            store(&params, index, 1.0);
        }
        writes.drain(|_, _| false);
        assert!(params.has_writes(), "{len}");
        let stamp = writes.stamp();
        for index in at {
            assert!(writes.is_written(index));
            assert!(!writes.follow(index, 0.5, stamp), "not accepted yet");
        }
        let mut given = written(&mut writes);
        given.sort_by_key(|&(index, _)| index);
        assert_eq!(given, at.map(|index| (index, 1.0)), "{len}");
        assert!(!params.has_writes());
        let stamp = writes.stamp();
        assert!(writes.follow(len - 1, 0.5, stamp));
    }
}

/// With room for as many as the first 128 cells that are written before each drain, the others
/// still get through, also with one cell that is never accepted.
#[test]
fn cells_written_again_and_again_keep_no_other_out() {
    let (params, mut writes) = bank((0..5000).map(|_| 0.0));
    let rare = [150, 4096, 4999];
    for index in rare {
        store(&params, index, 1.0);
    }
    store(&params, 3, 1.0);
    let mut sent = Vec::new();
    for block in 0..4 {
        for index in 0..128 {
            store(&params, index, f64::from(block));
        }
        let mut room = 127;
        writes.drain(|index, _| {
            let is_taken = index != 7 && room > 0;
            if is_taken {
                room -= 1;
                sent.push(index);
            }
            is_taken
        });
    }
    for index in rare {
        assert!(sent.contains(&index), "{index} was never sent");
    }
    assert!(writes.is_written(7));
}

/// An answer asked for before a value was accepted is too old for that cell, and for no other.
#[test]
fn an_answer_older_than_an_accepted_write_is_not_followed() {
    let (params, mut writes) = bank([0.0, 0.0]);
    let asked = writes.stamp();
    store(&params, 0, 0.8);
    assert_eq!(written(&mut writes), [(0, 0.8)]);
    assert!(!writes.follow(0, 0.2, asked));
    assert!(writes.follow(1, 0.2, asked));
    assert_eq!((load(&params, 0), load(&params, 1)), (0.8, 0.2));
    let again = writes.stamp();
    assert!(writes.follow(0, 0.2, again), "asked since");
}

#[test]
fn a_cell_is_sent_again_with_the_value_it_has() {
    let (params, mut writes) = bank((0..100).map(|_| 0.0));
    store(&params, 70, 0.5);
    assert_eq!(written(&mut writes), [(70, 0.5)]);
    let stamp = writes.stamp();
    assert!(writes.follow(70, 0.75, stamp), "the device says");
    assert!(writes.resend(70) && writes.resend(2) && !writes.resend(100));
    assert!(params.has_writes() && writes.is_written(70) && writes.is_written(2));
    let stamp = writes.stamp();
    assert!(
        !writes.follow(70, 0.1, stamp),
        "a new device cannot say first"
    );
    writes.drain(|_, _| false);
    assert_eq!(written(&mut writes), [(2, 0.0), (70, 0.75)]);
    assert!(!params.has_writes() && !writes.is_written(70));

    // A write meanwhile is what is sent.
    writes.resend(70);
    store(&params, 70, 0.25);
    assert_eq!(written(&mut writes), [(70, 0.25)]);
}

/// A source of numbers that repeats from run to run.
struct Random(u64);

impl Random {
    fn below(&mut self, count: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % count as u64) as usize
    }
}

/// Values need 1 to 4 places of 4, some 5. Every cell that fits is accepted within as many drains
/// as there are cells being written, whatever is written again meanwhile.
#[test]
fn no_cell_that_fits_waits_for_ever() {
    const ROOM: usize = 4;
    for seed in 1..=2000 {
        let mut random = Random(u64::wrapping_mul(seed, 0x9E37_79B9_7F4A_7C15));
        let (params, mut writes) = bank((0..5000).map(|_| 0.0));
        let cells: Vec<usize> = (0..2 + random.below(12))
            .map(|_| match random.below(3) {
                0 => random.below(5000),
                _ => random.below(200),
            })
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let sizes: BTreeMap<usize, usize> = cells
            .iter()
            .map(|&cell| (cell, 1 + random.below(ROOM + 1)))
            .collect();
        // How often each is written again: 0 is never, 1 before each drain.
        let every: Vec<usize> = cells.iter().map(|_| random.below(4)).collect();
        let mut waits = BTreeMap::new();
        for &cell in &cells {
            store(&params, cell, 1.0);
            waits.insert(cell, 0);
        }
        for drain in 0..20 * cells.len() {
            for (&cell, &every) in cells.iter().zip(&every) {
                if every != 0 && random.below(every) == 0 {
                    store(&params, cell, drain as f64);
                    waits.entry(cell).or_insert(0);
                }
            }
            let mut room = ROOM;
            writes.drain(|cell, _| {
                let is_taken = sizes[&cell] <= room;
                if is_taken {
                    room -= sizes[&cell];
                    waits.remove(&cell);
                }
                is_taken
            });
            for (&cell, drains) in &mut waits {
                *drains += 1;
                assert!(
                    sizes[&cell] > ROOM || *drains <= cells.len(),
                    "seed {seed}: cell {cell} of {sizes:?} waits since {drains} drains"
                );
            }
        }
    }
}

enum ToDevice {
    Set(usize, f64),
    Done(Stamp),
    Ask(usize, Stamp),
}

enum FromDevice {
    Moved(usize, f64),
    Done(Stamp),
    Is(usize, f64, Stamp),
}

/// A device with knobs, and a queue each way. What it says unasked is followed with the stamp of
/// the last drain it has answered for. However they cross, the cells end as the device does.
#[test]
fn a_device_followed_as_the_docs_say_ends_up_agreeing() {
    const CELLS: usize = 3;
    for seed in 1..=20_000 {
        let mut random = Random(u64::wrapping_mul(seed, 0x9E37_79B9_7F4A_7C15));
        let (params, mut writes) = bank([0.0; CELLS]);
        let mut device = [0.0; CELLS];
        let mut to_device = VecDeque::new();
        let mut from_device = VecDeque::new();
        let mut caught_up = writes.stamp();
        let mut number = 0.0;
        let mut steps = 0;
        loop {
            let is_over = steps >= 60;
            if is_over && to_device.is_empty() && from_device.is_empty() && !params.has_writes() {
                break;
            }
            steps += 1;
            assert!(steps < 10_000, "seed {seed} does not come to rest");
            number += 1.0;
            match random.below(if is_over { 3 } else { 5 }) {
                0 => {
                    let mut is_sent = false;
                    writes.drain(|cell, value| {
                        to_device.push_back(ToDevice::Set(cell, value));
                        is_sent = true;
                        true
                    });
                    if is_sent {
                        to_device.push_back(ToDevice::Done(writes.stamp()));
                    }
                }
                1 => match to_device.pop_front() {
                    Some(ToDevice::Set(cell, value)) => device[cell] = value,
                    Some(ToDevice::Done(stamp)) => from_device.push_back(FromDevice::Done(stamp)),
                    Some(ToDevice::Ask(cell, stamp)) => {
                        from_device.push_back(FromDevice::Is(cell, device[cell], stamp));
                    }
                    None => {}
                },
                2 => {
                    let said = match from_device.pop_front() {
                        Some(FromDevice::Done(stamp)) => {
                            caught_up = stamp;
                            None
                        }
                        Some(FromDevice::Moved(cell, value)) => Some((cell, value, caught_up)),
                        Some(FromDevice::Is(cell, value, asked)) => Some((cell, value, asked)),
                        None => None,
                    };
                    if let Some((cell, value, since)) = said
                        && !writes.follow(cell, value, since)
                        && !writes.is_written(cell)
                    {
                        to_device.push_back(ToDevice::Ask(cell, writes.stamp()));
                    }
                }
                3 => store(&params, random.below(CELLS), number),
                _ => {
                    let cell = random.below(CELLS);
                    device[cell] = number;
                    from_device.push_back(FromDevice::Moved(cell, number));
                }
            }
        }
        for (cell, &value) in device.iter().enumerate() {
            assert_eq!(load(&params, cell), value, "seed {seed}, cell {cell}");
        }
    }
}

#[test]
fn forgotten_writes_are_not_sent_and_old_stamps_are_too_old() {
    let (params, mut writes) = bank((0..5000).map(|_| 0.0));
    store(&params, 0, 1.0);
    writes.resend(70);
    store(&params, 4999, 1.0);
    writes.drain(|_, _| false);
    let before = writes.stamp();
    writes.forget_writes();
    assert!(!params.has_writes());
    assert!([0, 70, 4999].iter().all(|&cell| !writes.is_written(cell)));
    assert!(written(&mut writes).is_empty());
    assert!(!writes.follow(0, 0.5, before));
    assert!(!writes.follow(1, 0.5, before), "a cell never written too");
    let after = writes.stamp();
    assert!(writes.follow(0, 0.5, after));
    store(&params, 1, 0.75);
    assert_eq!(written(&mut writes), [(1, 0.75)]);
}

#[test]
fn a_stamp_of_another_bank_is_refused() {
    let (_first_params, first) = bank([0.0]);
    let (params, mut second) = bank([0.0]);
    assert!(!second.follow(0, 0.5, first.stamp()));
    assert_eq!(load(&params, 0), 0.0);
    let own = second.stamp();
    assert!(second.follow(0, 0.5, own));
}

#[test]
fn following_is_no_write_and_an_unaccepted_write_wins() {
    let (params, mut writes) = bank([0.0, 0.0]);
    let [first, second] = [0, 1].map(|i| params.param::<Normalized>(i).expect("a cell"));
    let stamp = writes.stamp();
    second.store(Normalized::MAX);
    assert!(writes.follow(0, 0.5, stamp));
    assert!(!writes.follow(1, 0.5, stamp));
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
        assert!(writes.set_notifier(notifier).is_ok());
        (notifiers, tick, listener)
    };
    let mut given = 0;
    assert_no_alloc(|| {
        cell.store(Hz::new(1.0));
        writes.drain(|_, _| {
            given += 1;
            true
        });
        let stamp = writes.stamp();
        writes.follow(4999, 2.0, stamp);
        assert!(!params.has_writes());
        writes.resend(4999);
        assert!(writes.is_written(4999));
        writes.drain(|_, _| false);
        writes.drain(|_, _| true);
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
                let stamp = writes.stamp();
                writes.follow(7, -1.0, stamp);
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
fn a_write_notifies_and_nothing_else_does() {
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
    let (notifier, mut first) = notifiers.notifier();
    let (other, mut second) = notifiers.notifier();
    assert!(writes.set_notifier(notifier).is_ok());
    let given_back = writes.set_notifier(other).expect_err("one is set");
    let stamp = writes.stamp();
    assert!(writes.follow(0, 1.0, stamp));
    assert!(!is_notified(&mut first));
    store(&params, 0, 2.0);
    assert!(is_notified(&mut first));
    assert!(!is_notified(&mut second));
    writes.drain(|_, _| false);
    writes.resend(0);
    assert!(!is_notified(&mut first), "neither is a write");
    given_back.notify();
    assert!(is_notified(&mut second), "it came back whole");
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

/// The course that `is_written` describes for a saved state and the values it lacks.
#[test]
fn a_write_during_a_restore_wins_over_a_kept_value() {
    let (params, mut writes) = bank([0.0]);
    let tone = params.param::<Hz>(0).unwrap();
    let kept = 0.3;

    writes.forget_writes();
    tone.store(Hz::new(kept));
    let mut device = 0.1; // the saved state is restored
    tone.store(Hz::new(0.8)); // the app, meanwhile
    let asked = writes.stamp();
    assert!(!writes.follow(0, device, asked));
    writes.drain(|_, value| {
        device = value;
        true
    });
    assert_eq!((device, tone.load().get()), (0.8, 0.8));
}
