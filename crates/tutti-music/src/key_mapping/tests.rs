use super::*;

fn hz(raw: f64) -> PositiveHz {
    PositiveHz::new(raw).unwrap()
}

fn equal() -> Temperament {
    Temperament::equal(12, Cents::new(1200.0)).unwrap()
}

/// The frequency a pitch in semitones above MIDI note 0 names, with note 69 at 440 Hz.
fn frequency(pitch: Option<Semitones>) -> f64 {
    440.0 * libm::exp2((pitch.unwrap().get() - 69.0) / 12.0)
}

fn assert_hz(pitch: Option<Semitones>, expected: f64) {
    let got = frequency(pitch);
    assert!(
        (got - expected).abs() < 1e-9 * expected,
        "{got} Hz against {expected}"
    );
}

#[test]
fn equal_temperament_on_a440_gives_every_key_its_own_number() {
    let mapping = KeyMapping::default();
    for key in 0..=127 {
        let pitch = mapping.pitch(&equal(), key).unwrap();
        assert!((pitch.get() - f64::from(key)).abs() < 1e-9, "key {key}");
    }
    assert_eq!(mapping.pitch(&equal(), 128), None);
}

#[test]
fn the_reference_key_sounds_at_the_reference_frequency() {
    let a432 = KeyMapping::linear(60, 69, hz(432.0)).unwrap();
    assert_hz(a432.pitch(&equal(), 69), 432.0);
    assert_hz(a432.pitch(&equal(), 81), 864.0);
    // Scientific pitch: middle C at 256 Hz.
    let c256 = KeyMapping::linear(60, 60, hz(256.0)).unwrap();
    assert_hz(c256.pitch(&equal(), 72), 512.0);
}

#[test]
fn the_middle_key_is_degree_zero_of_an_unequal_scale() {
    let just = Temperament::just();
    // Rooted on C, A is 5/3 over it: C is 440 * 3/5.
    let mapping = KeyMapping::default();
    assert_hz(mapping.pitch(&just, 60), 264.0);
    assert_hz(mapping.pitch(&just, 67), 396.0);
    assert_hz(mapping.pitch(&just, 59), 264.0 * 15.0 / 16.0);
    // Rooted on D, the fifth of D is A.
    let on_d = KeyMapping::linear(62, 69, hz(440.0)).unwrap();
    assert_hz(on_d.pitch(&just, 62), 440.0 * 2.0 / 3.0);
}

/// The Scala help's own reading of "0, 2, 3": degree 0 on the middle key, degree 2 on the next,
/// degree 3 on the third.
#[test]
fn a_pattern_gives_each_key_its_degree_and_repeats_by_the_formal_octave() {
    let just = Temperament::just();
    let mapping = KeyMapping::linear(60, 60, hz(264.0))
        .unwrap()
        .with_pattern(3, [Some(0), Some(2), Some(3)], 12)
        .unwrap();
    assert_hz(mapping.pitch(&just, 61), 264.0 * 9.0 / 8.0);
    assert_hz(mapping.pitch(&just, 62), 264.0 * 6.0 / 5.0);
    assert_hz(mapping.pitch(&just, 63), 528.0);
    assert_hz(mapping.pitch(&just, 59), 132.0 * 6.0 / 5.0);
}

/// A repeat is the pitch of the formal-octave degree wherever it starts, not that many degrees
/// further on: the two differ in an unequal scale.
#[test]
fn the_formal_octave_is_one_interval_for_every_key() {
    let just = Temperament::just();
    let fifths = KeyMapping::linear(60, 60, hz(264.0))
        .unwrap()
        .with_pattern(2, [Some(0), Some(2)], 7)
        .unwrap();
    // 9/8 and a fifth is 27/16; the degree a fifth's degrees further on, degree 9, is 5/3.
    assert_hz(fifths.pitch(&just, 63), 264.0 * 9.0 / 8.0 * 3.0 / 2.0);
    // Degrees outside the period, and a formal octave below zero.
    let down = KeyMapping::linear(60, 60, hz(264.0))
        .unwrap()
        .with_pattern(1, [Some(19)], -12)
        .unwrap();
    assert_hz(down.pitch(&just, 60), 264.0);
    assert_hz(down.pitch(&just, 61), 132.0);
}

#[test]
fn unmapped_keys_and_keys_outside_the_range_have_no_pitch() {
    let mapping = KeyMapping::default()
        .with_pattern(
            12,
            [
                Some(0),
                None,
                Some(2),
                None,
                None,
                None,
                None,
                None,
                None,
                Some(9),
            ],
            12,
        )
        .unwrap()
        .with_range(48, 72)
        .unwrap();
    assert!(mapping.pitch(&equal(), 60).is_some());
    assert_eq!(mapping.pitch(&equal(), 61), None);
    // Past the end of the list, up to the size.
    assert_eq!(mapping.pitch(&equal(), 71), None);
    assert!(mapping.pitch(&equal(), 48).is_some());
    assert!(mapping.pitch(&equal(), 72).is_some());
    assert_eq!(mapping.pitch(&equal(), 36), None);
    assert_eq!(mapping.pitch(&equal(), 74), None);
    // The reference key may lie outside the tuned range.
    let low = KeyMapping::default().with_range(0, 11).unwrap();
    assert_hz(low.pitch(&equal(), 9), 440.0 / 32.0);
}

#[test]
fn a_mapping_that_cannot_tune_is_refused_by_name() {
    let a440 = hz(440.0);
    assert_eq!(
        KeyMapping::linear(128, 69, a440),
        Err(KeyMappingError::Key { key: 128 })
    );
    assert_eq!(
        KeyMapping::linear(60, 200, a440),
        Err(KeyMappingError::Key { key: 200 })
    );
    let tiny = hz(f64::MIN_POSITIVE);
    assert_eq!(
        KeyMapping::linear(60, 69, tiny),
        Err(KeyMappingError::Reference { reference: tiny })
    );
    let mapping = KeyMapping::default;
    assert_eq!(
        mapping().with_range(0, 128),
        Err(KeyMappingError::Key { key: 128 })
    );
    assert_eq!(
        mapping().with_range(2, 1),
        Err(KeyMappingError::Range { first: 2, last: 1 })
    );
    assert_eq!(
        mapping().with_pattern(0, [], 12),
        Err(KeyMappingError::EmptyPattern)
    );
    assert_eq!(
        mapping().with_pattern(1, [Some(0), Some(1)], 12),
        Err(KeyMappingError::TooManyDegrees { size: 1, count: 2 })
    );
    // Note 69 is nine keys above middle C.
    assert_eq!(
        mapping().with_pattern(12, [Some(0)], 12),
        Err(KeyMappingError::ReferenceUnmapped { key: 69 })
    );
}

/// A size is not a count of anything stored: one of four thousand million keys holds its list.
#[test]
fn a_huge_pattern_size_holds_only_its_degrees() {
    let mapping = KeyMapping::linear(60, 60, hz(440.0))
        .unwrap()
        .with_pattern(u32::MAX, [Some(0), Some(1)], 12)
        .unwrap();
    assert_hz(mapping.pitch(&equal(), 60), 440.0);
    assert!(mapping.pitch(&equal(), 61).is_some());
    assert_eq!(mapping.pitch(&equal(), 59), None);
}

#[cfg(feature = "serde")]
#[test]
fn a_mapping_reads_back_and_refuses_what_the_constructors_do() {
    let mapping = KeyMapping::linear(60, 60, hz(264.0))
        .unwrap()
        .with_pattern(3, [Some(0), None, Some(3)], 12)
        .unwrap()
        .with_range(12, 96)
        .unwrap();
    let json = serde_json::to_value(&mapping).unwrap();
    assert_eq!(
        serde_json::from_value::<KeyMapping>(json.clone()).unwrap(),
        mapping
    );
    for (field, value) in [("middle", 128), ("first", 100), ("reference_key", 61)] {
        let mut bad = json.clone();
        bad[field] = value.into();
        assert!(
            serde_json::from_value::<KeyMapping>(bad).is_err(),
            "{field}"
        );
    }
}
