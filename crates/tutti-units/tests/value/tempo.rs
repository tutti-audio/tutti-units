//! The `tempo` domain's value tests: range contracts and trait impls, one module per concern.

mod beats_per_cycle_range {
    //! `BeatsPerCycle` keeps the range-checked contract: `new` refuses, `TryFrom` and serde
    //! agree with it.
    #![cfg(feature = "serde")]

    use crate::range_contract::{RangeContract, check_range_contract, check_range_serde};
    use tutti_units::{BeatsPerCycle, OutOfRange};

    /// A cycle's span is finite and above zero beats, so a beat divided by it is
    /// always a cycle position.
    #[test]
    fn a_span_is_finite_and_above_zero() {
        let c = RangeContract {
            new: BeatsPerCycle::new,
            get: BeatsPerCycle::get,
            valid: &[f64::MIN_POSITIVE, 0.25, 1.0, 4.0, 64.0, f64::MAX],
            invalid: &[0.0, -0.0, -4.0, f64::NEG_INFINITY, f64::INFINITY, f64::NAN],
        };
        check_range_contract(&c);
        check_range_serde(&c);
        assert_eq!(
            BeatsPerCycle::try_from(0.0),
            Err(OutOfRange::<BeatsPerCycle>(0.0))
        );
        assert!(OutOfRange::<BeatsPerCycle>(-2.0).to_string().contains("-2"));
    }
}

mod bpm_range {
    //! `Bpm` keeps the range-checked contract: `new` refuses, `TryFrom` and serde
    //! agree with it.
    #![cfg(feature = "serde")]

    use crate::range_contract::{RangeContract, check_range_contract, check_range_serde};
    use tutti_units::{Bpm, OutOfRange};

    /// A tempo is finite and at least the smallest normal `f64`, with no musical
    /// ceiling: a subnormal is refused.
    #[test]
    fn a_tempo_is_finite_and_at_least_the_smallest_normal_f64() {
        let c = RangeContract {
            new: Bpm::new,
            get: Bpm::get,
            valid: &[f64::MIN_POSITIVE, 0.014, 1.0, 120.0, 999.0, 6.0e7, f64::MAX],
            invalid: &[
                0.0,
                -0.0,
                f64::from_bits(1),
                -120.0,
                f64::NEG_INFINITY,
                f64::INFINITY,
                f64::NAN,
            ],
        };
        check_range_contract(&c);
        check_range_serde(&c);
        assert_eq!(Bpm::try_from(0.0), Err(OutOfRange::<Bpm>(0.0)));
        assert!(OutOfRange::<Bpm>(-5.0).to_string().contains("-5"));
    }

    /// The default is in range.
    #[test]
    fn the_default_is_120() {
        assert_eq!(Bpm::default(), Bpm::new(120.0).unwrap());
    }
}

mod frames_per_beat_range {
    //! `FramesPerBeat` keeps the range-checked contract: `new` refuses, `TryFrom`
    //! agrees with it.

    use crate::range_contract::{RangeContract, check_range_contract};
    use tutti_units::{FramesPerBeat, OutOfRange};

    /// A beat spans a finite count of frames above zero, so a beat span times it
    /// is always a finite count of frames.
    #[test]
    fn a_count_of_frames_per_beat_is_finite_and_above_zero() {
        let c = RangeContract {
            new: FramesPerBeat::new,
            get: FramesPerBeat::get,
            valid: &[f64::MIN_POSITIVE, 1.0, 24_000.0, f64::MAX],
            invalid: &[
                0.0,
                -0.0,
                -24_000.0,
                f64::NEG_INFINITY,
                f64::INFINITY,
                f64::NAN,
            ],
        };
        check_range_contract(&c);
        #[cfg(feature = "serde")]
        crate::range_contract::check_range_serde(&c);
        assert_eq!(
            FramesPerBeat::try_from(0.0),
            Err(OutOfRange::<FramesPerBeat>(0.0))
        );
    }
}

mod playback_rate_range {
    //! `PlaybackRate` keeps the range-checked contract: `new` refuses, `TryFrom` and serde agree with it,
    //! and `Unit::from_raw` saturates.

    #[cfg(feature = "serde")]
    use crate::range_contract::check_range_serde;
    use crate::range_contract::{RangeContract, check_range_contract};
    use tutti_units::{OutOfRange, PlaybackRate, Unit};

    /// A rate is within `0.25..=4.0`, both ends included; NaN, the infinities, zero and negatives are refused.
    #[test]
    fn a_rate_is_within_a_quarter_and_four() {
        let c = RangeContract {
            new: PlaybackRate::new,
            get: PlaybackRate::get,
            valid: &[0.25, 0.5, 1.0, 2.0, 4.0],
            invalid: &[
                0.2499,
                4.0001,
                0.0,
                -0.0,
                -1.0,
                f64::NEG_INFINITY,
                f64::INFINITY,
                f64::NAN,
            ],
        };
        check_range_contract(&c);
        #[cfg(feature = "serde")]
        check_range_serde(&c);
        assert_eq!(
            PlaybackRate::try_from(8.0),
            Err(OutOfRange::<PlaybackRate>(8.0))
        );
        assert!(OutOfRange::<PlaybackRate>(8.0).to_string().contains("8"));
        assert!(
            OutOfRange::<PlaybackRate>(8.0)
                .to_string()
                .contains("0.25..=4"),
            "{}",
            OutOfRange::<PlaybackRate>(8.0)
        );
    }

    /// `from_raw` holds the range whatever it is handed: a value past an end lands on that end,
    /// an infinity on its nearer end, and a NaN reads the neutral.
    #[test]
    fn from_raw_saturates_and_a_nan_reads_the_neutral() {
        assert_eq!(PlaybackRate::from_raw(8.0), PlaybackRate::MAX);
        assert_eq!(PlaybackRate::from_raw(10.0).get(), 4.0);
        assert_eq!(PlaybackRate::from_raw(0.1), PlaybackRate::MIN);
        assert_eq!(PlaybackRate::from_raw(1e300), PlaybackRate::MAX);
        assert_eq!(PlaybackRate::from_raw(f64::NAN).get(), 1.0);
        assert_eq!(PlaybackRate::from_raw(f64::INFINITY), PlaybackRate::MAX);
        assert_eq!(PlaybackRate::from_raw(f64::NEG_INFINITY), PlaybackRate::MIN);
        assert_eq!(PlaybackRate::from_raw(f64::NAN), PlaybackRate::NEUTRAL);
        assert_eq!(PlaybackRate::clamped(f64::NAN), PlaybackRate::NEUTRAL);
        assert_eq!(PlaybackRate::from_raw(2.0).get(), 2.0);
    }

    /// The default is the neutral, and it is a valid value.
    #[test]
    fn the_default_is_the_valid_neutral() {
        assert_eq!(PlaybackRate::default(), PlaybackRate::NEUTRAL);
        assert_eq!(PlaybackRate::new(1.0), Some(PlaybackRate::default()));
        assert_eq!(PlaybackRate::UNITY, PlaybackRate::NEUTRAL);
        assert_eq!(PlaybackRate::default().get(), 1.0);
    }
}

mod stretch_factor_range {
    //! `StretchFactor` keeps the range-checked contract: `new` refuses, `TryFrom` and serde agree with it,
    //! and `Unit::from_raw` saturates.

    #[cfg(feature = "serde")]
    use crate::range_contract::check_range_serde;
    use crate::range_contract::{RangeContract, check_range_contract};
    use tutti_units::{OutOfRange, StretchFactor, Unit};

    /// A stretch is within `0.25..=4.0`, both ends included; NaN, the infinities, zero and negatives are refused.
    #[test]
    fn a_stretch_is_within_a_quarter_and_four() {
        let c = RangeContract {
            new: StretchFactor::new,
            get: StretchFactor::get,
            valid: &[0.25, 0.5, 1.0, 2.0, 4.0],
            invalid: &[
                0.2499,
                4.0001,
                0.0,
                -0.0,
                -1.0,
                f64::NEG_INFINITY,
                f64::INFINITY,
                f64::NAN,
            ],
        };
        check_range_contract(&c);
        #[cfg(feature = "serde")]
        check_range_serde(&c);
        assert_eq!(
            StretchFactor::try_from(8.0),
            Err(OutOfRange::<StretchFactor>(8.0))
        );
        assert!(OutOfRange::<StretchFactor>(8.0).to_string().contains("8"));
        assert!(
            OutOfRange::<StretchFactor>(8.0)
                .to_string()
                .contains("0.25..=4"),
            "{}",
            OutOfRange::<StretchFactor>(8.0)
        );
    }

    /// `from_raw` holds the range whatever it is handed: a value past an end lands on that end,
    /// an infinity on its nearer end, and a NaN reads the neutral.
    #[test]
    fn from_raw_saturates_and_a_nan_reads_the_neutral() {
        assert_eq!(StretchFactor::from_raw(8.0), StretchFactor::MAX);
        assert_eq!(StretchFactor::from_raw(10.0).get(), 4.0);
        assert_eq!(StretchFactor::from_raw(0.1), StretchFactor::MIN);
        assert_eq!(StretchFactor::from_raw(1e300), StretchFactor::MAX);
        assert_eq!(StretchFactor::from_raw(f64::NAN).get(), 1.0);
        assert_eq!(StretchFactor::from_raw(f64::INFINITY), StretchFactor::MAX);
        assert_eq!(
            StretchFactor::from_raw(f64::NEG_INFINITY),
            StretchFactor::MIN
        );
        assert_eq!(StretchFactor::from_raw(f64::NAN), StretchFactor::NEUTRAL);
        assert_eq!(StretchFactor::clamped(f64::NAN), StretchFactor::NEUTRAL);
        assert_eq!(StretchFactor::from_raw(2.0).get(), 2.0);
    }

    /// The default is the neutral, and it is a valid value.
    #[test]
    fn the_default_is_the_valid_neutral() {
        assert_eq!(StretchFactor::default(), StretchFactor::NEUTRAL);
        assert_eq!(StretchFactor::new(1.0), Some(StretchFactor::default()));
        assert_eq!(StretchFactor::UNITY, StretchFactor::NEUTRAL);
        assert_eq!(StretchFactor::default().get(), 1.0);
    }
}

mod serde_values {
    //! The composite values a document holds read back through their checks.
    #![cfg(feature = "serde")]

    use tutti_units::FramesPerBeat;

    /// Frames per beat reads back through its range, as the bare number.
    #[test]
    fn frames_per_beat_is_its_bare_number() {
        let fpb = FramesPerBeat::new(24_000.0).unwrap();
        assert_eq!(serde_json::to_string(&fpb).unwrap(), "24000.0");
        assert!(serde_json::from_str::<FramesPerBeat>("0.0").is_err());
    }
}
