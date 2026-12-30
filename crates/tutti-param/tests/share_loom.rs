//! Every interleaving of two threads that share cells at once.
//!
//! `CARGO_BUILD_RUSTFLAGS="--cfg tutti_param_loom" cargo test -p tutti-param --test share_loom`
#![cfg(tutti_param_loom)]

use loom::thread;
use tutti_param::{Param, ParamCell, ShareError};
use tutti_units::Hz;

fn cell(value: f64) -> ParamCell {
    Param::new(Hz::new(value)).to_cell()
}

fn share(follower: &ParamCell, root: &ParamCell) -> thread::JoinHandle<Result<(), ShareError>> {
    let (follower, root) = (follower.clone(), root.clone());
    thread::spawn(move || follower.share_with(&root))
}

/// A root follows nobody: there is one step from any cell.
fn assert_one_step(cells: &[&ParamCell]) {
    for cell in cells {
        let root = cell.root();
        assert!(root.root().ptr_eq(&root), "a chain or a loop");
    }
}

#[test]
fn two_cells_shared_each_with_the_other_make_no_loop() {
    loom::model(|| {
        let (a, b) = (cell(1.0), cell(2.0));
        let other_thread = share(&b, &a);
        let first = a.share_with(&b);
        let second = other_thread.join().expect("it shares");
        assert_one_step(&[&a, &b]);
        // Where a call returns `Ok`, the two share.
        if first.is_ok() || second.is_ok() {
            assert!(a.root().ptr_eq(&b.root()), "{first:?} {second:?}");
        }
        // Asking again does it.
        if first.is_err() && second.is_err() {
            assert_eq!(a.share_with(&b), Ok(()));
        }
    });
}

#[test]
fn a_cell_that_follows_is_not_followed_at_the_same_time() {
    loom::model(|| {
        let (a, b, c) = (cell(1.0), cell(2.0), cell(3.0));
        let other_thread = share(&b, &c);
        let first = a.share_with(&b);
        let second = other_thread.join().expect("it shares");
        assert_one_step(&[&a, &b, &c]);
        assert!(first.is_err() || a.root().ptr_eq(&b.root()), "{first:?}");
        assert!(second.is_err() || b.root().ptr_eq(&c), "{second:?}");
    });
}

#[test]
fn a_cell_follows_one_of_two_roots() {
    loom::model(|| {
        let (a, b, c) = (cell(1.0), cell(2.0), cell(3.0));
        let other_thread = share(&a, &c);
        let first = a.share_with(&b);
        let second = other_thread.join().expect("it shares");
        assert_one_step(&[&a, &b, &c]);
        assert!(first.is_ok() != second.is_ok(), "{first:?} {second:?}");
        assert!(a.root().ptr_eq(if first.is_ok() { &b } else { &c }));
    });
}
