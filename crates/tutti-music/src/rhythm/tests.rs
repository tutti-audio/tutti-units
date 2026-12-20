use super::*;
use crate::TimeSignature;
use tutti_units::OutOfRange;

fn note(value: NoteValue, modifier: NoteModifier) -> NoteDuration {
    match modifier {
        NoteModifier::Plain => NoteDuration::new(value),
        NoteModifier::Dotted => NoteDuration::new(value).dotted(),
        NoteModifier::Triplet => NoteDuration::new(value).triplet(),
    }
}

/// A duration crosses as its value and modifier, and a modifier no variant names
/// is refused.
#[cfg(feature = "serde")]
#[test]
fn a_duration_round_trips_serde() {
    let d = NoteDuration::new(NoteValue::EIGHTH).dotted();
    let json = serde_json::to_string(&d).unwrap();
    assert_eq!(json, r#"{"value":8,"modifier":"Dotted"}"#);
    assert_eq!(serde_json::from_str::<NoteDuration>(&json).unwrap(), d);
    assert!(serde_json::from_str::<NoteDuration>(r#"{"value":5,"modifier":"Plain"}"#).is_err());
    assert!(serde_json::from_str::<NoteDuration>(r#"{"value":8,"modifier":"Swung"}"#).is_err());
}

/// The beats are the score's fractions exactly, as `f64` rounds them, including the
/// ones a multiplication order could break: a quarter is 1, a whole 4, a half 2, an
/// eighth 1/2, a sixty-fourth 1/16, a dotted quarter 3/2, a dotted eighth 3/4, a half
/// triplet 4/3, a quarter triplet 2/3, a triplet eighth 1/3 and a sixty-fourth triplet
/// 1/24.
#[test]
fn the_beats_are_the_exact_fractions_and_from_agrees() {
    let cases = [
        (NoteValue::QUARTER, NoteModifier::Plain, 1.0),
        (NoteValue::WHOLE, NoteModifier::Plain, 4.0),
        (NoteValue::HALF, NoteModifier::Plain, 2.0),
        (NoteValue::EIGHTH, NoteModifier::Plain, 1.0 / 2.0),
        (NoteValue::new(64).unwrap(), NoteModifier::Plain, 1.0 / 16.0),
        (NoteValue::QUARTER, NoteModifier::Dotted, 3.0 / 2.0),
        (NoteValue::EIGHTH, NoteModifier::Dotted, 3.0 / 4.0),
        (NoteValue::HALF, NoteModifier::Triplet, 4.0 / 3.0),
        (NoteValue::QUARTER, NoteModifier::Triplet, 2.0 / 3.0),
        (NoteValue::EIGHTH, NoteModifier::Triplet, 1.0 / 3.0),
        (
            NoteValue::new(64).unwrap(),
            NoteModifier::Triplet,
            1.0 / 24.0,
        ),
    ];
    for (value, modifier, beats) in cases {
        let note = note(value, modifier);
        assert_eq!(
            note.to_beat_duration(),
            BeatDuration::new(beats),
            "{note:?}"
        );
    }
}

/// A note has one modifier: the last of `dotted` and `triplet` wins, and neither is plain.
#[test]
fn the_last_modifier_replaces_the_one_before() {
    let eighth = NoteDuration::new(NoteValue::EIGHTH);
    assert_eq!(eighth.modifier(), NoteModifier::Plain);
    assert_eq!(eighth.dotted().triplet(), eighth.triplet());
    assert_eq!(eighth.triplet().dotted(), eighth.dotted());
}

/// Three triplet notes fill the time of two plain ones and a dotted note is a plain
/// one and its half, at every note value: the ratios 2/3 and 3/2 hold across 1/1 to 1/64.
#[test]
fn the_modifiers_scale_every_value_by_two_thirds_and_three_halves() {
    for exponent in 0..=6 {
        let value = NoteValue::new(1 << exponent).unwrap();
        let plain = NoteDuration::from(value).to_beat_duration().get();
        let dotted = NoteDuration::new(value).dotted().to_beat_duration();
        let triplet = NoteDuration::new(value).triplet().to_beat_duration();
        assert_eq!(
            dotted.get(),
            plain + plain / 2.0,
            "dotted 1/{}",
            1 << exponent
        );
        assert!(
            (3.0 * triplet.get() - 2.0 * plain).abs() < 1e-15,
            "triplet 1/{}",
            1 << exponent
        );
    }
}

/// `BeatsPerBar::MAX` is 64, the figure the wire form and `clamped` share.
#[test]
fn the_beats_per_bar_ceiling_is_64() {
    assert_eq!(BeatsPerBar::MAX.get(), 64);
    assert_eq!(BeatsPerBar::MIN.get(), 1);
    assert_eq!(BeatsPerBar::new(64).unwrap().get(), 64);
    assert_eq!(BeatsPerBar::clamped(65).get(), 64);
    assert_eq!(BeatsPerBar::new(65), None);
}

/// `BeatsPerBar::clamped` saturates; `new` refuses the same raws.
#[test]
fn saturation_is_named_and_new_refuses() {
    // Zero beats per bar would make bar_length zero and every bar_at divide
    // by it.
    assert_eq!(BeatsPerBar::clamped(0).get(), 1);
    assert_eq!(BeatsPerBar::clamped(999).get(), BeatsPerBar::MAX.get());
    assert_eq!(BeatsPerBar::new(0), None);
    assert_eq!(BeatsPerBar::new(999), None);
    for refused in [0, 3, 5, 6, 7, 9, 63, 65, 128, 999] {
        assert_eq!(NoteValue::new(refused), None, "{refused}");
    }
    assert!(TimeSignature::from_numbers(0, 5).is_none());
    assert!(TimeSignature::from_numbers(4, 5).is_none());
    assert!(TimeSignature::from_numbers(65, 4).is_none());
    let seven_eight = TimeSignature::from_numbers(7, 8).unwrap();
    assert_eq!(seven_eight.beats_per_bar(), BeatsPerBar::new(7).unwrap());
    assert_eq!(seven_eight.note_value(), NoteValue::EIGHTH);
    assert_eq!(BeatsPerBar::clamped(u32::MAX).get(), BeatsPerBar::MAX.get());
    assert_eq!(BeatsPerBar::clamped(0).get(), 1);
}

#[test]
fn smf_exponent_round_trips() {
    for value in [
        NoteValue::WHOLE,
        NoteValue::HALF,
        NoteValue::QUARTER,
        NoteValue::EIGHTH,
        NoteValue::SIXTEENTH,
    ] {
        assert_eq!(
            NoteValue::from_smf_exponent(value.to_smf_exponent()),
            Some(value)
        );
    }
    // The conversion SMF actually specifies: 3 means an eighth note.
    assert_eq!(NoteValue::EIGHTH.to_smf_exponent(), 3);
    assert_eq!(NoteValue::from_smf_exponent(3), Some(NoteValue::EIGHTH));
    assert_eq!(
        NoteValue::from_smf_exponent(6),
        Some(NoteValue::new(64).unwrap())
    );
    // A corrupt file must not shift past the integer width, and is refused
    // rather than read as a sixty-fourth.
    assert_eq!(NoteValue::from_smf_exponent(7), None);
    assert_eq!(NoteValue::from_smf_exponent(200), None);
}

/// A foreign number is checked, not coerced: `-1i32` cannot even become a
/// `u32`, and the error carries the refused raw.
#[test]
fn abi_conversions_check_foreign_input() {
    // A bare `as u16` on an i32 at the CLAP boundary turns -1 into 65535.
    assert!(u32::try_from(-1i32).is_err());
    assert_eq!(
        BeatsPerBar::try_from(0u32),
        Err(OutOfRange::<BeatsPerBar>(0))
    );
    assert_eq!(
        BeatsPerBar::try_from(i32::MAX as u32),
        Err(OutOfRange::<BeatsPerBar>(i32::MAX as u32))
    );
    assert_eq!(NoteValue::try_from(0u32), Err(OutOfRange::<NoteValue>(0)));
    assert_eq!(NoteValue::try_from(6u32), Err(OutOfRange::<NoteValue>(6)));
    // And the widths the plugin ABIs want: CLAP takes u16, VST2 and VST3 i32.
    assert_eq!(u16::from(BeatsPerBar::new(7).unwrap()), 7u16);
    assert_eq!(i32::from(NoteValue::EIGHTH), 8i32);
}

/// The default is a quarter note, and the text is the fraction with its modifier.
#[test]
fn a_duration_defaults_to_a_quarter_and_prints_as_a_fraction() {
    assert_eq!(NoteDuration::default(), NoteDuration::QUARTER);
    assert_eq!(NoteDuration::QUARTER.to_string(), "1/4");
    assert_eq!(
        NoteDuration::new(NoteValue::EIGHTH).dotted().to_string(),
        "1/8."
    );
    assert_eq!(
        NoteDuration::new(NoteValue::HALF).triplet().to_string(),
        "1/2T"
    );
}

/// A signature's top number is a count from 1 to 64, and its bottom number a power of two from 1
/// to 64: both keep the range contract.
mod range_contract {
    use super::*;
    #[cfg(feature = "serde")]
    use tutti_test_support::range_contract::check_range_serde;
    use tutti_test_support::range_contract::{RangeContract, check_range_contract};

    #[test]
    fn beats_per_bar_is_a_count_from_one_to_sixty_four() {
        let c = RangeContract {
            new: BeatsPerBar::new,
            get: BeatsPerBar::get,
            valid: &[1, 2, 4, 7, 63, 64],
            invalid: &[0, 65, 100, u32::MAX],
        };
        check_range_contract(&c);
        #[cfg(feature = "serde")]
        check_range_serde(&c);
        assert_eq!(
            BeatsPerBar::try_from(65),
            Err(OutOfRange::<BeatsPerBar>(65))
        );
    }

    #[test]
    fn a_note_value_is_a_power_of_two_from_one_to_sixty_four() {
        let c = RangeContract {
            new: NoteValue::new,
            get: NoteValue::get,
            valid: &[1, 2, 4, 8, 16, 32, 64],
            invalid: &[0, 3, 5, 6, 7, 12, 63, 65, 128, u32::MAX],
        };
        check_range_contract(&c);
        #[cfg(feature = "serde")]
        check_range_serde(&c);
        assert_eq!(NoteValue::try_from(3), Err(OutOfRange::<NoteValue>(3)));
    }
}
