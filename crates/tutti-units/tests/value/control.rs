//! The `control` domain's value tests: range contracts and trait impls, one module per concern.

mod velocity_range {
    //! `Velocity` keeps the range-checked contract: `new`, `TryFrom` and serde agree, and
    //! `Unit::from_raw` saturates.

    #[cfg(feature = "serde")]
    use crate::range_contract::check_range_serde;
    use crate::range_contract::{RangeContract, check_range_contract};
    use tutti_units::{Unit, Velocity};

    /// A velocity is within `0..=1`, both ends included.
    #[test]
    fn a_velocity_is_within_zero_and_one() {
        let c = RangeContract {
            new: Velocity::new,
            get: Velocity::get,
            valid: &[0.0, f64::MIN_POSITIVE, 0.5, 1.0],
            invalid: &[
                -f64::MIN_POSITIVE,
                1.0_f64.next_up(),
                127.0,
                f64::NEG_INFINITY,
                f64::INFINITY,
                f64::NAN,
            ],
        };
        check_range_contract(&c);
        #[cfg(feature = "serde")]
        check_range_serde(&c);
    }

    /// `from_raw` and `clamped` hold the range: a NaN reads the softest velocity.
    #[test]
    fn from_raw_saturates_and_a_nan_reads_silent() {
        assert_eq!(Velocity::from_raw(1.5), Velocity::MAX);
        assert_eq!(Velocity::from_raw(f64::NEG_INFINITY), Velocity::SILENT);
        assert_eq!(Velocity::from_raw(f64::NAN), Velocity::SILENT);
        assert_eq!(Velocity::clamped(f64::NAN), Velocity::SILENT);
    }
}

mod bipolar_range {
    //! `Bipolar` keeps the range-checked contract: `new`, `TryFrom` and serde agree.
    #![cfg(feature = "serde")]

    use crate::range_contract::{RangeContract, check_range_contract, check_range_serde};
    use tutti_units::Bipolar;

    /// A bipolar amount is within `-1..=1`, and NaN and the infinities are refused.
    #[test]
    fn bipolar_keeps_the_range_contract() {
        let c = RangeContract {
            new: Bipolar::new,
            get: Bipolar::get,
            valid: &[-1.0, -0.5, 0.0, 0.25, 1.0],
            invalid: &[-1.001, 1.001, f64::NAN, f64::INFINITY, f64::NEG_INFINITY],
        };
        check_range_contract(&c);
        check_range_serde(&c);
    }
}

mod normalized_range {
    //! `Normalized` keeps the range-checked contract: `new` refuses, `TryFrom` and serde agree with it,
    //! and `Unit::from_raw` saturates.

    #[cfg(feature = "serde")]
    use crate::range_contract::check_range_serde;
    use crate::range_contract::{RangeContract, check_range_contract};
    use tutti_units::{Normalized, OutOfRange, Samples, Unit};

    /// A normalized value is within `0..=1`, both ends included.
    #[test]
    fn a_normalized_value_is_within_zero_and_one() {
        let c = RangeContract {
            new: Normalized::new,
            get: Normalized::get,
            valid: &[0.0, f64::MIN_POSITIVE, 0.25, 0.5, 1.0],
            invalid: &[
                -f64::MIN_POSITIVE,
                -1.0,
                1.0 + f64::EPSILON,
                40.0,
                f64::NEG_INFINITY,
                f64::INFINITY,
                f64::NAN,
            ],
        };
        check_range_contract(&c);
        #[cfg(feature = "serde")]
        check_range_serde(&c);
        assert_eq!(
            Normalized::try_from(2.0),
            Err(OutOfRange::<Normalized>(2.0))
        );
        assert!(OutOfRange::<Normalized>(2.0).to_string().contains("2"));
        assert!(
            OutOfRange::<Normalized>(2.0).to_string().contains("0..=1"),
            "{}",
            OutOfRange::<Normalized>(2.0)
        );
    }

    /// `from_raw` holds the range whatever it is handed: a value past an end lands on that end,
    /// an infinity on its nearer end, and a NaN reads the neutral.
    #[test]
    fn from_raw_saturates_and_a_nan_reads_the_neutral() {
        assert_eq!(Normalized::from_raw(1.5), Normalized::MAX);
        assert_eq!(Normalized::from_raw(-0.5), Normalized::MIN);
        assert_eq!(Normalized::from_raw(20_000.0).get(), 1.0);
        assert_eq!(Normalized::from_raw(f64::NAN).get(), 0.0);
        assert_eq!(Normalized::from_raw(f64::INFINITY), Normalized::MAX);
        assert_eq!(Normalized::from_raw(f64::NEG_INFINITY), Normalized::MIN);
        assert_eq!(Normalized::from_raw(f64::NAN), Normalized::NEUTRAL);
        assert_eq!(Normalized::clamped(f64::NAN), Normalized::NEUTRAL);
        assert_eq!(Normalized::from_raw(0.5).get(), 0.5);
    }

    /// The default is the neutral, and it is a valid value.
    #[test]
    fn the_default_is_the_valid_neutral() {
        assert_eq!(Normalized::default(), Normalized::NEUTRAL);
        assert_eq!(Normalized::new(0.0), Some(Normalized::default()));
    }

    /// A negative zero is accepted and stored as positive zero, so no value reads its sign.
    #[test]
    fn negative_zero_is_stored_as_positive_zero() {
        let zeros = [
            Normalized::new(-0.0).unwrap(),
            Normalized::from_raw(-0.0),
            Normalized::clamped(-0.0),
        ];
        for value in zeros {
            assert!(value.get().is_sign_positive(), "{value}");
            assert_eq!(value, Normalized::NEUTRAL);
        }
    }

    /// A plain value is not a normalized one: `new` refuses it and `clamped` saturates it, so
    /// `set_parameter(id, 20_000.0)` against a `[10, 22050]` Hz cutoff cannot be mistaken for a
    /// plain write.
    #[test]
    fn a_plain_value_cannot_masquerade_as_a_normalized_one() {
        assert_eq!(Normalized::clamped(20_000.0).get(), 1.0);
        assert_eq!(Normalized::new(20_000.0), None);
    }

    /// `progress` is `done / of` pinned onto `0..=1`: `of == 0` reads as arrived unless `done` is
    /// 0 too.
    #[test]
    fn progress_is_done_over_of_pinned_onto_the_unit_interval() {
        let progress = |done, of| Normalized::from_ratio(Samples::new(done), Samples::new(of));
        assert_eq!(progress(1, 4), Normalized::new(0.25).unwrap());
        assert_eq!(progress(4, 4), Normalized::new(1.0).unwrap());
        assert_eq!(progress(9, 4), Normalized::new(1.0).unwrap());
        assert_eq!(progress(3, 0), Normalized::new(1.0).unwrap());
        assert_eq!(progress(0, 0), Normalized::new(0.0).unwrap());
    }
}

mod serde_values {
    //! The composite values a document holds read back through their checks.
    #![cfg(feature = "serde")]

    use tutti_units::{Hz, LineRange};

    /// A range writes as its pair and reads back through `LineRange::new`: an inverted pair and a
    /// NaN end are refused.
    #[test]
    fn a_line_range_reads_back_through_its_check() {
        let range = LineRange::new(Hz::new(20.0), Hz::new(20_000.0)).unwrap();
        let json = serde_json::to_string(&range).unwrap();
        assert_eq!(json, "[20.0,20000.0]");
        assert_eq!(serde_json::from_str::<LineRange<Hz>>(&json).unwrap(), range);
        assert!(serde_json::from_str::<LineRange<Hz>>("[2.0,1.0]").is_err());
        assert!(serde_json::from_str::<LineRange<Hz>>("[null,1.0]").is_err());
    }
}
