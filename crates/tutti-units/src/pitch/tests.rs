use super::*;

// What is deliberately *absent* is as load-bearing as what is present.
// These must not compile; the ledger is here so a future contributor does
// not "helpfully" add them.
//
// - `FrequencyRatio * FrequencyRatio` — the product can overflow or underflow out of the
//   range; multiply through `Hz`: `f * a * b`.
// - `FrequencyRatio + FrequencyRatio`, `FrequencyRatio::from(f64)` — `new` is the checked
//   constructor.
// - `FrequencyRatio: Unit` — a configuration value, not a parameter cell.
// - `FrequencyRatio * FrequencyRatio` — the product can overflow or underflow out of the
//   range; multiply through `Hz`: `f * a * b`.
// - `FrequencyRatio + FrequencyRatio`, `FrequencyRatio::from(f64)` — `new` is the checked
//   constructor.
// - `FrequencyRatio: Unit` — a configuration value, not a parameter cell.

fn fr(raw: f64) -> FrequencyRatio {
    FrequencyRatio::new(raw).expect("a positive finite ratio")
}

/// **A frequency times a ratio is the analytic product**, in either order.
#[test]
fn a_frequency_times_a_ratio_is_the_product_in_either_order() {
    let f = Hz::new(440.0);
    assert_eq!(f * FrequencyRatio::new(1.5).unwrap(), Hz::new(660.0));
    assert_eq!(FrequencyRatio::new(1.5).unwrap() * f, Hz::new(660.0));
    assert_eq!(f * FrequencyRatio::new(0.5).unwrap(), Hz::new(220.0));
}

/// **`OCTAVE` doubles and `UNISON` keeps the frequency.**
#[test]
fn octave_doubles_and_unison_keeps() {
    let f = Hz::new(110.0);
    assert_eq!(f * FrequencyRatio::OCTAVE, Hz::new(220.0));
    assert_eq!(f * FrequencyRatio::UNISON, f);
    assert!(FrequencyRatio::UNISON < FrequencyRatio::OCTAVE);
}

/// The quotient of two offsets is the bare number of times one holds the other.
#[test]
fn cents_over_cents_is_the_number_of_times_one_holds_the_other() {
    assert_eq!(Cents(150.0) / Cents(300.0), 0.5);
    assert_eq!(Cents(-50.0) / Cents::SEMITONE, -0.5);
}

#[test]
fn cents_and_semitones_convert_rather_than_scale() {
    // `Cents` being `Scalable` means `Cents / 100.0` COMPILES and
    // yields `Cents` — wrong by 100x with a type that says otherwise.
    // These are the forms that carry the unit change.
    assert_eq!(Cents(100.0).to_semitones(), Semitones(1.0));
    assert_eq!(Cents::SEMITONE.to_semitones(), Semitones(1.0));
    assert_eq!(Semitones(1.0).to_cents(), Cents(100.0));
    assert_eq!(Semitones::OCTAVE.to_cents(), Cents(1200.0));

    // An octave doubles the frequency, by either spelling.
    assert_eq!(Semitones::OCTAVE.to_pitch_ratio(), 2.0);
    assert_eq!(Semitones::UNISON.to_pitch_ratio(), 1.0);
    assert_eq!(Cents(1200.0).to_pitch_ratio(), 2.0);
}

/// `Cents::from_pitch_ratio` is the named inverse of `to_pitch_ratio`.
///
/// It exists because `tuning.rs` was hand-rolling `1200.0 * ratio.log2()`
/// while the forward direction was already a converter — the asymmetry the
/// omission rule is meant to catch.
#[test]
fn a_pitch_ratio_round_trips_through_cents() {
    for ratio in [0.5_f64, 1.0, 1.5, 2.0, 3.0] {
        let back = Cents::from_pitch_ratio(fr(ratio)).to_pitch_ratio();
        assert!(
            (back - ratio).abs() <= ratio * f64::EPSILON * 4.0,
            "{ratio} round-tripped to {back}"
        );
    }
    assert_eq!(Cents::from_pitch_ratio(fr(2.0)), Cents(1200.0));
    assert_eq!(Cents::from_pitch_ratio(fr(1.0)), Cents(0.0));
    assert_eq!(Semitones::from_pitch_ratio(fr(2.0)), Semitones(12.0));
}

/// A ratio with no logarithm is not a `FrequencyRatio`, so the converters
/// never see one.
#[test]
fn a_ratio_without_a_logarithm_is_unwritable() {
    for raw in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(FrequencyRatio::new(raw), None, "{raw}");
    }
}

/// 100 cents is one semitone, by the span's own converter.
#[test]
fn cents_span_converts_to_semitones() {
    assert_eq!(
        CentsSpan::new(100.0).unwrap().to_semitones(),
        Semitones(1.0)
    );
}

#[test]
fn twelve_semitones_and_twelve_hundred_cents_are_exactly_an_octave() {
    assert_eq!(Semitones(12.0).to_pitch_ratio(), 2.0);
    assert_eq!(Cents(1200.0).to_pitch_ratio(), 2.0);
    assert_eq!(Semitones(-12.0).to_pitch_ratio(), 0.5);
}

#[test]
fn a_semitone_is_the_twelfth_root_of_two() {
    let want = 1.059_463_094_359_295_3_f64;
    assert!((Semitones(1.0).to_pitch_ratio() - want).abs() <= want * f64::EPSILON * 4.0);
    assert!((Cents(100.0).to_pitch_ratio() - want).abs() <= want * f64::EPSILON * 4.0);
}

/// A kernel that runs in `f32` narrows the converter's `f64` once; the narrowed ratio is the
/// `f32` closed form within 2 ulp.
#[test]
fn a_pitch_ratio_narrows_to_the_f32_closed_form() {
    for st in [-24.0_f32, -7.0, -1.0, 0.5, 3.0, 7.0, 19.0] {
        let by_semitones = Semitones(f64::from(st)).to_pitch_ratio() as f32;
        let by_cents = Cents(f64::from(st) * 100.0).to_pitch_ratio() as f32;
        let closed = 2.0_f32.powf(st / 12.0);
        for got in [by_semitones, by_cents] {
            assert!(
                (got - closed).abs() <= closed * f32::EPSILON * 2.0,
                "{st} st: {got} against {closed}"
            );
        }
    }
}

/// The inverse converters narrow to the `f32` closed form within 2 ulp.
#[test]
fn a_pitch_interval_narrows_to_the_f32_closed_form() {
    for ratio in [0.25_f32, 0.5, 1.5, 2.0, 3.0, 7.0] {
        let st = Semitones::from_pitch_ratio(fr(f64::from(ratio))).0 as f32;
        let cents = Cents::from_pitch_ratio(fr(f64::from(ratio))).0 as f32;
        let closed = 12.0 * ratio.log2();
        assert!((st - closed).abs() <= closed.abs().max(1.0) * f32::EPSILON * 2.0);
        assert!(
            (cents - closed * 100.0).abs() <= (closed * 100.0).abs().max(1.0) * f32::EPSILON * 2.0
        );
    }
}
