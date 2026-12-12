//! The `stereo` domain's value tests: range contracts and trait impls, one module per concern.

mod balance_range {
    //! `Balance` keeps the range-checked contract: `new` refuses, `TryFrom` and serde agree
    //! with it, and `Unit::from_raw` saturates.

    #[cfg(feature = "serde")]
    use crate::range_contract::check_range_serde;
    use crate::range_contract::{RangeContract, check_range_contract};
    use tutti_units::{Balance, TryFromBalanceError, Unit};

    /// A balance is finite and within `-1.0..=1.0`, both ends included.
    #[test]
    fn a_balance_is_finite_and_within_its_range() {
        let c = RangeContract {
            new: Balance::new,
            get: Balance::get,
            valid: &[-1.0, -0.25, 0.0, 0.75, 1.0],
            invalid: &[
                -1.0000001,
                1.0000001,
                3.0,
                f64::NEG_INFINITY,
                f64::INFINITY,
                f64::NAN,
            ],
        };
        check_range_contract(&c);
        #[cfg(feature = "serde")]
        check_range_serde(&c);
        assert_eq!(Balance::try_from(3.0), Err(TryFromBalanceError(3.0)));
    }

    /// `from_raw` holds the range whatever it is handed: a value past an end lands on that end,
    /// an infinity on its nearer end, and a NaN reads the neutral.
    #[test]
    fn from_raw_saturates_and_a_nan_reads_the_neutral() {
        assert_eq!(Balance::from_raw(-1.0).get(), -1.0);
        assert_eq!(Balance::from_raw(1.0).get(), 1.0);
        assert_eq!(Balance::from_raw(f64::INFINITY), Balance::MAX);
        assert_eq!(Balance::from_raw(f64::NEG_INFINITY), Balance::MIN);
        assert_eq!(Balance::from_raw(f64::MAX), Balance::MAX);
        assert_eq!(Balance::from_raw(f64::NAN).get(), 0.0);
    }

    /// The default is the neutral, and it is a valid value.
    #[test]
    fn the_default_is_the_valid_neutral() {
        assert_eq!(Balance::default().get(), 0.0);
        assert_eq!(Balance::new(0.0), Some(Balance::default()));
    }

    /// The type orders by its raw.
    #[test]
    fn the_ends_order() {
        assert!(Balance::MIN < Balance::MAX);
        assert_eq!(Balance::MIN.min(Balance::MAX), Balance::MIN);
    }

    /// A symmetric range negates inside itself.
    #[test]
    fn negation_swaps_the_ends() {
        assert_eq!(-Balance::MAX, Balance::MIN);
        assert_eq!(-Balance::MIN, Balance::MAX);
    }
}

mod pan_range {
    //! `Pan` keeps the range-checked contract: `new` refuses, `TryFrom` and serde agree
    //! with it, and `Unit::from_raw` saturates.

    #[cfg(feature = "serde")]
    use crate::range_contract::check_range_serde;
    use crate::range_contract::{RangeContract, check_range_contract};
    use tutti_units::{Pan, TryFromPanError, Unit};

    /// A pan position is finite and within `-1.0..=1.0`, both ends included.
    #[test]
    fn a_pan_position_is_finite_and_within_its_range() {
        let c = RangeContract {
            new: Pan::new,
            get: Pan::get,
            valid: &[-1.0, -0.5, 0.0, 0.5, 1.0],
            invalid: &[
                -1.0000001,
                1.0000001,
                2.0,
                f64::NEG_INFINITY,
                f64::INFINITY,
                f64::NAN,
            ],
        };
        check_range_contract(&c);
        #[cfg(feature = "serde")]
        check_range_serde(&c);
        assert_eq!(Pan::try_from(2.0), Err(TryFromPanError(2.0)));
    }

    /// `from_raw` holds the range whatever it is handed: a value past an end lands on that end,
    /// an infinity on its nearer end, and a NaN reads the neutral.
    #[test]
    fn from_raw_saturates_and_a_nan_reads_the_neutral() {
        assert_eq!(Pan::from_raw(-1.0).get(), -1.0);
        assert_eq!(Pan::from_raw(1.0).get(), 1.0);
        assert_eq!(Pan::from_raw(f64::INFINITY), Pan::MAX);
        assert_eq!(Pan::from_raw(f64::NEG_INFINITY), Pan::MIN);
        assert_eq!(Pan::from_raw(f64::MAX), Pan::MAX);
        assert_eq!(Pan::from_raw(f64::NAN).get(), 0.0);
    }

    /// The default is the neutral, and it is a valid value.
    #[test]
    fn the_default_is_the_valid_neutral() {
        assert_eq!(Pan::default().get(), 0.0);
        assert_eq!(Pan::new(0.0), Some(Pan::default()));
    }

    /// The type orders by its raw.
    #[test]
    fn the_ends_order() {
        assert!(Pan::MIN < Pan::MAX);
        assert_eq!(Pan::MIN.min(Pan::MAX), Pan::MIN);
    }

    /// A symmetric range negates inside itself.
    #[test]
    fn negation_swaps_the_ends() {
        assert_eq!(-Pan::MAX, Pan::MIN);
        assert_eq!(-Pan::MIN, Pan::MAX);
    }
}

mod spatial_range {
    //! `StereoWidth` keeps the range-checked contract: `new` refuses, `TryFrom` and
    //! serde agree with it, and `Unit::from_raw` saturates.

    #[cfg(feature = "serde")]
    use crate::range_contract::check_range_serde;
    use crate::range_contract::{RangeContract, check_range_contract};
    use tutti_units::{StereoWidth, TryFromStereoWidthError, Unit};

    /// A stereo width is finite and within `0.0..=12.0`, both ends included.
    #[test]
    fn a_stereo_width_is_finite_and_within_its_range() {
        let c = RangeContract {
            new: StereoWidth::new,
            get: StereoWidth::get,
            valid: &[0.0, 0.5, 1.0, 2.0, 12.0],
            invalid: &[
                -0.0000001,
                12.0000001,
                12.5,
                f64::NEG_INFINITY,
                f64::INFINITY,
                f64::NAN,
            ],
        };
        check_range_contract(&c);
        #[cfg(feature = "serde")]
        check_range_serde(&c);
        assert_eq!(
            StereoWidth::try_from(12.5),
            Err(TryFromStereoWidthError(12.5))
        );
    }

    /// `from_raw` holds the range whatever it is handed: a value past an end lands on that end,
    /// an infinity on its nearer end, and a NaN reads the neutral.
    #[test]
    fn a_width_from_raw_saturates_and_a_nan_reads_natural() {
        assert_eq!(StereoWidth::from_raw(-3.0), StereoWidth::MIN);
        assert_eq!(StereoWidth::from_raw(40.0), StereoWidth::MAX);
        assert_eq!(StereoWidth::from_raw(f64::INFINITY), StereoWidth::MAX);
        assert_eq!(StereoWidth::from_raw(f64::NEG_INFINITY), StereoWidth::MIN);
        assert_eq!(StereoWidth::from_raw(f64::NAN).get(), 1.0);
    }

    /// The default is the neutral, and it is a valid value.
    #[test]
    fn a_width_default_is_the_valid_neutral() {
        assert_eq!(StereoWidth::default().get(), 1.0);
        assert_eq!(StereoWidth::new(1.0), Some(StereoWidth::default()));
    }
}

mod zero_to_one_range {
    //! `Spread` and `Mix`, the units over `0.0..=1.0`, keep the range-checked contract: `new`
    //! refuses, `TryFrom` and serde agree with it, and `Unit::from_raw` saturates.

    #[cfg(feature = "serde")]
    use crate::range_contract::check_range_serde;
    use crate::range_contract::{RangeContract, check_range_contract};
    use tutti_units::{Mix, Spread, TryFromMixError, TryFromSpreadError, Unit};

    /// A spread is finite and within `0.0..=1.0`, both ends included.
    #[test]
    fn a_spread_is_finite_and_within_its_range() {
        let c = RangeContract {
            new: Spread::new,
            get: Spread::get,
            valid: &[0.0, f64::MIN_POSITIVE, 0.5, 1.0],
            invalid: &[
                -f64::MIN_POSITIVE,
                1.0000001,
                2.0,
                f64::NEG_INFINITY,
                f64::INFINITY,
                f64::NAN,
            ],
        };
        check_range_contract(&c);
        #[cfg(feature = "serde")]
        check_range_serde(&c);
        assert_eq!(Spread::try_from(2.0), Err(TryFromSpreadError(2.0)));
    }

    /// `from_raw` holds the range whatever it is handed: a value past an end lands on that end,
    /// an infinity on its nearer end, and a NaN reads the neutral.
    #[test]
    fn from_raw_saturates_and_a_nan_reads_the_neutral() {
        assert_eq!(Spread::from_raw(0.0).get(), 0.0);
        assert_eq!(Spread::from_raw(1.0).get(), 1.0);
        assert_eq!(Spread::from_raw(f64::INFINITY), Spread::MAX);
        assert_eq!(Spread::from_raw(f64::NEG_INFINITY), Spread::MIN);
        assert_eq!(Spread::from_raw(f64::MAX), Spread::MAX);
        assert_eq!(Spread::from_raw(f64::NAN).get(), 0.0);
    }

    /// The default is the neutral, and it is a valid value.
    #[test]
    fn the_default_is_the_valid_neutral() {
        assert_eq!(Spread::default().get(), 0.0);
        assert_eq!(Spread::new(0.0), Some(Spread::default()));
    }

    /// The type orders by its raw.
    #[test]
    fn the_ends_order() {
        assert!(Spread::MIN < Spread::MAX);
        assert_eq!(Spread::MIN.min(Spread::MAX), Spread::MIN);
    }

    /// A mix is finite and within `0.0..=1.0`, both ends included.
    #[test]
    fn a_mix_is_finite_and_within_zero_to_one() {
        let c = RangeContract {
            new: Mix::new,
            get: Mix::get,
            valid: &[0.0, f64::MIN_POSITIVE, 0.5, 1.0],
            invalid: &[
                -f64::MIN_POSITIVE,
                1.0000001,
                2.0,
                f64::NEG_INFINITY,
                f64::INFINITY,
                f64::NAN,
            ],
        };
        check_range_contract(&c);
        #[cfg(feature = "serde")]
        check_range_serde(&c);
        assert_eq!(Mix::try_from(1.5), Err(TryFromMixError(1.5)));
        assert_eq!(Mix::new(0.0), Some(Mix::DRY));
        assert_eq!(Mix::new(1.0), Some(Mix::WET));
    }

    /// `from_raw` holds the range whatever it is handed: a value past an end lands on that end,
    /// an infinity on its nearer end, and a NaN reads the neutral, which is wet.
    #[test]
    fn a_mix_from_raw_saturates_and_a_nan_reads_wet() {
        assert_eq!(Mix::from_raw(1.5), Mix::WET);
        assert_eq!(Mix::from_raw(-0.5), Mix::DRY);
        assert_eq!(Mix::from_raw(f64::INFINITY), Mix::WET);
        assert_eq!(Mix::from_raw(f64::NEG_INFINITY), Mix::DRY);
        assert_eq!(Mix::from_raw(f64::NAN), Mix::WET);
        assert_eq!(Mix::from_raw(0.25).get(), 0.25);
    }

    /// The default is wet, the node as it is, and it is a valid value; the ends are the consts.
    #[test]
    fn a_mix_default_is_the_valid_wet() {
        assert_eq!(Mix::default(), Mix::WET);
        assert_eq!(Mix::new(1.0), Some(Mix::default()));
        assert_eq!((Mix::DRY, Mix::WET), (Mix::MIN, Mix::MAX));
    }

    /// The type orders by its raw.
    #[test]
    fn a_mix_orders_by_its_raw() {
        assert!(Mix::DRY < Mix::WET);
        assert_eq!(Mix::DRY.min(Mix::WET), Mix::DRY);
        assert_eq!(
            Mix::new(0.5)
                .unwrap()
                .clamp(Mix::DRY, Mix::new(0.25).unwrap()),
            Mix::new(0.25).unwrap()
        );
    }
}
