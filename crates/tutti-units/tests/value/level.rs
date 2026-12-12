//! The `level` domain's value tests: range contracts and trait impls, one module per concern.

mod trait_impls {
    //! The trait impls a unit domain carries: `Sum`, the assign forms, `Neg`, `Product`, `Default`
    //! and a latency's `Display`. Each oracle is arithmetic, not another implementation.

    use tutti_units::{Amplitude, Db, Gain};

    /// Amplitudes in series multiply, as the decibels of the stages add: two -6 dB stages are a
    /// -12 dB stage.
    #[test]
    fn amplitudes_multiply_as_their_decibels_add() {
        let half_a = Db::new(-6.0).to_amplitude();
        let cascade = half_a * half_a;
        let figure = Db::new(-12.0).to_amplitude();
        assert!((cascade.get() - figure.get()).abs() < 1e-12);
        let mut acc = Amplitude::UNITY;
        acc *= half_a;
        acc *= half_a;
        assert_eq!(acc, cascade);
        assert_eq!([half_a, half_a].into_iter().product::<Amplitude>(), cascade);
        assert_eq!(
            core::iter::empty::<Amplitude>().product::<Amplitude>(),
            Amplitude::UNITY
        );
        assert_eq!(
            [Gain::new(-2.0), Gain::new(0.5)]
                .into_iter()
                .product::<Gain>(),
            Gain::new(-1.0)
        );
    }
}
