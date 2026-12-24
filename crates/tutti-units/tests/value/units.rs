//! The `units` domain's value tests: range contracts and trait impls, one module per concern.

mod trait_impls {
    //! The trait impls a unit domain carries: `Sum`, the assign forms, `Neg`, `Product`, `Default`
    //! and a latency's `Display`. Each oracle is arithmetic, not another implementation.

    use tutti_units::{
        ArcDegrees, Beat, BeatDuration, Cents, Db, Gain, Hz, Metres, Octaves, Radians, SampleSpan,
        Seconds, Semitones, TimecodeFrames,
    };

    /// A sum of several is their total, and a sum of none is zero.
    #[test]
    fn additive_units_sum_from_zero() {
        let times = [Seconds::new(0.25), Seconds::new(0.5), Seconds::new(1.0)];
        assert_eq!(times.into_iter().sum::<Seconds>(), Seconds::new(1.75));
        assert_eq!(
            core::iter::empty::<Seconds>().sum::<Seconds>(),
            Seconds::ZERO
        );
        assert_eq!(
            [Db::new(-6.0), Db::new(-3.0)].into_iter().sum::<Db>(),
            Db::new(-9.0)
        );
        assert_eq!(
            [Hz::new(100.0), Hz::new(20.0)].into_iter().sum::<Hz>(),
            Hz::new(120.0)
        );
        assert_eq!(
            [Cents::new(100.0), Cents::new(50.0)]
                .into_iter()
                .sum::<Cents>(),
            Cents::new(150.0)
        );
        assert_eq!(
            [Semitones::new(7.0), Semitones::new(5.0)]
                .into_iter()
                .sum::<Semitones>(),
            Semitones::new(12.0)
        );
        assert_eq!(
            [Gain::new(0.5), Gain::new(-0.25)].into_iter().sum::<Gain>(),
            Gain::new(0.25)
        );
        assert_eq!(
            [TimecodeFrames::new(24.0), TimecodeFrames::new(6.0)]
                .into_iter()
                .sum::<TimecodeFrames>(),
            TimecodeFrames::new(30.0)
        );
        assert_eq!(
            [ArcDegrees::new(90.0), ArcDegrees::new(45.0)]
                .into_iter()
                .sum::<ArcDegrees>(),
            ArcDegrees::new(135.0)
        );
        assert_eq!(
            [Radians::new(1.0), Radians::new(2.0)]
                .into_iter()
                .sum::<Radians>(),
            Radians::new(3.0)
        );
        assert_eq!(
            [
                SampleSpan::new(10.5).unwrap(),
                SampleSpan::new(0.5).unwrap()
            ]
            .into_iter()
            .sum::<SampleSpan>(),
            SampleSpan::new(11.0).unwrap()
        );
        assert_eq!(
            [Metres::new(2.0).unwrap(), Metres::new(3.0).unwrap()]
                .into_iter()
                .sum::<Metres>(),
            Metres::new(5.0).unwrap()
        );
    }

    /// `Default` is the resting zero of the types that list it, and a unit whose zero is outside its
    /// range or a trap has none (the omissions are `compile_fail` examples on `Unit`).
    #[test]
    fn default_is_the_resting_zero_where_a_unit_has_one() {
        assert_eq!(Db::default(), Db::UNITY);
        assert_eq!(Seconds::default(), Seconds::ZERO);
        assert_eq!(Cents::default().get(), 0.0);
        assert_eq!(Octaves::default().get(), 0.0);
        assert_eq!(Semitones::default().get(), 0.0);
        assert_eq!(Radians::default().get(), 0.0);
        assert_eq!(TimecodeFrames::default(), TimecodeFrames::ZERO);
        assert_eq!(BeatDuration::default(), BeatDuration::ZERO);
        assert_eq!(Beat::default(), Beat::ZERO);
        assert_eq!(Radians::ZERO.get(), 0.0);
    }
}

mod unit_raw {
    //! `Unit::from_raw_checked` and `Unit::CIRCULAR`: how a write is judged and which unit is a
    //! position on a circle.

    use tutti_units::{Azimuth, Db, Hz, Mix, Normalized, Pan, Unit};

    /// A range-checked unit judges a write by its `new`: a value inside the range is kept, the
    /// ends are in, and a value outside it, a NaN or an infinity is refused.
    #[test]
    fn a_ranged_unit_judges_a_write_by_its_range() {
        assert_eq!(Normalized::from_raw_checked(0.25), Normalized::new(0.25));
        assert_eq!(Normalized::from_raw_checked(1.0), Some(Normalized::MAX));
        assert_eq!(Pan::from_raw_checked(-1.0), Some(Pan::MIN));
        for bad in [1.01, -0.01, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(Normalized::from_raw_checked(bad), None, "{bad}");
        }
        assert_eq!(Mix::from_raw_checked(1.5), None);
    }

    /// A plain unit accepts every finite number, however large, and refuses NaN and infinities.
    #[test]
    fn a_plain_unit_judges_a_write_by_being_finite() {
        assert_eq!(Hz::from_raw_checked(-5.0), Some(Hz::new(-5.0)));
        assert_eq!(Db::from_raw_checked(f64::MAX), Some(Db::new(f64::MAX)));
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(Hz::from_raw_checked(bad), None, "{bad}");
            assert_eq!(Azimuth::from_raw_checked(bad), None, "{bad}");
        }
        assert_eq!(Azimuth::from_raw_checked(540.0), Some(Azimuth::new(540.0)));
    }

    /// Only a bearing is a position on a circle.
    #[test]
    fn only_azimuth_is_circular() {
        fn circular<U: Unit>() -> bool {
            U::CIRCULAR
        }
        assert!(circular::<Azimuth>());
        assert!(!circular::<Hz>() && !circular::<Db>());
        assert!(!circular::<Normalized>() && !circular::<Pan>());
    }
}
