//! Every public type of `tutti-tempo` is `Send + Sync`, so a map crosses to the audio thread
//! and a view is held for a block on it. A type that stops being one fails to compile here.

use tutti_tempo::{
    CellGrid, FrameClock, LoopRange, SegmentOrigin, TempoCell, TempoError, TempoMap, TempoPoint,
    TempoView, TimelineSegment, Transition, TryFromCellGridError, TryFromLoopRangeError,
};

fn assert_send_sync<T: Send + Sync>() {}

#[test]
fn every_public_type_is_send_and_sync() {
    assert_send_sync::<CellGrid>();
    assert_send_sync::<FrameClock>();
    assert_send_sync::<LoopRange>();
    assert_send_sync::<SegmentOrigin>();
    assert_send_sync::<TempoCell>();
    assert_send_sync::<TempoError>();
    assert_send_sync::<TempoMap>();
    assert_send_sync::<TempoPoint>();
    assert_send_sync::<TempoView<'static>>();
    assert_send_sync::<TimelineSegment>();
    assert_send_sync::<Transition>();
    assert_send_sync::<TryFromCellGridError>();
    assert_send_sync::<TryFromLoopRangeError>();
}
