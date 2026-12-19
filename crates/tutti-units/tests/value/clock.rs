//! The `clock` domain's value tests: range contracts and trait impls, one module per concern.

mod serde_values {
    //! The composite values a document holds read back through their checks.
    #![cfg(feature = "serde")]

    use tutti_units::{Azimuth, Direction, Elevation, Frame, Moment, ReadPosition, SampleRate};

    /// A frame and its rate, a direction and a read position keep their fields.
    #[test]
    fn moment_direction_and_read_position_round_trip() {
        let moment = Moment::new(Frame::new(48_000), SampleRate::HZ_48000);
        let json = serde_json::to_string(&moment).unwrap();
        assert_eq!(serde_json::from_str::<Moment>(&json).unwrap(), moment);
        assert!(serde_json::from_str::<Moment>(r#"{"frame":1,"rate":0.0}"#).is_err());

        let direction = Direction::new(Azimuth::new(30.0), Elevation::new(-10.0).unwrap());
        let json = serde_json::to_string(&direction).unwrap();
        assert_eq!(serde_json::from_str::<Direction>(&json).unwrap(), direction);
        assert!(serde_json::from_str::<Direction>(r#"{"azimuth":0.0,"elevation":95.0}"#).is_err());

        let position = ReadPosition::new(5 << 32);
        assert_eq!(
            serde_json::to_string(&position).unwrap(),
            (5u64 << 32).to_string()
        );
        let json = serde_json::to_string(&position).unwrap();
        assert_eq!(
            serde_json::from_str::<ReadPosition>(&json).unwrap(),
            position
        );
    }
}

mod trait_impls {
    //! The trait impls a unit domain carries: `Sum`, the assign forms, `Neg`, `Product`, `Default`
    //! and a latency's `Display`. Each oracle is arithmetic, not another implementation.

    use tutti_units::Samples;

    /// The assign forms of a count's `*`, `/` and `%` are those operators in place.
    #[test]
    fn samples_scale_divide_and_remainder_in_place() {
        let mut n = Samples::new(10);
        n *= 3;
        assert_eq!(n, Samples::new(30));
        n /= 4;
        assert_eq!(n, Samples::new(7));
        n %= Samples::new(4);
        assert_eq!(n, Samples::new(3));
        let mut big = Samples::new(usize::MAX);
        big *= 2;
        assert_eq!(
            big,
            Samples::new(usize::MAX),
            "a product saturates as `*` does"
        );
    }
}

mod zeroed {
    //! Memory of zeros reads as the zero value.

    use tutti_units::{Frame, Samples};

    #[test]
    fn zeroed_memory_is_the_zero_span_and_the_first_frame() {
        assert_eq!(<Samples as bytemuck::Zeroable>::zeroed(), Samples::ZERO);
        assert_eq!(<Frame as bytemuck::Zeroable>::zeroed(), Frame::ZERO);
    }
}
