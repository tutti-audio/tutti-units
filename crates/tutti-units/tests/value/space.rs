//! The `space` domain's value tests: range contracts and trait impls, one module per concern.

mod distance_range {
    //! `Speed` keeps the range-checked contract: `new` refuses, `TryFrom`
    //! and serde agree with it.
    #![cfg(feature = "serde")]

    use crate::range_contract::{RangeContract, check_range_contract, check_range_serde};
    use tutti_units::{OutOfRange, Speed};

    /// A speed is finite and above zero: zero is refused.
    #[test]
    fn a_speed_is_finite_and_above_zero() {
        let c = RangeContract {
            new: Speed::new,
            get: Speed::get,
            valid: &[f64::MIN_POSITIVE, 1.0, 343.0, 1_500.0, f64::MAX],
            invalid: &[
                0.0,
                -0.0,
                -343.0,
                f64::NEG_INFINITY,
                f64::INFINITY,
                f64::NAN,
            ],
        };
        check_range_contract(&c);
        check_range_serde(&c);
        assert_eq!(Speed::try_from(0.0), Err(OutOfRange::<Speed>(0.0)));
        assert!(OutOfRange::<Speed>(-5.0).to_string().contains("-5"));
    }

    /// The speed of sound in air at 20 degrees Celsius is 343 m/s.
    #[test]
    fn sound_in_air_is_343_metres_per_second() {
        assert_eq!(Speed::SOUND_IN_AIR_20C.get(), 343.0);
    }
}

mod metres_range {
    //! `Metres` keeps the range-checked contract: `new` refuses, `TryFrom` and serde agree with it,
    //! and `Unit::from_raw` saturates.

    #[cfg(feature = "serde")]
    use crate::range_contract::check_range_serde;
    use crate::range_contract::{RangeContract, check_range_contract};
    use tutti_units::{Metres, OutOfRange, Unit};

    /// A distance is within `0..=f64::MAX`: zero is a distance, a negative or non-finite raw is not.
    #[test]
    fn a_distance_is_within_zero_and_f64_max() {
        let c = RangeContract {
            new: Metres::new,
            get: Metres::get,
            valid: &[0.0, f64::MIN_POSITIVE, 0.5, 343.0, f64::MAX],
            invalid: &[
                -1.0,
                -f64::MIN_POSITIVE,
                f64::NEG_INFINITY,
                f64::INFINITY,
                f64::NAN,
            ],
        };
        check_range_contract(&c);
        #[cfg(feature = "serde")]
        check_range_serde(&c);
        assert_eq!(Metres::try_from(-5.0), Err(OutOfRange::<Metres>(-5.0)));
        assert!(OutOfRange::<Metres>(-5.0).to_string().contains("-5"));
        assert!(
            OutOfRange::<Metres>(-5.0)
                .to_string()
                .contains("0..=f64::MAX"),
            "{}",
            OutOfRange::<Metres>(-5.0)
        );
    }

    /// `from_raw` holds the range whatever it is handed: a value past an end lands on that end,
    /// an infinity on its nearer end, and a NaN reads the neutral.
    #[test]
    fn from_raw_saturates_and_a_nan_reads_the_neutral() {
        assert_eq!(Metres::from_raw(-1.0), Metres::MIN);
        assert_eq!(Metres::from_raw(-1e300), Metres::NEUTRAL);
        assert_eq!(Metres::from_raw(f64::MAX), Metres::MAX);
        assert_eq!(Metres::from_raw(f64::INFINITY), Metres::MAX);
        assert_eq!(Metres::from_raw(f64::NEG_INFINITY), Metres::MIN);
        assert_eq!(Metres::from_raw(f64::NAN), Metres::NEUTRAL);
        assert_eq!(Metres::clamped(f64::NAN), Metres::NEUTRAL);
        assert_eq!(Metres::from_raw(2.5).get(), 2.5);
    }

    /// The default is the neutral, and it is a valid value.
    #[test]
    fn the_default_is_the_valid_neutral() {
        assert_eq!(Metres::default(), Metres::NEUTRAL);
        assert_eq!(Metres::new(0.0), Some(Metres::default()));
        assert_eq!(Metres::NEUTRAL, Metres::NEUTRAL);
    }

    /// A negative zero is accepted and stored as positive zero, so no value reads its sign.
    #[test]
    fn negative_zero_is_stored_as_positive_zero() {
        let zeros = [
            Metres::new(-0.0).unwrap(),
            Metres::from_raw(-0.0),
            Metres::clamped(-0.0),
        ];
        for value in zeros {
            assert!(value.get().is_sign_positive(), "{value}");
            assert_eq!(value, Metres::NEUTRAL);
        }
    }
}

mod spatial_range {
    //! `Elevation` keeps the range-checked contract: `new` refuses, `TryFrom` and
    //! serde agree with it, and `Unit::from_raw` saturates.

    #[cfg(feature = "serde")]
    use crate::range_contract::check_range_serde;
    use crate::range_contract::{RangeContract, check_range_contract};
    use tutti_units::{Elevation, OutOfRange, Unit};

    /// A height is finite and within `-90.0..=90.0`, both poles included.
    #[test]
    fn a_height_is_finite_and_within_the_poles() {
        let c = RangeContract {
            new: Elevation::new,
            get: Elevation::get,
            valid: &[-90.0, -45.0, 0.0, 45.0, 90.0],
            invalid: &[
                -90.0000001,
                90.0000001,
                91.0,
                f64::NEG_INFINITY,
                f64::INFINITY,
                f64::NAN,
            ],
        };
        check_range_contract(&c);
        #[cfg(feature = "serde")]
        check_range_serde(&c);
        assert_eq!(
            Elevation::try_from(91.0),
            Err(OutOfRange::<Elevation>(91.0))
        );
    }

    /// `from_raw` holds the range whatever it is handed: a value past a pole lands on it, an
    /// infinity on its nearer pole, and a NaN reads level.
    #[test]
    fn from_raw_saturates_and_a_nan_reads_level() {
        assert_eq!(Elevation::from_raw(120.0), Elevation::UP);
        assert_eq!(Elevation::from_raw(-120.0), Elevation::DOWN);
        assert_eq!(Elevation::from_raw(f64::INFINITY), Elevation::UP);
        assert_eq!(Elevation::from_raw(f64::NEG_INFINITY), Elevation::DOWN);
        assert_eq!(Elevation::from_raw(f64::NAN), Elevation::NEUTRAL);
    }

    /// The default is the neutral, and it is a valid value.
    #[test]
    fn an_elevation_default_is_the_valid_neutral() {
        assert_eq!(Elevation::default(), Elevation::NEUTRAL);
        assert_eq!(Elevation::new(0.0), Some(Elevation::default()));
    }

    /// The poles order and negate into each other.
    #[test]
    fn the_poles_order_and_negate_into_each_other() {
        assert!(Elevation::DOWN < Elevation::UP);
        assert_eq!(Elevation::DOWN.min(Elevation::UP), Elevation::DOWN);
        assert_eq!(-Elevation::UP, Elevation::DOWN);
        assert_eq!(-Elevation::DOWN, Elevation::UP);
    }

    /// A tilt past a pole stops there, and an interpolation never leaves the poles.
    #[test]
    fn a_tilt_past_a_pole_saturates_and_and_lerp_stays_between_them() {
        assert_eq!(
            Elevation::clamped(Elevation::UP.get() + 10.0),
            Elevation::UP
        );
        assert_eq!(
            Elevation::clamped(Elevation::DOWN.get() + -10.0),
            Elevation::DOWN
        );
        assert_eq!(
            Elevation::clamped(Elevation::NEUTRAL.get() + 30.0),
            Elevation::new(30.0).unwrap()
        );
        for t in [-2.0, 0.0, 0.25, 1.0, 3.0] {
            let e = Elevation::DOWN.lerp(Elevation::UP, t);
            assert!((-90.0..=90.0).contains(&e.get()), "t {t}: {e:?}");
        }
    }

    /// A NaN tilt or interpolation parameter reads level, as `from_raw` does.
    #[test]
    fn a_nan_tilt_and_lerp_map_to_level() {
        assert_eq!(
            Elevation::clamped(Elevation::UP.get() + f64::NAN),
            Elevation::NEUTRAL
        );
        assert_eq!(
            Elevation::DOWN.lerp(Elevation::UP, f64::NAN),
            Elevation::NEUTRAL
        );
    }
}
