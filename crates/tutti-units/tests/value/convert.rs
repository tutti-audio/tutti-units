//! `RoundFrom` and `TryRoundFrom` as a downstream crate uses them: a crate with its own
//! representation of a quantity implements the conversions both ways against this crate's
//! types, beside the blanket impls. The types here stand for a plugin format's pan (0..=1) and
//! beat time (an `i64` in units of 2^-31 beat). Each oracle is arithmetic.

use core::convert::Infallible;

use tutti_units::{Beat, Pan, RoundFrom, RoundInto, TryRoundFrom, TryRoundInto};

/// A pan on 0..=1, centre 0.5.
#[derive(Clone, Copy, Debug, PartialEq)]
struct UnitPan(f64);

/// `(x + 1) / 2`: the sum rounds once to the nearest `f64`, halving is exact.
impl RoundFrom<Pan> for UnitPan {
    fn round_from(pan: Pan) -> UnitPan {
        UnitPan((pan.get() + 1.0) / 2.0)
    }
}

/// `2p - 1`: doubling is exact, the difference rounds once; the result stays in -1..=1.
impl RoundFrom<UnitPan> for Pan {
    fn round_from(pan: UnitPan) -> Pan {
        Pan::clamped(2.0 * pan.0 - 1.0)
    }
}

/// A beat position in units of 2^-31 beat.
#[derive(Clone, Copy, Debug, PartialEq)]
struct FixedBeat(i64);

#[derive(Debug, PartialEq)]
struct BeatOutOfRange;

/// Rounds to the nearest 2^-31 beat; a position at or past 2^32 beats either way is refused.
impl TryRoundFrom<Beat> for FixedBeat {
    type Error = BeatOutOfRange;
    fn try_round_from(beat: Beat) -> Result<FixedBeat, BeatOutOfRange> {
        let scaled = (beat.get() * 2f64.powi(31)).round();
        if scaled >= -(2f64.powi(63)) && scaled < 2f64.powi(63) {
            // In range of i64 by the check above, and already whole.
            Ok(FixedBeat(scaled as i64))
        } else {
            Err(BeatOutOfRange)
        }
    }
}

fn send_pan(pan: impl RoundInto<UnitPan>) -> UnitPan {
    pan.round_into()
}

fn send_beat<E>(beat: impl TryRoundInto<FixedBeat, Error = E>) -> Option<FixedBeat> {
    beat.try_round_into().ok()
}

/// A downstream `RoundFrom` converts the ends and the centre exactly.
#[test]
fn round_from_maps_the_ends_and_centre() {
    assert_eq!(UnitPan::round_from(Pan::LEFT), UnitPan(0.0));
    assert_eq!(UnitPan::round_from(Pan::new(0.0).unwrap()), UnitPan(0.5));
    assert_eq!(UnitPan::round_from(Pan::RIGHT), UnitPan(1.0));
    assert_eq!(Pan::round_from(UnitPan(0.0)), Pan::LEFT);
    assert_eq!(Pan::round_from(UnitPan(1.0)), Pan::RIGHT);
}

/// A value the arithmetic rounds lands within one rounding of the exact result: 0.1 on -1..=1
/// is 0.55 on 0..=1, and 0.1 on 0..=1 is -0.8.
#[test]
fn round_from_rounds_within_the_targets_precision() {
    let there = UnitPan::round_from(Pan::new(0.1).unwrap()).0;
    assert!((there - 0.55).abs() <= f64::EPSILON / 2.0, "{there}");
    let back = Pan::round_from(UnitPan(0.1)).get();
    assert!((back - -0.8).abs() <= f64::EPSILON / 2.0, "{back}");
}

/// A parameter bounded by `RoundInto<U>` takes the source type, `U` itself unchanged, and a
/// type that converts to `U` exactly.
#[test]
fn round_into_takes_the_source_the_target_and_exact_conversions() {
    assert_eq!(send_pan(Pan::RIGHT), UnitPan(1.0));
    assert_eq!(send_pan(UnitPan(0.3)), UnitPan(0.3));
    // `f64: From<f32>`, so an exact conversion is a rounding one with nothing to round.
    let widened: f64 = 0.375f32.round_into();
    assert_eq!(widened, 0.375);
}

/// A downstream `TryRoundFrom` rounds to its grid and refuses a value outside its range.
#[test]
fn try_round_from_rounds_and_refuses_out_of_range() {
    assert_eq!(
        FixedBeat::try_round_from(Beat::new(1.5)),
        Ok(FixedBeat(3 << 30))
    );
    assert_eq!(
        FixedBeat::try_round_from(Beat::new(-0.25)),
        Ok(FixedBeat(-(1 << 29)))
    );
    // A third of a beat lies between two grid points: the nearest is round(2^31 / 3).
    assert_eq!(
        FixedBeat::try_round_from(Beat::new(1.0 / 3.0)),
        Ok(FixedBeat(715_827_883))
    );
    assert_eq!(
        FixedBeat::try_round_from(Beat::new(4.3e9)),
        Err(BeatOutOfRange)
    );
    assert_eq!(
        FixedBeat::try_round_from(Beat::new(-4.3e9)),
        Err(BeatOutOfRange)
    );
}

/// A parameter bounded by `TryRoundInto<U>` takes the source type and `U` itself.
#[test]
fn try_round_into_takes_the_source_and_the_target() {
    assert_eq!(send_beat(Beat::new(2.0)), Some(FixedBeat(1 << 32)));
    assert_eq!(send_beat(Beat::new(1e12)), None);
    assert_eq!(send_beat(FixedBeat(-5)), Some(FixedBeat(-5)));
}

/// Every `RoundFrom` is a `TryRoundFrom` that cannot fail.
#[test]
fn every_round_from_is_an_infallible_try_round_from() {
    let pan: Result<UnitPan, Infallible> = Pan::LEFT.try_round_into();
    assert_eq!(pan, Ok(UnitPan(0.0)));
    let same: Result<FixedBeat, Infallible> = FixedBeat::try_round_from(FixedBeat(7));
    assert_eq!(same, Ok(FixedBeat(7)));
}
