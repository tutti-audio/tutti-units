//! The `effects` domain's value tests: range contracts and trait impls, one module per concern.

mod q_range {
    //! `Q` keeps the range-checked contract: `new`, `TryFrom` and serde agree, and
    //! `Unit::from_raw` saturates.

    #[cfg(feature = "serde")]
    use crate::range_contract::check_range_serde;
    use crate::range_contract::{RangeContract, check_range_contract};
    use tutti_units::{Q, Unit};

    /// A Q is finite and above zero: zero, a negative, NaN and the infinities are refused.
    #[test]
    fn a_q_is_finite_and_above_zero() {
        let c = RangeContract {
            new: Q::new,
            get: Q::get,
            valid: &[f64::MIN_POSITIVE, 0.5, 0.707, 12.0, f64::MAX],
            invalid: &[
                0.0,
                -0.0,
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

    /// `from_raw` and `clamped` hold the range: the ends saturate and a NaN reads the smallest Q.
    #[test]
    fn from_raw_saturates_and_a_nan_reads_the_smallest_q() {
        for clamp in [Q::from_raw, Q::clamped] {
            assert_eq!(clamp(0.0).get(), f64::MIN_POSITIVE);
            assert_eq!(clamp(-3.0).get(), f64::MIN_POSITIVE);
            assert_eq!(clamp(f64::NEG_INFINITY).get(), f64::MIN_POSITIVE);
            assert_eq!(clamp(f64::INFINITY).get(), f64::MAX);
            assert_eq!(clamp(f64::NAN), Q::MIN);
            assert_eq!(Q::MIN.get(), f64::MIN_POSITIVE);
            assert_eq!(Q::MAX.get(), f64::MAX);
            assert_eq!(clamp(4.0).get(), 4.0);
        }
        assert_eq!(Q::from_raw_checked(0.0), None);
        assert_eq!(Q::from_raw_checked(4.0), Q::new(4.0));
    }

    /// `min`, `max` and `clamp` stay in the type and in the range.
    #[test]
    fn min_max_and_clamp_stay_in_the_type() {
        let (low, high) = (Q::new(0.5).unwrap(), Q::new(8.0).unwrap());
        assert_eq!(low.min(high), low);
        assert_eq!(low.max(high), high);
        assert_eq!(Q::BUTTERWORTH.clamp(low, high), Q::BUTTERWORTH);
        assert_eq!(Q::new(20.0).unwrap().clamp(low, high), high);
    }
}

mod modulation_index_range {
    //! `ModulationIndex` keeps the range-checked contract: `new` refuses, `TryFrom` and serde agree with it,
    //! and `Unit::from_raw` saturates.

    #[cfg(feature = "serde")]
    use crate::range_contract::check_range_serde;
    use crate::range_contract::{RangeContract, check_range_contract};
    use tutti_units::{ModulationIndex, OutOfRange, Unit};

    /// A modulation index is within `0..=f64::MAX`: zero is an index, a negative is not.
    #[test]
    fn a_modulation_index_is_within_zero_and_f64_max() {
        let c = RangeContract {
            new: ModulationIndex::new,
            get: ModulationIndex::get,
            valid: &[0.0, f64::MIN_POSITIVE, 0.5, 8.0, f64::MAX],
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
        assert_eq!(
            ModulationIndex::try_from(-5.0),
            Err(OutOfRange::<ModulationIndex>(-5.0))
        );
        assert!(
            OutOfRange::<ModulationIndex>(-5.0)
                .to_string()
                .contains("-5")
        );
        assert!(
            OutOfRange::<ModulationIndex>(-5.0)
                .to_string()
                .contains("0..=f64::MAX"),
            "{}",
            OutOfRange::<ModulationIndex>(-5.0)
        );
    }

    /// `from_raw` holds the range whatever it is handed: a value past an end lands on that end,
    /// an infinity on its nearer end, and a NaN reads the neutral.
    #[test]
    fn from_raw_saturates_and_a_nan_reads_the_neutral() {
        assert_eq!(ModulationIndex::from_raw(-1.0), ModulationIndex::MIN);
        assert_eq!(ModulationIndex::from_raw(-1e300), ModulationIndex::NEUTRAL);
        assert_eq!(ModulationIndex::from_raw(f64::MAX), ModulationIndex::MAX);
        assert_eq!(
            ModulationIndex::from_raw(f64::INFINITY),
            ModulationIndex::MAX
        );
        assert_eq!(
            ModulationIndex::from_raw(f64::NEG_INFINITY),
            ModulationIndex::MIN
        );
        assert_eq!(
            ModulationIndex::from_raw(f64::NAN),
            ModulationIndex::NEUTRAL
        );
        assert_eq!(ModulationIndex::clamped(f64::NAN), ModulationIndex::NEUTRAL);
        assert_eq!(ModulationIndex::from_raw(1.25).get(), 1.25);
    }

    /// The default is the neutral, and it is a valid value.
    #[test]
    fn the_default_is_the_valid_neutral() {
        assert_eq!(ModulationIndex::default(), ModulationIndex::NEUTRAL);
        assert_eq!(ModulationIndex::new(0.0), Some(ModulationIndex::default()));
        assert_eq!(ModulationIndex::NEUTRAL, ModulationIndex::NEUTRAL);
    }

    /// A negative zero is accepted and stored as positive zero, so no value reads its sign.
    #[test]
    fn negative_zero_is_stored_as_positive_zero() {
        let zeros = [
            ModulationIndex::new(-0.0).unwrap(),
            ModulationIndex::from_raw(-0.0),
            ModulationIndex::clamped(-0.0),
        ];
        for value in zeros {
            assert!(value.get().is_sign_positive(), "{value}");
            assert_eq!(value, ModulationIndex::NEUTRAL);
        }
    }
}

mod compression_ratio_range {
    //! `CompressionRatio` keeps the range-checked contract: finite, at least 1.0; a limiter is
    //! `Option<CompressionRatio>`, never an infinity.

    #[cfg(feature = "serde")]
    use crate::range_contract::check_range_serde;
    use crate::range_contract::{RangeContract, check_range_contract};
    use tutti_units::CompressionRatio;

    /// A ratio is finite and from 1.0 up; NaN, infinities and values below 1.0 are refused.
    #[test]
    fn a_ratio_is_finite_and_at_least_one() {
        let c = RangeContract {
            new: CompressionRatio::new,
            get: CompressionRatio::get,
            valid: &[1.0, 4.0, 20.0, f64::MAX],
            invalid: &[
                0.9999999,
                0.0,
                -4.0,
                f64::NEG_INFINITY,
                f64::INFINITY,
                f64::NAN,
            ],
        };
        check_range_contract(&c);
        #[cfg(feature = "serde")]
        check_range_serde(&c);
    }

    /// `clamped` lands on the nearest finite value in range, and NaN reads 1.0.
    #[test]
    fn clamped_is_finite_and_a_nan_reads_unity() {
        assert_eq!(CompressionRatio::clamped(f64::NAN), CompressionRatio::UNITY);
        assert_eq!(CompressionRatio::clamped(0.5), CompressionRatio::UNITY);
        assert_eq!(
            CompressionRatio::clamped(f64::NEG_INFINITY),
            CompressionRatio::UNITY
        );
        assert_eq!(CompressionRatio::clamped(f64::INFINITY).get(), f64::MAX);
        assert_eq!(CompressionRatio::clamped(4.0).get(), 4.0);
        assert_eq!(CompressionRatio::default(), CompressionRatio::UNITY);
    }
}

mod hold_factor_range {
    //! `HoldFactor` keeps the range-checked contract: `new` refuses, `TryFrom` and serde agree
    //! with it, and `Unit::from_raw` saturates.

    #[cfg(feature = "serde")]
    use crate::range_contract::check_range_serde;
    use crate::range_contract::{RangeContract, check_range_contract};
    use tutti_units::{HoldFactor, OutOfRange, Unit};

    /// A hold factor is finite and within `1.0..=4294967295.0`, both ends included.
    #[test]
    fn a_hold_factor_is_finite_and_within_its_range() {
        let c = RangeContract {
            new: HoldFactor::new,
            get: HoldFactor::get,
            valid: &[1.0, 2.6, 91.0, 4294967295.0],
            invalid: &[
                0.9999999,
                4294967295.5,
                0.0,
                -4.0,
                f64::NEG_INFINITY,
                f64::INFINITY,
                f64::NAN,
            ],
        };
        check_range_contract(&c);
        #[cfg(feature = "serde")]
        check_range_serde(&c);
        assert_eq!(
            HoldFactor::try_from(-4.0),
            Err(OutOfRange::<HoldFactor>(-4.0))
        );
    }

    /// `from_raw` holds the range whatever it is handed: a value past an end lands on that end,
    /// an infinity on its nearer end, and a NaN reads the neutral.
    #[test]
    fn from_raw_saturates_and_a_nan_reads_the_neutral() {
        assert_eq!(HoldFactor::from_raw(1.0).get(), 1.0);
        assert_eq!(HoldFactor::from_raw(4294967295.0).get(), 4294967295.0);
        assert_eq!(HoldFactor::from_raw(f64::INFINITY), HoldFactor::MAX);
        assert_eq!(HoldFactor::from_raw(f64::NEG_INFINITY), HoldFactor::MIN);
        assert_eq!(HoldFactor::from_raw(f64::MAX), HoldFactor::MAX);
        assert_eq!(HoldFactor::from_raw(f64::NAN).get(), 1.0);
    }

    /// The default is the neutral, and it is a valid value.
    #[test]
    fn the_default_is_the_valid_neutral() {
        assert_eq!(HoldFactor::default().get(), 1.0);
        assert_eq!(HoldFactor::new(1.0), Some(HoldFactor::default()));
    }

    /// The type orders by its raw.
    #[test]
    fn the_ends_order() {
        assert!(HoldFactor::MIN < HoldFactor::MAX);
        assert_eq!(HoldFactor::MIN.min(HoldFactor::MAX), HoldFactor::MIN);
    }

    /// `+inf` saturates at `MAX`, the longest count of frames, which the hold stage reads as
    /// `u32::MAX` frames.
    #[test]
    fn infinity_is_the_longest_hold() {
        assert_eq!(HoldFactor::from_raw(f64::INFINITY), HoldFactor::MAX);
        assert_eq!(HoldFactor::MAX.get(), f64::from(u32::MAX));
        assert_eq!(HoldFactor::new(f64::INFINITY), None);
    }
}

mod bit_depth_range {
    //! `BitDepth` keeps the range-checked contract: `new` refuses, `TryFrom` and serde agree
    //! with it, and `Unit::from_raw` saturates.

    #[cfg(feature = "serde")]
    use crate::range_contract::check_range_serde;
    use crate::range_contract::{RangeContract, check_range_contract};
    use tutti_units::{BitDepth, OutOfRange, Unit};

    /// A bit depth is finite and within `1.0..=32.0`, both ends included.
    #[test]
    fn a_bit_depth_is_finite_and_within_its_range() {
        let c = RangeContract {
            new: BitDepth::new,
            get: BitDepth::get,
            valid: &[1.0, 3.5, 8.0, 24.0, 32.0],
            invalid: &[
                0.9999999,
                32.0000001,
                0.0,
                64.0,
                f64::NEG_INFINITY,
                f64::INFINITY,
                f64::NAN,
            ],
        };
        check_range_contract(&c);
        #[cfg(feature = "serde")]
        check_range_serde(&c);
        assert_eq!(BitDepth::try_from(64.0), Err(OutOfRange::<BitDepth>(64.0)));
    }

    /// `from_raw` holds the range whatever it is handed: a value past an end lands on that end,
    /// an infinity on its nearer end, and a NaN reads the neutral.
    #[test]
    fn from_raw_saturates_and_a_nan_reads_the_neutral() {
        assert_eq!(BitDepth::from_raw(1.0).get(), 1.0);
        assert_eq!(BitDepth::from_raw(32.0).get(), 32.0);
        assert_eq!(BitDepth::from_raw(f64::INFINITY), BitDepth::MAX);
        assert_eq!(BitDepth::from_raw(f64::NEG_INFINITY), BitDepth::MIN);
        assert_eq!(BitDepth::from_raw(f64::MAX), BitDepth::MAX);
        assert_eq!(BitDepth::from_raw(f64::NAN).get(), 8.0);
    }

    /// The default is the neutral, and it is a valid value.
    #[test]
    fn the_default_is_the_valid_neutral() {
        assert_eq!(BitDepth::default().get(), 8.0);
        assert_eq!(BitDepth::new(8.0), Some(BitDepth::default()));
    }

    /// The type orders by its raw.
    #[test]
    fn the_ends_order() {
        assert!(BitDepth::MIN < BitDepth::MAX);
        assert_eq!(BitDepth::MIN.min(BitDepth::MAX), BitDepth::MIN);
    }
}

mod zero_to_one_range {
    //! `Resonance`, over `0.0..=1.0`, and `Feedback`, over `0.0..=0.99`, keep the range-checked contract: `new`
    //! refuses, `TryFrom` and serde agree with it, and `Unit::from_raw` saturates.

    #[cfg(feature = "serde")]
    use crate::range_contract::check_range_serde;
    use crate::range_contract::{RangeContract, check_range_contract};
    use tutti_units::{Feedback, OutOfRange, Resonance, Unit};

    /// A resonance is finite and within `0.0..=1.0`, the self-oscillation threshold included.
    #[test]
    fn a_resonance_is_finite_and_within_zero_to_one() {
        let c = RangeContract {
            new: Resonance::new,
            get: Resonance::get,
            valid: &[0.0, 0.3, 0.999_999, 1.0 - f64::EPSILON, 1.0],
            invalid: &[
                -0.0000001,
                1.0000001,
                4.0,
                f64::NEG_INFINITY,
                f64::INFINITY,
                f64::NAN,
            ],
        };
        check_range_contract(&c);
        #[cfg(feature = "serde")]
        check_range_serde(&c);
        assert_eq!(Resonance::try_from(1.5), Err(OutOfRange::<Resonance>(1.5)));
        assert_eq!(
            Resonance::try_from(-0.5),
            Err(OutOfRange::<Resonance>(-0.5))
        );
        assert_eq!(Resonance::new(1.0), Some(Resonance::SELF_OSCILLATION));
    }

    /// `from_raw` holds the range whatever it is handed: a value past an end lands on that end,
    /// an infinity on its nearer end, and a NaN reads none.
    #[test]
    fn a_resonance_from_raw_saturates_and_a_nan_reads_none() {
        assert_eq!(Resonance::from_raw(1.5), Resonance::SELF_OSCILLATION);
        assert_eq!(Resonance::from_raw(-1.0), Resonance::NEUTRAL);
        assert_eq!(
            Resonance::from_raw(f64::INFINITY),
            Resonance::SELF_OSCILLATION
        );
        assert_eq!(Resonance::from_raw(f64::NEG_INFINITY), Resonance::NEUTRAL);
        assert_eq!(Resonance::from_raw(f64::NAN), Resonance::NEUTRAL);
    }

    /// The default is none, and it is a valid value.
    #[test]
    fn a_resonance_default_is_the_valid_none() {
        assert_eq!(Resonance::default(), Resonance::NEUTRAL);
        assert_eq!(Resonance::new(0.0), Some(Resonance::default()));
    }

    /// A feedback coefficient is finite and within `0.0..=0.99`: the stability bound is valid, unity is not.
    #[test]
    fn a_feedback_is_finite_and_below_unity() {
        let c = RangeContract {
            new: Feedback::new,
            get: Feedback::get,
            valid: &[0.0, 0.3, 0.98, 0.99],
            invalid: &[
                -f64::MIN_POSITIVE,
                0.990_000_1,
                1.0,
                2.0,
                f64::NEG_INFINITY,
                f64::INFINITY,
                f64::NAN,
            ],
        };
        check_range_contract(&c);
        #[cfg(feature = "serde")]
        check_range_serde(&c);
        assert_eq!(Feedback::try_from(1.0), Err(OutOfRange::<Feedback>(1.0)));
        assert_eq!(Feedback::new(0.99), Some(Feedback::MAX_STABLE));
    }

    /// `from_raw` holds the range whatever it is handed: a value past an end lands on that end,
    /// an infinity on its nearer end, and a NaN reads none.
    #[test]
    fn from_raw_saturates_and_a_nan_reads_none() {
        assert_eq!(Feedback::from_raw(1.5), Feedback::MAX_STABLE);
        assert_eq!(Feedback::from_raw(-0.2), Feedback::NEUTRAL);
        assert_eq!(Feedback::from_raw(f64::INFINITY), Feedback::MAX_STABLE);
        assert_eq!(Feedback::from_raw(f64::NEG_INFINITY), Feedback::NEUTRAL);
        assert_eq!(Feedback::from_raw(f64::NAN), Feedback::NEUTRAL);
    }

    /// The default is none, and it is a valid value; the ceiling is below the unity at which a loop never decays.
    #[test]
    fn the_default_is_none_and_the_ceiling_decays() {
        assert_eq!(Feedback::default(), Feedback::NEUTRAL);
        assert_eq!(Feedback::new(0.0), Some(Feedback::default()));
        assert!(Feedback::MAX_STABLE.get() < 1.0);
    }
}

mod all_pass_decay_range {
    //! `AllPassCoefficient`, over `+-(1 - 2^-53)`, and `PerTripDecay`, over `0..=1 - 2^-53`, keep the
    //! range-checked contract and exclude one, where a pole sits on the unit circle or a loop never decays.

    #[cfg(feature = "serde")]
    use crate::range_contract::check_range_serde;
    use crate::range_contract::{RangeContract, check_range_contract};
    use tutti_units::{AllPassCoefficient, OutOfRange, PerTripDecay, Unit};

    const BELOW_ONE: f64 = 1.0 - f64::EPSILON / 2.0;

    /// An all-pass coefficient is finite and strictly inside `-1..1`, signed.
    #[test]
    fn an_all_pass_coefficient_is_finite_and_strictly_inside_unity() {
        let c = RangeContract {
            new: AllPassCoefficient::new,
            get: AllPassCoefficient::get,
            valid: &[-BELOW_ONE, -0.5, 0.0, 0.5, BELOW_ONE],
            invalid: &[
                -1.0,
                1.0,
                -1.000_000_1,
                1.000_000_1,
                f64::NEG_INFINITY,
                f64::INFINITY,
                f64::NAN,
            ],
        };
        check_range_contract(&c);
        #[cfg(feature = "serde")]
        check_range_serde(&c);
        assert_eq!(
            AllPassCoefficient::try_from(1.0),
            Err(OutOfRange::<AllPassCoefficient>(1.0))
        );
    }

    /// The ends are the largest doubles below one in magnitude, and `from_raw` saturates onto them.
    #[test]
    fn the_all_pass_ends_are_the_doubles_beside_unity_and_from_raw_saturates() {
        assert_eq!(AllPassCoefficient::MAX.get(), BELOW_ONE);
        assert_eq!(AllPassCoefficient::MIN.get(), -BELOW_ONE);
        assert_eq!(AllPassCoefficient::from_raw(1.0), AllPassCoefficient::MAX);
        assert_eq!(AllPassCoefficient::from_raw(-3.0), AllPassCoefficient::MIN);
        assert_eq!(
            AllPassCoefficient::from_raw(f64::INFINITY),
            AllPassCoefficient::MAX
        );
        assert_eq!(
            AllPassCoefficient::from_raw(f64::NEG_INFINITY),
            AllPassCoefficient::MIN
        );
        assert_eq!(
            AllPassCoefficient::from_raw(f64::NAN),
            AllPassCoefficient::NEUTRAL
        );
        assert_eq!(AllPassCoefficient::default(), AllPassCoefficient::NEUTRAL);
    }

    /// A per-trip decay is finite and within `0..=1 - 2^-53`; one is refused.
    #[test]
    fn a_per_trip_decay_is_finite_and_below_unity() {
        let c = RangeContract {
            new: PerTripDecay::new,
            get: PerTripDecay::get,
            valid: &[0.0, 0.5, 0.99, BELOW_ONE],
            invalid: &[
                -f64::MIN_POSITIVE,
                1.0,
                2.0,
                f64::NEG_INFINITY,
                f64::INFINITY,
                f64::NAN,
            ],
        };
        check_range_contract(&c);
        #[cfg(feature = "serde")]
        check_range_serde(&c);
        assert_eq!(
            PerTripDecay::try_from(1.0),
            Err(OutOfRange::<PerTripDecay>(1.0))
        );
    }

    /// The top is the largest double below one, the named ends are the range's ends, and `from_raw`
    /// saturates with a NaN reading the bottom.
    #[test]
    fn the_per_trip_decay_ends_are_named_and_from_raw_saturates() {
        assert_eq!(PerTripDecay::LONGEST.get(), BELOW_ONE);
        assert_eq!(PerTripDecay::SILENT.get(), 0.0);
        assert_eq!(PerTripDecay::from_raw(1.0), PerTripDecay::LONGEST);
        assert_eq!(PerTripDecay::from_raw(f64::INFINITY), PerTripDecay::LONGEST);
        assert_eq!(PerTripDecay::from_raw(-0.5), PerTripDecay::SILENT);
        assert_eq!(PerTripDecay::from_raw(f64::NAN), PerTripDecay::NEUTRAL);
        assert_eq!(PerTripDecay::default(), PerTripDecay::SILENT);
    }
}
