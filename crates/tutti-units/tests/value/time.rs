//! The `time` domain's value tests: range contracts and trait impls, one module per concern.

mod trait_impls {
    //! The trait impls a unit domain carries: `Sum`, the assign forms, `Neg`, `Product`, `Default`
    //! and a latency's `Display`. Each oracle is arithmetic, not another implementation.

    use tutti_units::{Hz, Seconds};

    /// A time before zero and a frequency below it are the other sign of their quantity.
    #[test]
    fn seconds_and_hz_negate() {
        assert_eq!(-Seconds::new(1.5), Seconds::new(-1.5));
        assert_eq!(-Hz::new(440.0), Hz::new(-440.0));
        assert_eq!(-(-Seconds::new(2.0)), Seconds::new(2.0));
    }
}
