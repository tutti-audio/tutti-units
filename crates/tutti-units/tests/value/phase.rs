//! The `phase` domain's value tests: range contracts.

mod phase_range {
    //! `Phase` keeps the range-checked contract: `new`, `TryFrom` and serde agree.
    #![cfg(feature = "serde")]

    use crate::range_contract::{RangeContract, check_range_contract, check_range_serde};
    use tutti_units::Phase;

    /// A phase is within `0..1`: zero and the largest value below one build, one itself, anything
    /// outside, NaN and the infinities are refused.
    #[test]
    fn a_phase_is_within_zero_and_below_one() {
        let c = RangeContract {
            new: Phase::new,
            get: Phase::get,
            valid: &[0.0, f64::MIN_POSITIVE, 0.25, 0.5, 1.0_f64.next_down()],
            invalid: &[
                1.0,
                1.0_f64.next_up(),
                -f64::MIN_POSITIVE,
                -0.25,
                2.0,
                f64::NAN,
                f64::INFINITY,
                f64::NEG_INFINITY,
            ],
        };
        check_range_contract(&c);
        check_range_serde(&c);
    }
}
