//! The `pitch` domain's value tests: range contracts and trait impls, one module per concern.

mod modulation_range {
    //! `FrequencyRatio` keeps the range-checked contract: `new` refuses,
    //! `TryFrom` and serde agree with it.
    #![cfg(feature = "serde")]

    use crate::range_contract::{RangeContract, check_range_contract, check_range_serde};
    use tutti_units::{FrequencyRatio, OutOfRange};

    /// A frequency ratio is finite and above zero: zero is refused, an inharmonic value is not.
    #[test]
    fn a_frequency_ratio_is_finite_and_above_zero() {
        let c = RangeContract {
            new: FrequencyRatio::new,
            get: FrequencyRatio::get,
            valid: &[f64::MIN_POSITIVE, 0.5, 1.0, 1.5, 2.0, f64::MAX],
            invalid: &[0.0, -0.0, -1.0, f64::NEG_INFINITY, f64::INFINITY, f64::NAN],
        };
        check_range_contract(&c);
        check_range_serde(&c);
        assert_eq!(
            FrequencyRatio::try_from(0.0),
            Err(OutOfRange::<FrequencyRatio>(0.0))
        );
        assert!(
            OutOfRange::<FrequencyRatio>(-5.0)
                .to_string()
                .contains("-5")
        );
    }
}
