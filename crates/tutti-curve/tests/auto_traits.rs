//! Every public type of `tutti-curve` is `Send + Sync`, so a law, a piece or a trajectory crosses
//! to an audio thread and into a shared cell. A type that stops being one fails to compile here.

use tutti_curve::{
    Breakpoint, Curvature, Exponent, FadeLaw, FrameProgress, Law, Piece, Trajectory,
    TryFromCurvatureError, TryFromExponentError,
};
use tutti_units::Db;

fn assert_send_sync<T: Send + Sync + 'static>() {}

#[test]
fn every_public_type_is_send_and_sync() {
    assert_send_sync::<Breakpoint<Db>>();
    assert_send_sync::<Curvature>();
    assert_send_sync::<Exponent>();
    assert_send_sync::<FadeLaw>();
    assert_send_sync::<FrameProgress>();
    assert_send_sync::<Law>();
    assert_send_sync::<Piece>();
    assert_send_sync::<Trajectory<Db>>();
    assert_send_sync::<TryFromCurvatureError>();
    assert_send_sync::<TryFromExponentError>();
}

fn assert_copy<T: Copy>() {}

#[test]
fn the_values_a_segment_carries_are_copy() {
    assert_copy::<Law>();
    assert_copy::<FadeLaw>();
    assert_copy::<Piece>();
    assert_copy::<Breakpoint<Db>>();
    assert_copy::<FrameProgress>();
}
