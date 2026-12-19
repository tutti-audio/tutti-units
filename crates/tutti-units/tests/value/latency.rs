//! The `latency` domain's value tests: range contracts and trait impls, one module per concern.

mod bounded_latency {
    //! `Latency` keeps the range-checked contract and the serde form of its range.
    #![cfg(feature = "serde")]

    use crate::range_contract::{RangeContract, check_range_contract, check_range_serde};
    use tutti_units::{Latency, Samples};

    /// A latency is at most `2^32 - 1` frames; none clamps.
    #[test]
    fn a_latency_is_at_most_two_to_the_32_less_one_frames() {
        let c = RangeContract {
            new: Latency::new,
            get: Latency::get,
            valid: &[
                Samples::ZERO,
                Samples::new(1),
                Samples::new(48_000),
                Samples::new(u32::MAX as usize),
            ],
            invalid: &[
                Samples::new(u32::MAX as usize + 1),
                Samples::new(usize::MAX),
            ],
        };
        check_range_contract(&c);
        check_range_serde(&c);
    }
}

mod trait_impls {
    //! The trait impls a latency carries: `Default` and `Display`. Each oracle is arithmetic, not
    //! another implementation.

    use tutti_units::{Latency, Samples};

    /// A latency starts at zero and prints as the bare frame count the other units print.
    #[test]
    fn latency_defaults_to_zero_and_prints_its_count() {
        assert_eq!(Latency::default(), Latency::ZERO);
        assert_eq!(Latency::new(Samples::new(128)).unwrap().to_string(), "128");
    }
}
