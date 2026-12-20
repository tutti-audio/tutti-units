use super::*;

#[test]
fn notes_order_by_octave_then_class() {
    let [c4, d4, b4, c5] = [
        Note::new(PitchClass::C, 4),
        Note::new(PitchClass::D, 4),
        Note::new(PitchClass::B, 4),
        Note::new(PitchClass::C, 5),
    ];
    assert!(c4 < d4 && d4 < b4 && b4 < c5);
    let mut notes = [c5, d4, c4, b4];
    notes.sort();
    assert_eq!(notes, [c4, d4, b4, c5]);
}

#[test]
fn the_order_agrees_with_the_semitone_count_over_every_note() {
    let all: Vec<Note> = (i8::MIN..=i8::MAX)
        .flat_map(|octave| PitchClass::ALL.map(|class| Note::new(class, octave)))
        .collect();
    for pair in all.windows(2) {
        assert!(pair[0] < pair[1], "{:?} < {:?}", pair[0], pair[1]);
        assert_eq!(
            pair[0].semitones_above_c0() + 1,
            pair[1].semitones_above_c0()
        );
    }
    for (a, b) in [(Note::A4, Note::C4), (Note::C4, Note::A4)] {
        assert_eq!(
            a.cmp(&b),
            a.semitones_above_c0().cmp(&b.semitones_above_c0())
        );
    }
}

#[cfg(feature = "serde")]
#[test]
fn serde_writes_class_before_octave() {
    assert_eq!(
        serde_json::to_string(&Note::A4).unwrap(),
        r#"{"class":"A","octave":4}"#
    );
}

#[test]
fn a_pitch_class_displays_its_sharp_name() {
    for class in PitchClass::ALL {
        assert_eq!(class.to_string(), class.sharp_name());
    }
    assert_eq!(PitchClass::CSharp.to_string(), "C#");
}

#[test]
fn a4_is_440_hz_by_definition() {
    assert!((Note::A4.frequency().get() - 440.0).abs() < 1e-3);
    assert_eq!(Note::A4.to_string(), "A4");
}

#[test]
fn an_octave_doubles_the_frequency() {
    let a5 = Note::A4.transpose(Semitones::OCTAVE).unwrap();
    assert_eq!(a5, Note::new(PitchClass::A, 5));
    assert!((a5.frequency().get() - 880.0).abs() < 1e-2);

    let a3 = Note::A4.transpose(Semitones::new(-12.0)).unwrap();
    assert!((a3.frequency().get() - 220.0).abs() < 1e-2);
}

#[test]
fn the_two_spellings_name_the_same_pitch() {
    let cs4 = Note::new(PitchClass::CSharp, 4);
    assert_eq!(cs4.to_string(), "C#4");
    assert_eq!(cs4.flat_label(), "Db4");
    assert!(cs4.class().is_accidental());
    assert!(!Note::C4.class().is_accidental());
}

#[test]
fn nearest_note_reports_a_signed_offset() {
    let (note, cents) = Note::nearest_to(Hz::new(440.0)).unwrap();
    assert_eq!(note, Note::A4);
    assert!(cents.get().abs() < 1e-3);

    // Slightly sharp of A4.
    let (note, cents) = Note::nearest_to(Hz::new(445.0)).unwrap();
    assert_eq!(note, Note::A4);
    assert!(cents.get() > 0.0 && cents.get() < 50.0);

    // Slightly flat.
    let (note, cents) = Note::nearest_to(Hz::new(435.0)).unwrap();
    assert_eq!(note, Note::A4);
    assert!(cents.get() < 0.0 && cents.get() > -50.0);

    assert!(Note::nearest_to(Hz::ZERO).is_none());
    assert!(Note::nearest_to(Hz::new(-1.0)).is_none());
}

#[test]
fn every_note_round_trips_through_its_own_frequency() {
    for semitones in -12..120 {
        let note = Note::from_semitones_above_c0(semitones).unwrap();
        let (back, cents) = Note::nearest_to(note.frequency()).unwrap();
        assert_eq!(back, note, "{note} did not round trip");
        assert!(cents.get().abs() < 0.01, "{note} drifted {cents}");
    }
}

/// Sub-zero octaves must wrap down, not reflect — `%` would give a
/// negative pitch class.
#[test]
fn negative_octaves_wrap_downward() {
    let b_minus_1 = Note::from_semitones_above_c0(-1).unwrap();
    assert_eq!(b_minus_1.class(), PitchClass::B);
    assert_eq!(b_minus_1.octave(), -1);

    let c_minus_1 = Note::from_semitones_above_c0(-12).unwrap();
    assert_eq!(c_minus_1.class(), PitchClass::C);
    assert_eq!(c_minus_1.octave(), -1);
}

#[test]
fn intervals_are_signed_and_symmetric() {
    let c4 = Note::C4;
    let g4 = Note::new(PitchClass::G, 4);

    assert_eq!(c4.interval_to(g4), Semitones::new(7.0));
    assert_eq!(g4.interval_to(c4), Semitones::new(-7.0));
    assert_eq!(c4.interval_to(c4), Semitones::UNISON);
}

#[test]
fn pitch_classes_enumerate_in_order() {
    assert_eq!(PitchClass::ALL.len(), 12);
    for (i, class) in PitchClass::ALL.iter().enumerate() {
        assert_eq!(class.semitones_above_c(), i as u8);
        assert_eq!(PitchClass::from_semitones_above_c(i as u8), *class);
    }
    // Wraps at the octave.
    assert_eq!(PitchClass::from_semitones_above_c(12), PitchClass::C);
    assert_eq!(PitchClass::from_semitones_above_c(13), PitchClass::CSharp);
}

/// An octave that does not fit an `i8` is no note: the edges of the range are, and one semitone
/// past either is refused, as is a shift too large for an `i32` and a NaN.
#[test]
fn an_octave_out_of_range_is_no_note() {
    let top = Note::from_semitones_above_c0(1535).unwrap();
    assert_eq!((top.octave(), top.class()), (127, PitchClass::B));
    assert_eq!(Note::from_semitones_above_c0(1536), None);
    let bottom = Note::from_semitones_above_c0(-1536).unwrap();
    assert_eq!((bottom.octave(), bottom.class()), (-128, PitchClass::C));
    assert_eq!(Note::from_semitones_above_c0(-1537), None);
    assert_eq!(Note::from_semitones_above_c0(i32::MAX), None);
    assert_eq!(Note::A4.transpose(Semitones::new(1e12)), None);
    assert_eq!(Note::A4.transpose(Semitones::new(-1e12)), None);
    assert_eq!(Note::A4.transpose(Semitones::new(f64::NAN)), None);
    assert_eq!(Note::A4.transpose(Semitones::new(f64::INFINITY)), None);
    assert_eq!(top.transpose(Semitones::new(1.0)), None);
    assert_eq!(
        top.transpose(Semitones::new(-1.0))
            .map(Note::semitones_above_c0),
        Some(1534)
    );
}
