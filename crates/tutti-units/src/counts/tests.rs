use super::*;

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
