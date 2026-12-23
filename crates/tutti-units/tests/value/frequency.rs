//! The `frequency` domain's value tests: range contracts and trait impls, one module per concern.

mod bounded_frequency_range {
    //! `PositiveHz` and `NonNegativeHz` keep the range-checked contract.
    #![cfg(feature = "serde")]

    use crate::range_contract::{RangeContract, check_range_contract, check_range_serde};
    use tutti_units::{Hz, NonNegativeHz, PositiveHz};

    /// A positive frequency is above zero and finite; none clamps.
    #[test]
    fn a_positive_frequency_is_above_zero() {
        let c = RangeContract {
            new: PositiveHz::new,
            get: PositiveHz::get,
            valid: &[f64::MIN_POSITIVE, 0.5, 440.0, f64::MAX],
            invalid: &[0.0, -0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY],
        };
        check_range_contract(&c);
        check_range_serde(&c);
        assert_eq!(PositiveHz::new(440.0).unwrap().hz(), Hz::new(440.0));
    }

    /// A band edge is a frequency from zero up that is finite; none clamps.
    #[test]
    fn a_band_edge_is_finite_and_not_negative() {
        let c = RangeContract {
            new: NonNegativeHz::new,
            get: NonNegativeHz::get,
            valid: &[0.0, 0.5, 24_000.0, f64::MAX],
            invalid: &[
                -1.0,
                -f64::MIN_POSITIVE,
                f64::NAN,
                f64::INFINITY,
                f64::NEG_INFINITY,
            ],
        };
        check_range_contract(&c);
        check_range_serde(&c);
        assert_eq!(NonNegativeHz::new(440.0).unwrap().hz(), Hz::new(440.0));
    }
}

mod sample_rate_range {
    //! `SampleRate` keeps the range-checked contract: `new` refuses, `TryFrom` and serde
    //! agree with it.
    #![cfg(feature = "serde")]

    use crate::range_contract::{RangeContract, check_range_contract, check_range_serde};
    use tutti_units::{OutOfRange, SampleRate};

    /// A rate is finite and above zero, with no audible floor or ceiling: that is
    /// the whole rule, and every consumer that wants a narrower one states it.
    #[test]
    fn a_rate_is_finite_and_above_zero() {
        let c = RangeContract {
            new: SampleRate::new,
            get: SampleRate::get,
            valid: &[
                f64::MIN_POSITIVE,
                1.0,
                8_000.0,
                44_100.0,
                48_000.0,
                192_000.0,
                f64::MAX,
            ],
            invalid: &[
                0.0,
                -0.0,
                -48_000.0,
                f64::NEG_INFINITY,
                f64::INFINITY,
                f64::NAN,
            ],
        };
        check_range_contract(&c);
        check_range_serde(&c);
        assert_eq!(
            SampleRate::try_from(0.0),
            Err(OutOfRange::<SampleRate>(0.0))
        );
        assert!(OutOfRange::<SampleRate>(-5.0).to_string().contains("-5"));
    }

    /// A whole number of Hertz is a rate unless it is zero.
    #[test]
    fn whole_hertz_refuse_only_zero() {
        assert_eq!(SampleRate::from_hz(48_000), Some(SampleRate::HZ_48000));
        assert_eq!(SampleRate::from_hz(0), None);
        assert_eq!(
            SampleRate::from_hz(u32::MAX).map(SampleRate::get),
            Some(f64::from(u32::MAX))
        );
    }
}

mod sample_rate_key {
    //! `SampleRate` keys a set.

    use std::collections::HashSet;
    use tutti_units::SampleRate;

    /// Equal rates are one key, however they were made, and unequal rates are two, down to the
    /// last bit.
    #[test]
    fn equal_rates_are_one_key() {
        fn needs_eq<T: Eq>() {}
        needs_eq::<SampleRate>();
        let next_up = f64::from_bits(48_000.0_f64.to_bits() + 1);
        let rates: HashSet<SampleRate> = [
            Some(SampleRate::HZ_48000),
            SampleRate::from_hz(48_000),
            SampleRate::new(48_000.0),
            SampleRate::new(next_up),
            Some(SampleRate::HZ_44100),
        ]
        .into_iter()
        .flatten()
        .collect();
        assert_eq!(rates.len(), 3);
        assert!(rates.contains(&SampleRate::HZ_48000));
        assert!(!rates.contains(&SampleRate::HZ_96000));
    }
}
