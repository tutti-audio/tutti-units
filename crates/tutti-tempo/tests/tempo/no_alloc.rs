//! The audio thread's calls do not allocate: every lookup, the view's hinted
//! ones and the cell queries, on a map with step and both ramp shapes.

use crate::common::{R, pt};
use assert_no_alloc::assert_no_alloc;
use core::num::NonZeroU64;
use tutti_tempo::{TempoMap, Transition};
use tutti_units::{Beat, Bpm, Frame, Seconds};

#[test]
fn queries_do_not_allocate() {
    let map = TempoMap::new((0..64).map(|i| {
        let shape = [
            Transition::Step,
            Transition::RampTime { end: None },
            Transition::RampBeats { end: None },
        ][i % 3];
        pt(
            i as f64 * 2.0,
            80.0 + (i % 7) as f64 * 10.0,
            if i == 63 { Transition::Step } else { shape },
        )
    }))
    .unwrap();
    let grid = NonZeroU64::new(128).unwrap();
    let mut acc = 0.0;
    assert_no_alloc(|| {
        let mut view = map.view(R);
        for i in 0..4000u64 {
            let beat = Beat::new((i % 130) as f64 * 0.97);
            let frame = Frame::new(i * 977);
            let secs = Seconds::new(i as f64 * 0.01);
            acc += map.seconds_at(beat).get() + view.seconds_at(beat).get();
            acc += map.beat_at_seconds(secs).get() + view.beat_at_seconds(secs).get();
            acc += map.tempo_at(beat).get() + view.tempo_at(beat).get();
            acc += view.tempo_slope(secs, secs + Seconds::new(0.1));
            acc += view.tempo_at_frame(frame).get();
            acc += view.beat_at_frame(frame).get();
            acc += view.frame_at_or_after(beat).get() as f64;
            acc += view.next_change(frame).map_or(0.0, |f| f.get() as f64);
            let cell = view.cell_at(frame, grid);
            acc += cell.beat_at(frame, R).get() + cell.tempo.get();
            acc += map.points().len() as f64;
        }
    });
    assert!(acc.is_finite() && acc > 0.0, "the calls ran");
}

/// Another single tempo is set in the memory the map has, and is the map `constant` builds.
#[test]
fn a_constant_tempo_is_set_without_allocating() {
    let step = |beat, bpm| pt(beat, bpm, Transition::Step);
    for mut map in [
        TempoMap::constant(Bpm::new(120.0).unwrap()),
        TempoMap::new([step(0.0, 100.0), step(3.0, 140.0), step(7.0, 80.0)]).unwrap(),
    ] {
        for bpm in [90.0, 133.7] {
            let tempo = Bpm::new(bpm).unwrap();
            assert_no_alloc(|| map.set_constant(tempo));
            assert_eq!(map, TempoMap::constant(tempo));
        }
    }
}
