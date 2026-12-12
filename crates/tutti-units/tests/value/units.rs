//! The `units` domain's value tests: range contracts and trait impls, one module per concern.

mod trait_impls {
    //! The trait impls a unit domain carries: `Sum`, the assign forms, `Neg`, `Product`, `Default`
    //! and a latency's `Display`. Each oracle is arithmetic, not another implementation.

    use tutti_units::{
        ArcDegrees, Cents, Db, Gain, Hz, Metres, Radians, SampleSpan, Seconds, Semitones,
        TimecodeFrames,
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
        assert_eq!(Semitones::default().get(), 0.0);
        assert_eq!(Radians::default().get(), 0.0);
        assert_eq!(TimecodeFrames::default(), TimecodeFrames::ZERO);
    }
}
