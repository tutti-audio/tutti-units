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

mod octaves {
    //! An octave is 12 semitones, 1200 cents and a doubling of the frequency.

    use tutti_units::{Cents, FrequencyRatio, Octaves, Semitones};

    #[test]
    fn an_octave_is_twelve_semitones_and_a_doubling() {
        let width = Octaves::new(1.5);
        assert_eq!(width.to_semitones(), Semitones::new(18.0));
        assert_eq!(width.to_cents(), Cents::new(1800.0));
        assert_eq!(Semitones::new(18.0).to_octaves(), width);
        assert_eq!(Cents::new(1800.0).to_octaves(), width);
        assert_eq!(Octaves::new(-2.0).to_pitch_ratio(), 0.25);
        let eight = FrequencyRatio::new(8.0).unwrap();
        assert_eq!(Octaves::from_pitch_ratio(eight), Octaves::new(3.0));
    }
}
