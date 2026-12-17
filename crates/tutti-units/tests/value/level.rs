//! The `level` domain's value tests: range contracts and trait impls, one module per concern.

mod finite_db_range {
    //! `FiniteDb` keeps the range-checked contract.

    #[cfg(feature = "serde")]
    use crate::range_contract::check_range_serde;
    use crate::range_contract::{RangeContract, check_range_contract};
    use tutti_units::{Db, FiniteDb};

    /// A threshold is a finite level; none clamps.
    #[test]
    fn a_threshold_is_a_finite_level() {
        let c = RangeContract {
            new: FiniteDb::new,
            get: FiniteDb::get,
            valid: &[-120.0, -20.0, 0.0, 6.0, f64::MAX, -f64::MAX],
            invalid: &[f64::NAN, f64::INFINITY, f64::NEG_INFINITY],
        };
        check_range_contract(&c);
        #[cfg(feature = "serde")]
        check_range_serde(&c);
        assert_eq!(FiniteDb::new(-20.0).unwrap().db(), Db::new(-20.0));
    }
}

mod amplitude_range {
    //! `Amplitude` keeps the range-checked contract, and its product stays in the range.

    #[cfg(feature = "serde")]
    use crate::range_contract::check_range_serde;
    use crate::range_contract::{RangeContract, check_range_contract};
    use tutti_units::{Amplitude, Db, Gain, Unit};

    /// An amplitude is within `0..=f64::MAX`: zero and the largest finite value build, a
    /// negative, NaN and the infinities are refused.
    #[test]
    fn an_amplitude_is_within_zero_and_f64_max() {
        let c = RangeContract {
            new: Amplitude::new,
            get: Amplitude::get,
            valid: &[0.0, f64::MIN_POSITIVE, 0.5, 1.0, 1e300, f64::MAX],
            invalid: &[
                -f64::MIN_POSITIVE,
                -1.0,
                f64::NEG_INFINITY,
                f64::INFINITY,
                f64::NAN,
            ],
        };
        check_range_contract(&c);
        #[cfg(feature = "serde")]
        check_range_serde(&c);
    }

    /// A product that overflows stops at `f64::MAX` rather than becoming infinite, in `*`, `*=`
    /// and `product`; and a zero factor still gives zero.
    #[test]
    fn a_product_saturates_at_f64_max() {
        let big = Amplitude::new(1e200).unwrap();
        assert_eq!(big * big, Amplitude::MAX);
        let mut acc = big;
        acc *= big;
        assert_eq!(acc, Amplitude::MAX);
        assert_eq!(
            [big, big, big].into_iter().product::<Amplitude>(),
            Amplitude::MAX
        );
        assert_eq!(Amplitude::MAX * Amplitude::SILENT, Amplitude::SILENT);
        assert_eq!(Amplitude::MAX * Amplitude::UNITY, Amplitude::MAX);
    }

    /// `from_raw` and `clamped` hold the range: a NaN reads silence.
    #[test]
    fn from_raw_saturates_and_a_nan_reads_silence() {
        assert_eq!(Amplitude::from_raw(-1.0), Amplitude::SILENT);
        assert_eq!(Amplitude::from_raw(f64::INFINITY), Amplitude::MAX);
        assert_eq!(Amplitude::from_raw(f64::NAN), Amplitude::SILENT);
    }

    /// A decibel level whose amplitude overflows clamps at `Amplitude::MAX`, and a NaN level is
    /// silence: `to_amplitude` never leaves the range. 6165 dB is the last whole level below
    /// `f64::MAX` (`20 * log10(f64::MAX)` is about 6165.1).
    #[test]
    fn a_decibel_level_past_the_range_clamps() {
        assert_eq!(Db::new(7000.0).to_amplitude(), Amplitude::MAX);
        assert_eq!(Db::new(f64::INFINITY).to_amplitude(), Amplitude::MAX);
        assert!(Db::new(6165.0).to_amplitude() < Amplitude::MAX);
        assert_eq!(Db::new(f64::NEG_INFINITY).to_amplitude(), Amplitude::SILENT);
        assert_eq!(Db::new(f64::NAN).to_amplitude(), Amplitude::SILENT);
        assert_eq!(
            Db::from_amplitude(Amplitude::SILENT).get(),
            f64::NEG_INFINITY
        );
        assert!((Db::from_amplitude(Amplitude::MAX).get() - 6165.1).abs() < 0.1);
    }

    /// A gain becomes an amplitude only where it is not negative, NaN or infinite, and its
    /// magnitude saturates.
    #[test]
    fn a_gain_converts_within_the_range() {
        assert_eq!(Gain::new(0.5).to_amplitude(), Amplitude::new(0.5));
        assert_eq!(Gain::new(-0.5).to_amplitude(), None);
        assert_eq!(Gain::new(f64::NAN).to_amplitude(), None);
        assert_eq!(Gain::new(f64::INFINITY).to_amplitude(), None);
        assert_eq!(Gain::new(-0.5).magnitude(), Amplitude::new(0.5).unwrap());
        assert_eq!(Gain::new(f64::NEG_INFINITY).magnitude(), Amplitude::MAX);
        assert_eq!(Gain::new(f64::NAN).magnitude(), Amplitude::SILENT);
    }
}

mod trait_impls {
    //! The trait impls a unit domain carries: `Sum`, the assign forms, `Neg`, `Product`, `Default`
    //! and a latency's `Display`. Each oracle is arithmetic, not another implementation.

    use tutti_units::{Amplitude, Db, Gain};

    /// Amplitudes in series multiply, as the decibels of the stages add: two -6 dB stages are a
    /// -12 dB stage.
    #[test]
    fn amplitudes_multiply_as_their_decibels_add() {
        let half_a = Db::new(-6.0).to_amplitude();
        let cascade = half_a * half_a;
        let figure = Db::new(-12.0).to_amplitude();
        assert!((cascade.get() - figure.get()).abs() < 1e-12);
        let mut acc = Amplitude::UNITY;
        acc *= half_a;
        acc *= half_a;
        assert_eq!(acc, cascade);
        assert_eq!([half_a, half_a].into_iter().product::<Amplitude>(), cascade);
        assert_eq!(
            core::iter::empty::<Amplitude>().product::<Amplitude>(),
            Amplitude::UNITY
        );
        assert_eq!(
            [Gain::new(-2.0), Gain::new(0.5)]
                .into_iter()
                .product::<Gain>(),
            Gain::new(-1.0)
        );
    }
}
