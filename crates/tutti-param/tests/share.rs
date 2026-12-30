//! One value under two names, and storing only where nobody else has stored.

use core::sync::atomic::Ordering;

use assert_no_alloc::{AllocDisabler, assert_no_alloc};
use tutti_param::{Param, ParamBank, ParamCell, ParamWrites, ShareError, bank};
use tutti_units::{Hz, Pan};

#[global_allocator]
static ALLOCATOR: AllocDisabler = AllocDisabler;

fn cell(value: f64) -> ParamCell {
    let param = Param::new(Hz::new(0.0));
    let cell = param.to_cell();
    cell.store(value, Ordering::Release);
    cell
}

fn bank_cell(params: &ParamBank, index: usize) -> ParamCell {
    params.cell(index).expect("a cell")
}

fn load(cell: &ParamCell) -> f64 {
    cell.load(Ordering::Acquire)
}

fn drained(writes: &mut ParamWrites) -> Vec<(usize, f64)> {
    let mut out = Vec::new();
    writes.drain(|index, value| {
        out.push((index, value));
        true
    });
    out
}

#[test]
fn every_handle_of_a_follower_has_the_value_of_the_root() {
    let (follower, root) = (cell(1.0), cell(2.0));
    let cloned_before = follower.clone();
    let address = follower.as_ptr();

    follower.share_with(&root).expect("both are free");

    for handle in [&follower, &cloned_before, &follower.clone()] {
        assert_eq!(load(handle), 2.0);
        assert!(handle.root().ptr_eq(&root));
        // It is still its own handle.
        assert!(!handle.ptr_eq(&root));
        assert_eq!(handle.as_ptr(), address);
    }
    assert_ne!(follower.as_ptr(), root.as_ptr());
    cloned_before.store(3.0, Ordering::Release);
    assert_eq!(load(&root), 3.0);
    root.store(4.0, Ordering::Release);
    assert_eq!(load(&follower), 4.0);
    assert!(root.root().ptr_eq(&root));
}

#[test]
fn a_copy_of_a_follower_has_the_value_of_the_root_and_shares_nothing() {
    let follower = Param::new(Hz::new(1.0));
    let root = Param::new(Hz::new(2.0));
    follower.share_with(&root).expect("both are free");

    let mut unique = follower.clone();
    unique.make_unique();
    let unshared = follower.to_cell().to_unshared();
    assert_eq!((unique.load(), load(&unshared)), (Hz::new(2.0), 2.0));

    root.store(Hz::new(3.0));
    assert_eq!(follower.load(), Hz::new(3.0));
    assert_eq!(follower.load_raw(), 3.0);
    assert_eq!((unique.load(), load(&unshared)), (Hz::new(2.0), 2.0));
    assert!(!follower.ptr_eq(&root));
}

#[test]
fn a_follower_reads_the_root_through_its_own_unit() {
    let follower = Param::new(Pan::MAX);
    let root = Param::new(Pan::MAX);
    follower.share_with(&root).expect("both are free");
    root.to_cell().store(9.0, Ordering::Release);
    assert_eq!((follower.load(), follower.load_raw()), (Pan::MAX, 9.0));
}

#[test]
fn there_is_one_step_and_no_loop() {
    let [a, b, c, d] = [1.0, 2.0, 3.0, 4.0].map(cell);
    assert_eq!(a.share_with(&a.clone()), Ok(()));
    assert_eq!(a.share_with(&b), Ok(()));

    // What shares already is left as it is, from either side.
    assert_eq!(a.share_with(&b), Ok(()));
    assert_eq!(b.share_with(&a), Ok(()));
    assert_eq!(a.share_with(&a), Ok(()));

    assert_eq!(a.share_with(&c), Err(ShareError::AlreadyShared));
    assert_eq!(b.share_with(&c), Err(ShareError::Followed));

    // Following a follower is following its root.
    assert_eq!(c.share_with(&a), Ok(()));
    assert!(c.root().ptr_eq(&b));
    assert_eq!(a.share_with(&c), Ok(()));
    assert_eq!(load(&c), 2.0);

    // A refused call leaves a cell free, to follow or to be followed.
    assert_eq!(b.share_with(&d), Err(ShareError::Followed));
    assert_eq!(d.share_with(&c), Ok(()));
    assert!(d.root().ptr_eq(&b));
}

#[test]
fn a_cell_of_a_bank_cannot_follow_but_can_be_followed() {
    let (params, mut writes) = bank([1.0, 2.0]);
    let (first, second) = (bank_cell(&params, 0), bank_cell(&params, 1));
    let outside = cell(3.0);

    assert_eq!(first.share_with(&outside), Err(ShareError::InBank));
    assert_eq!(first.share_with(&second), Err(ShareError::InBank));
    assert_eq!(first.share_with(&bank_cell(&params, 0)), Ok(()));

    assert_eq!(outside.share_with(&first), Ok(()));
    assert_eq!(first.share_with(&outside), Ok(()));
    assert_eq!(load(&outside), 1.0);
    assert!(drained(&mut writes).is_empty());

    // Its stores are writes of the bank's cell.
    outside.store(4.0, Ordering::Release);
    assert_eq!(drained(&mut writes), [(0, 4.0)]);
    let seen = outside.seen();
    assert!(outside.store_if_unchanged(seen, 5.0));
    assert_eq!(drained(&mut writes), [(0, 5.0)]);

    // And what the reader follows is read through it.
    let stamp = writes.stamp();
    assert!(writes.follow(0, 6.0, stamp));
    assert_eq!(load(&outside), 6.0);
}

#[test]
fn a_value_is_stored_only_where_nobody_stored_since_it_was_seen() {
    let cutoff = cell(1.0);
    let seen = cutoff.seen();
    assert!(cutoff.store_if_unchanged(seen, 2.0));
    assert_eq!(load(&cutoff), 2.0);
    // Its own store counts.
    assert!(!cutoff.store_if_unchanged(seen, 3.0));
    assert_eq!(load(&cutoff), 2.0);

    let seen = cutoff.seen();
    cutoff.store(4.0, Ordering::Release);
    assert!(!cutoff.store_if_unchanged(seen, 3.0));
    assert_eq!(load(&cutoff), 4.0);

    // The same number again is not noticed.
    let seen = cutoff.seen();
    cutoff.store(4.0, Ordering::Release);
    assert!(cutoff.store_if_unchanged(seen, 3.0));
}

#[test]
fn what_was_seen_is_compared_bit_for_bit() {
    let number = cell(0.0);
    let seen = number.seen();
    number.store(-0.0, Ordering::Release);
    assert!(!number.store_if_unchanged(seen, 1.0));

    number.store(f64::NAN, Ordering::Release);
    let seen = number.seen();
    assert!(number.store_if_unchanged(seen, 1.0));
    assert_eq!(load(&number), 1.0);

    let (params, _writes) = bank([f64::NAN]);
    let number = bank_cell(&params, 0);
    let seen = number.seen();
    assert!(number.store_if_unchanged(seen, -0.0));
    assert_eq!(load(&number).to_bits(), (-0.0_f64).to_bits());
}

#[test]
fn a_follower_sees_and_stores_at_the_root() {
    let (follower, root) = (cell(1.0), cell(2.0));
    follower.share_with(&root).expect("both are free");
    let seen = follower.seen();
    assert_eq!(seen, root.seen());
    root.store(3.0, Ordering::Release);
    assert!(!follower.store_if_unchanged(seen, 4.0));
    let seen = root.seen();
    assert!(follower.store_if_unchanged(seen, 4.0));
    assert_eq!(load(&root), 4.0);
}

#[test]
fn a_store_if_unchanged_into_a_bank_is_a_write() {
    let (params, mut writes) = bank([1.0]);
    let knob = bank_cell(&params, 0);
    let seen = knob.seen();
    assert!(knob.store_if_unchanged(seen, 2.0));
    assert!(writes.is_written(0) && params.has_writes());
    assert_eq!(drained(&mut writes), [(0, 2.0)]);
    assert_eq!(load(&knob), 2.0);
}

#[test]
fn a_store_if_unchanged_into_a_bank_loses_to_the_app_and_to_a_follow() {
    let (params, mut writes) = bank([1.0]);
    let knob = bank_cell(&params, 0);

    let seen = knob.seen();
    knob.store(2.0, Ordering::Release);
    assert!(!knob.store_if_unchanged(seen, 3.0));
    assert_eq!(drained(&mut writes), [(0, 2.0)]);
    assert_eq!(load(&knob), 2.0);

    // The other side turns its own knob: no write of the app, and still a change.
    let seen = knob.seen();
    let stamp = writes.stamp();
    assert!(writes.follow(0, 4.0, stamp));
    assert!(!knob.store_if_unchanged(seen, 3.0));
    assert_eq!(load(&knob), 4.0);
    assert!(!writes.is_written(0) && drained(&mut writes).is_empty());

    // Seen after the follow, where the cell and the app's value differ.
    let seen = knob.seen();
    assert!(knob.store_if_unchanged(seen, 5.0));
    assert_eq!(drained(&mut writes), [(0, 5.0)]);
    assert_eq!(load(&knob), 5.0);
}

/// The reader followed 3.0 and the app then stored that number: nothing of it shows in the cell,
/// and `false` must still leave the cell as the app did.
#[test]
fn a_refused_store_if_unchanged_leaves_nothing_of_its_value() {
    let (params, mut writes) = bank([1.0]);
    let knob = bank_cell(&params, 0);
    let stamp = writes.stamp();
    assert!(writes.follow(0, 3.0, stamp));
    let seen = knob.seen();
    knob.store(3.0, Ordering::Release);

    assert!(!knob.store_if_unchanged(seen, 2.0));
    assert_eq!(load(&knob), 3.0);
    assert_eq!(drained(&mut writes), [(0, 3.0)]);
    assert_eq!(load(&knob), 3.0);
}

#[test]
fn is_newer_is_true_where_a_follow_would_refuse() {
    let (params, mut writes) = bank([0.0; 3]);
    let (_other_params, other_writes) = bank([0.0; 3]);
    let early = writes.stamp();
    let check = |writes: &mut ParamWrites, index, stamp, expected: bool| {
        assert_eq!(writes.is_newer(index, stamp), expected, "cell {index}");
        assert_eq!(writes.follow(index, 0.5, stamp), !expected, "cell {index}");
    };

    check(&mut writes, 0, early, false);
    // Another reader's stamp.
    check(&mut writes, 0, other_writes.stamp(), true);
    // Written and not accepted, at any stamp.
    bank_cell(&params, 1).store(1.0, Ordering::Release);
    check(&mut writes, 1, early, true);
    // Accepted after the stamp; not after a later one.
    drained(&mut writes);
    check(&mut writes, 1, early, true);
    let late = writes.stamp();
    check(&mut writes, 1, late, false);
    // To be sent again.
    writes.resend(2);
    check(&mut writes, 2, late, true);
    drained(&mut writes);
    // Forgotten after the stamp: every cell, also one never written.
    let before = writes.stamp();
    writes.forget_writes();
    check(&mut writes, 0, before, true);
    let after = writes.stamp();
    check(&mut writes, 0, after, false);

    // No such cell: not newer, and not followed.
    for stamp in [early, after, other_writes.stamp()] {
        assert!(!writes.is_newer(3, stamp));
        assert!(!writes.follow(3, 0.5, stamp));
    }
}

#[test]
fn what_the_audio_thread_may_do_does_not_allocate() {
    let (params, mut writes) = bank([0.0]);
    let follower = cell(1.0);
    follower.share_with(&bank_cell(&params, 0)).expect("free");
    let plain = cell(1.0);
    assert_no_alloc(|| {
        follower.store(2.0, Ordering::Release);
        assert_eq!(load(&follower), 2.0);
        assert!(follower.store_if_unchanged(follower.seen(), 3.0));
        assert!(plain.store_if_unchanged(plain.seen(), 3.0));
        let stamp = writes.stamp();
        assert!(writes.is_newer(0, stamp));
        writes.drain(|_, _| true);
    });
}
