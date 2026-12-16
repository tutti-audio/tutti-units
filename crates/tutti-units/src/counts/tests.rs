use super::*;

#[test]
fn a_count_round_trips_through_new_and_get_and_orders() {
    assert_eq!(Blocks::new(7).get(), 7);
    assert_eq!(Calls::ZERO.get(), 0);
    assert!(Chunks::new(1) < Chunks::new(2));
    assert_eq!(Resyncs::new(3).to_string(), "3");
    assert_eq!(
        Recoveries::new(u64::MAX) + Recoveries::new(1),
        Recoveries::new(u64::MAX)
    );
    assert_eq!(
        ClippedSamples::new(u64::MAX) + ClippedSamples::new(1),
        ClippedSamples::new(u64::MAX)
    );
    assert_eq!(
        [ClippedSamples::new(2), ClippedSamples::new(3)]
            .into_iter()
            .sum::<ClippedSamples>(),
        ClippedSamples::new(5)
    );
    assert_eq!(ClippedSamples::ZERO, ClippedSamples::ZERO);
    assert_eq!(Messages::new(2).to_string(), "2");
    assert_eq!(Messages::new(2) + Messages::new(1), Messages::new(3));
    assert_eq!(
        Messages::new(u64::MAX) + Messages::new(1),
        Messages::new(u64::MAX)
    );
}

#[test]
fn zero_is_new_of_zero_and_gets_zero() {
    assert_eq!(Blocks::ZERO, Blocks::ZERO);
    assert_eq!(Calls::ZERO, Calls::ZERO);
    assert_eq!(Chunks::ZERO, Chunks::ZERO);
    assert_eq!(Messages::ZERO, Messages::ZERO);
    assert_eq!(Resyncs::ZERO, Resyncs::ZERO);
    assert_eq!(crate::Samples::ZERO, crate::Samples::ZERO);
    let zeros = [
        Blocks::ZERO.get(),
        Calls::ZERO.get(),
        Chunks::ZERO.get(),
        Resyncs::ZERO.get(),
    ];
    assert_eq!(zeros, [0; 4]);
    assert_eq!(crate::Samples::ZERO.get(), 0);
}

#[test]
fn add_saturates_rather_than_wrapping() {
    assert_eq!(Blocks::new(3) + Blocks::new(4), Blocks::new(7));
    assert_eq!(Calls::new(u64::MAX) + Calls::new(1), Calls::new(u64::MAX));
    let mut acc = Blocks::new(1);
    acc += Blocks::new(2);
    assert_eq!(acc, Blocks::new(3));
    acc += Blocks::new(u64::MAX);
    assert_eq!(acc, Blocks::new(u64::MAX));
}

#[test]
fn a_sum_totals_and_saturates() {
    let none: [Calls; 0] = [];
    assert_eq!(none.into_iter().sum::<Calls>(), Calls::ZERO);
    assert_eq!(
        [1, 2, 3].map(Blocks::new).into_iter().sum::<Blocks>(),
        Blocks::new(6)
    );
    assert_eq!(
        [u64::MAX, 5].map(Blocks::new).into_iter().sum::<Blocks>(),
        Blocks::new(u64::MAX)
    );
}

#[test]
fn saturating_sub_is_the_count_since_and_zero_past_a_reset() {
    assert_eq!(
        Chunks::new(10).saturating_sub(Chunks::new(4)),
        Chunks::new(6)
    );
    assert_eq!(Chunks::new(4).saturating_sub(Chunks::new(10)), Chunks::ZERO);
    assert_eq!(Chunks::new(7).saturating_sub(Chunks::ZERO), Chunks::new(7));
    assert_eq!(Calls::new(10).saturating_sub(Calls::new(4)), Calls::new(6));
    assert_eq!(Calls::new(4).saturating_sub(Calls::new(10)), Calls::ZERO);
    assert_eq!(Calls::new(7).saturating_sub(Calls::ZERO), Calls::new(7));
}

/// Each field subtracts on its own and stops at zero.
#[test]
fn losses_saturating_sub_is_field_wise() {
    let four = |l, e, r, t| Losses {
        lost: l,
        evicted: e,
        refused: r,
        late: t,
    };
    assert_eq!(
        four(10, 2, 7, 0).saturating_sub(four(4, 5, 7, 3)),
        four(6, 0, 0, 0)
    );
    assert_eq!(
        four(1, 2, 3, 4).saturating_sub(Losses::ZERO),
        four(1, 2, 3, 4)
    );
    assert_eq!(Losses::ZERO.saturating_sub(four(1, 1, 1, 1)), Losses::ZERO);
}

/// Each field adds to its own field, and `dropped` leaves `late` out.
#[test]
fn addition_is_field_wise_and_dropped_excludes_late() {
    let four = |l, e, r, t| Losses {
        lost: l,
        evicted: e,
        refused: r,
        late: t,
    };
    let sum = four(1, 2, 3, 4) + four(10, 20, 30, 40);
    assert_eq!(sum, four(11, 22, 33, 44));
    assert_eq!(sum.dropped(), 66);
    assert_eq!(sum.total(), 110);
    let mut acc = Losses::ZERO;
    acc += Losses::refused(5);
    assert_eq!(acc.refused, 5);
    assert_eq!(
        [Losses::lost(1), Losses::late(1)]
            .into_iter()
            .sum::<Losses>(),
        Losses {
            lost: 1,
            late: 1,
            ..Losses::ZERO
        }
    );
}
