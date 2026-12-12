//! The `latency` domain's value tests: range contracts and trait impls, one module per concern.

mod trait_impls {
    //! The trait impls a unit domain carries: `Sum`, the assign forms, `Neg`, `Product`, `Default`
    //! and a latency's `Display`. Each oracle is arithmetic, not another implementation.

    use tutti_units::{Latency, Samples};

    /// A latency adds in place and sums as the saturating `Samples` do, and prints as the bare frame
    /// count the other units print.
    #[test]
    fn latency_adds_in_place_sums_and_prints_its_count() {
        let mut total = Latency::new(Samples::new(64));
        total += Latency::new(Samples::new(128));
        assert_eq!(total, Latency::new(Samples::new(192)));
        assert_eq!(
            [Latency::new(Samples::new(1)), Latency::new(Samples::new(2))]
                .into_iter()
                .sum::<Latency>(),
            Latency::new(Samples::new(3))
        );
        assert_eq!(
            [
                Latency::new(Samples::new(usize::MAX)),
                Latency::new(Samples::new(1))
            ]
            .into_iter()
            .sum::<Latency>(),
            Latency::new(Samples::new(usize::MAX))
        );
        assert_eq!(Latency::new(Samples::new(128)).to_string(), "128");
    }
}
