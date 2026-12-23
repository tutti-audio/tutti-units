//! The `clock` domain's value tests: range contracts and trait impls, one module per concern.

mod serde_values {
    //! The composite values a document holds read back through their checks.
    #![cfg(feature = "serde")]

    use tutti_units::{Azimuth, Direction, Elevation, ReadPosition};

    /// A direction and a read position keep their fields.
    #[test]
    fn direction_and_read_position_round_trip() {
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

mod wide_counts {
    //! A 64-bit count of frames as a length.

    use tutti_units::Samples;

    /// The count is kept where a `usize` holds it and is the largest length where it does not,
    /// which `usize::try_from` states independently on either width.
    #[test]
    fn a_wide_count_saturates_at_the_largest_length() {
        for frames in [
            0,
            1,
            u64::from(u32::MAX),
            u64::from(u32::MAX) + 1,
            u64::MAX - 1,
            u64::MAX,
        ] {
            let expected = usize::try_from(frames).unwrap_or(usize::MAX);
            assert_eq!(Samples::saturating_from(frames), Samples::new(expected));
        }
    }
}
