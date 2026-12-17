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

mod cents_span_range {
    //! `CentsSpan` keeps the range-checked contract: `new` refuses, `TryFrom` and serde agree with it,
    //! and `Unit::from_raw` saturates.

    #[cfg(feature = "serde")]
    use crate::range_contract::check_range_serde;
    use crate::range_contract::{RangeContract, check_range_contract};
    use tutti_units::{CentsSpan, OutOfRange, Unit};

    /// A cents span is within `0..=f64::MAX`: NaN, the infinities and every negative are refused.
    #[test]
    fn a_cents_span_is_within_zero_and_f64_max() {
        let c = RangeContract {
            new: CentsSpan::new,
            get: CentsSpan::get,
            valid: &[0.0, f64::MIN_POSITIVE, 0.5, 12.0, 1200.0, f64::MAX],
            invalid: &[-0.001, -50.0, f64::NEG_INFINITY, f64::INFINITY, f64::NAN],
        };
        check_range_contract(&c);
        #[cfg(feature = "serde")]
        check_range_serde(&c);
        assert_eq!(
            CentsSpan::try_from(-50.0),
            Err(OutOfRange::<CentsSpan>(-50.0))
        );
        assert!(OutOfRange::<CentsSpan>(-50.0).to_string().contains("-50"));
        assert!(
            OutOfRange::<CentsSpan>(-50.0)
                .to_string()
                .contains("0..=f64::MAX"),
            "{}",
            OutOfRange::<CentsSpan>(-50.0)
        );
    }

    /// `from_raw` holds the range whatever it is handed: a value past an end lands on that end,
    /// an infinity on its nearer end, and a NaN reads the neutral.
    #[test]
    fn from_raw_saturates_and_a_nan_reads_the_neutral() {
        assert_eq!(CentsSpan::from_raw(-1.0), CentsSpan::MIN);
        assert_eq!(CentsSpan::from_raw(-1e300), CentsSpan::NEUTRAL);
        assert_eq!(CentsSpan::from_raw(f64::MAX), CentsSpan::MAX);
        assert_eq!(CentsSpan::from_raw(f64::INFINITY), CentsSpan::MAX);
        assert_eq!(CentsSpan::from_raw(f64::NEG_INFINITY), CentsSpan::MIN);
        assert_eq!(CentsSpan::from_raw(f64::NAN), CentsSpan::NEUTRAL);
        assert_eq!(CentsSpan::clamped(f64::NAN), CentsSpan::NEUTRAL);
        assert_eq!(CentsSpan::from_raw(12.0).get(), 12.0);
    }

    /// The default is the neutral, and it is a valid value.
    #[test]
    fn the_default_is_the_valid_neutral() {
        assert_eq!(CentsSpan::default(), CentsSpan::NEUTRAL);
        assert_eq!(CentsSpan::new(0.0), Some(CentsSpan::default()));
        assert_eq!(CentsSpan::NEUTRAL, CentsSpan::NEUTRAL);
    }

    /// A negative zero is accepted and stored as positive zero, so no value reads its sign.
    #[test]
    fn negative_zero_is_stored_as_positive_zero() {
        let zeros = [
            CentsSpan::new(-0.0).unwrap(),
            CentsSpan::from_raw(-0.0),
            CentsSpan::clamped(-0.0),
        ];
        for value in zeros {
            assert!(value.get().is_sign_positive(), "{value}");
            assert_eq!(value, CentsSpan::NEUTRAL);
        }
    }
}
