use super::*;

/// Cents of the ratio `over / under`, from the definition of the cent.
fn cents_of(over: f64, under: f64) -> f64 {
    1200.0 * libm::log2(over / under)
}

fn assert_near(left: Cents, right: f64) {
    assert!(
        (left.get() - right).abs() < 1e-9,
        "{} against {right}",
        left.get()
    );
}

fn octave() -> Cents {
    Cents::new(1200.0)
}

#[test]
fn twelve_equal_steps_are_a_hundred_cents_each() {
    let equal = Temperament::equal(12, octave()).unwrap();
    assert_eq!(equal.degrees().len(), 12);
    for degree in -30..=30 {
        assert_eq!(equal.cents(degree), Cents::new(100.0 * f64::from(degree)));
    }
}

#[test]
fn equal_steps_divide_a_period_that_is_no_octave() {
    // Bohlen-Pierce: thirteen equal steps of 3/1.
    let period = cents_of(3.0, 1.0);
    let steps = Temperament::equal(13, Cents::new(period)).unwrap();
    assert_eq!(steps.period(), Cents::new(period));
    assert_near(steps.cents(1), period / 13.0);
    assert_near(steps.cents(14), period * 14.0 / 13.0);
}

#[test]
fn just_intonation_holds_the_five_limit_ratios() {
    let just = Temperament::just();
    // Published figures: the fifth 701.955 cents, the major third 386.314.
    assert!((just.cents(7).get() - 701.955).abs() < 5e-4);
    assert!((just.cents(4).get() - 386.314).abs() < 5e-4);
    let ratios = [
        (1.0, 1.0),
        (16.0, 15.0),
        (9.0, 8.0),
        (6.0, 5.0),
        (5.0, 4.0),
        (4.0, 3.0),
        (45.0, 32.0),
        (3.0, 2.0),
        (8.0, 5.0),
        (5.0, 3.0),
        (9.0, 5.0),
        (15.0, 8.0),
        (2.0, 1.0),
    ];
    for (degree, (over, under)) in (0..).zip(ratios) {
        assert_near(just.cents(degree), cents_of(over, under));
    }
}

#[test]
fn pythagorean_fifths_are_pure_but_for_the_wolf() {
    let tuning = Temperament::pythagorean();
    let fifth = cents_of(3.0, 2.0);
    let comma = cents_of(531_441.0, 524_288.0);
    for root in 0..12 {
        let interval = tuning.cents(root + 7).get() - tuning.cents(root).get();
        // Degree 6 is F sharp over C: the fifth above it is the one that does not close.
        let expected = if root == 6 { fifth - comma } else { fifth };
        assert!(
            (interval - expected).abs() < 1e-9,
            "root {root}: {interval}"
        );
    }
    assert_near(tuning.cents(6), cents_of(729.0, 512.0));
}

#[test]
fn a_degree_below_the_first_is_a_period_down() {
    let tuning =
        Temperament::from_cents([Cents::new(200.0), Cents::new(150.0), Cents::new(700.0)]).unwrap();
    // The order given is the order of the degrees, rising or not.
    assert_eq!(tuning.cents(2), Cents::new(150.0));
    assert_eq!(tuning.cents(-1), Cents::new(150.0 - 700.0));
    assert_eq!(tuning.cents(-3), Cents::new(-700.0));
    assert_eq!(tuning.cents(-4), Cents::new(150.0 - 1400.0));
    assert_eq!(tuning.cents(-5), Cents::new(200.0 - 1400.0));
}

#[test]
fn ratios_become_cents() {
    let ratios = [1.5, 2.0].map(|ratio| FrequencyRatio::new(ratio).unwrap());
    let tuning = Temperament::from_ratios(ratios).unwrap();
    assert_near(tuning.cents(1), cents_of(3.0, 2.0));
    assert_eq!(tuning.period(), octave());
}

#[test]
fn a_list_that_is_no_temperament_is_refused_by_name() {
    assert_eq!(Temperament::from_cents([]), Err(TemperamentError::Empty));
    assert_eq!(
        Temperament::equal(0, octave()),
        Err(TemperamentError::Empty)
    );
    for bad in [f64::NAN, f64::INFINITY] {
        assert_eq!(
            Temperament::from_cents([Cents::new(100.0), Cents::new(bad), octave()]),
            Err(TemperamentError::NotFinite { degree: 2 })
        );
        assert!(matches!(
            Temperament::equal(12, Cents::new(bad)),
            Err(TemperamentError::NotFinite { .. })
        ));
    }
    for period in [0.0, -1200.0] {
        let period = Cents::new(period);
        assert_eq!(
            Temperament::from_cents([Cents::new(100.0), period]),
            Err(TemperamentError::Period { period })
        );
        assert_eq!(
            Temperament::equal(12, period),
            Err(TemperamentError::Period { period })
        );
    }
    assert!(matches!(
        Temperament::from_ratios([FrequencyRatio::UNISON]),
        Err(TemperamentError::Period { .. })
    ));
}

#[cfg(feature = "serde")]
#[test]
fn a_temperament_reads_back_and_refuses_what_the_constructor_does() {
    let just = Temperament::just();
    let json = serde_json::to_string(&just).unwrap();
    assert_eq!(serde_json::from_str::<Temperament>(&json).unwrap(), just);
    assert!(serde_json::from_str::<Temperament>("[]").is_err());
    assert!(serde_json::from_str::<Temperament>("[100.0, -1200.0]").is_err());
}
