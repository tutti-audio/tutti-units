use super::*;

/// A cascade adds without passing the bound, a merge takes the max, and the gap between two is a
/// frame count that saturates.
#[test]
fn latencies_cascade_merge_and_compensate() {
    let a = Latency::new(Samples::new(128)).unwrap();
    let b = Latency::new(Samples::new(64)).unwrap();
    assert_eq!(a.checked_add(b), Latency::new(Samples::new(192)));
    assert_eq!(a.max(b), a);
    assert_eq!(a.get().saturating_sub(b.get()), Samples::new(64));
    assert_eq!(b.get().saturating_sub(a.get()), Samples::ZERO);
    assert!(Latency::ZERO.is_zero());
}

/// The sum stops at the bound: `checked_add` refuses past it and `saturating_add` stops at it.
#[test]
fn a_sum_past_the_bound_is_refused_or_stops_at_it() {
    let one = Latency::new(Samples::new(1)).unwrap();
    assert_eq!(Latency::MAX.get(), Samples::new(u32::MAX as usize));
    assert_eq!(Latency::MAX.checked_add(Latency::ZERO), Some(Latency::MAX));
    assert_eq!(Latency::MAX.checked_add(one), None);
    assert_eq!(Latency::MAX.saturating_add(one), Latency::MAX);
    assert_eq!(Latency::MAX.saturating_add(Latency::MAX), Latency::MAX);
    let below = Latency::new(Samples::new(u32::MAX as usize - 1)).unwrap();
    assert_eq!(below.checked_add(one), Some(Latency::MAX));
}

/// An unbounded tail must stay distinguishable from no tail at all.
///
/// This is the whole reason [`Tail`] is a sum type. A source may answer
/// `f64::INFINITY` for its tail, and
/// `Seconds::to_samples` maps every non-finite input to `Samples::ZERO` —
/// correct for NaN and negatives, exactly backwards for `+∞`. Carried as a
/// number, "infinite reverb" and "no tail" arrive bit-identical, and a
/// bounce that sizes its render from that number truncates the reverb
/// completely.
#[test]
fn unbounded_is_not_none() {
    assert_ne!(Tail::Unbounded, Tail::None);

    // `samples()` refuses to answer for both `Unbounded` and `Unknown`, so
    // a caller cannot accidentally read either as zero.
    assert_eq!(Tail::None.samples(), Some(Samples::ZERO));
    assert_eq!(Tail::Unbounded.samples(), None);
    assert_eq!(Tail::Unknown.samples(), None);
    assert_eq!(
        Tail::Finite(Samples::new(512)).samples(),
        Some(Samples::new(512))
    );
}

/// Seconds: `+∞` is unbounded, zero is none, a finite span rounds up, and
/// NaN, negatives and `-∞` are unknown rather than unbounded or none.
#[test]
fn from_seconds_reads_only_plus_infinity_as_unbounded() {
    let rate = SampleRate::HZ_48000;
    assert_eq!(
        Tail::from_seconds(Seconds::new(f64::INFINITY), rate),
        Tail::Unbounded
    );
    assert_eq!(Tail::from_seconds(Seconds::ZERO, rate), Tail::None);
    assert_eq!(
        Tail::from_seconds(Seconds::new(0.5), rate),
        Tail::Finite(Samples::new(24_000))
    );
    // A part of a frame still needs that frame.
    assert_eq!(
        Tail::from_seconds(Seconds::new(1.0 / 96_000.0), rate),
        Tail::Finite(Samples::new(1))
    );
    for junk in [f64::NAN, f64::NEG_INFINITY, -1.0] {
        assert_eq!(
            Tail::from_seconds(Seconds::new(junk), rate),
            Tail::Unknown,
            "{junk}"
        );
    }
}

/// A processor that has said nothing is not a processor that said "no tail".
#[test]
fn unknown_is_not_none() {
    assert_ne!(Tail::Unknown, Tail::None);
    assert_eq!(Tail::default(), Tail::Unknown);
}

/// A cascade adds and a merge takes the max — the two rules that let a
/// statically composed chain report without anyone walking it.
#[test]
fn cascade_adds_and_merge_takes_the_longer() {
    let a = Tail::Finite(Samples::new(2000));
    let b = Tail::Finite(Samples::new(3000));
    assert_eq!(a.then(b), Tail::Finite(Samples::new(5000)));
    assert_eq!(a.max(b), Tail::Finite(Samples::new(3000)));
}

/// A merge keeps the longer leg, not the shorter: tail asks when a signal
/// last leaves, not when it first arrives.
#[test]
fn a_merge_is_not_the_shorter_leg() {
    let slow = Tail::Finite(Samples::new(3000));
    let fast = Tail::Finite(Samples::new(100));
    assert_eq!(slow.max(fast), Tail::Finite(Samples::new(3000)));
    assert_ne!(slow.max(fast), fast);
}

/// Nothing that never decays can be composed away.
#[test]
fn unbounded_survives_composition() {
    let n = Tail::Finite(Samples::new(100));
    assert_eq!(Tail::Unbounded.then(n), Tail::Unbounded);
    assert_eq!(n.then(Tail::Unbounded), Tail::Unbounded);
    assert_eq!(Tail::Unbounded.max(n), Tail::Unbounded);
    assert_eq!(n.max(Tail::Unbounded), Tail::Unbounded);
}

/// An unreported processor poisons a composition rather than counting as zero:
/// it is not evidence of a short tail.
#[test]
fn unknown_survives_composition() {
    let n = Tail::Finite(Samples::new(100));
    assert_eq!(Tail::Unknown.then(n), Tail::Unknown);
    assert_eq!(n.max(Tail::Unknown), Tail::Unknown);
    // But `Unbounded` still outranks it — that much IS known.
    assert_eq!(Tail::Unknown.then(Tail::Unbounded), Tail::Unbounded);
}

/// Composing silence with silence stays silence, rather than becoming a
/// zero-length `Finite`.
#[test]
fn composing_no_tails_stays_none() {
    assert_eq!(Tail::None.then(Tail::None), Tail::None);
    assert_eq!(Tail::None.max(Tail::None), Tail::None);
}
