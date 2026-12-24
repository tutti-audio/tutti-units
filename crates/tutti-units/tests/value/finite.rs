//! The plain quantities have a total `new`, since their arithmetic can make a NaN anyway, and a
//! `finite` constructor for a number that enters from outside: it refuses NaN and both
//! infinities, and so does the serde form, in both directions.

use tutti_test_support::finite_contract::{FiniteContract, check_finite_contract};

macro_rules! finite_tests {
    ($($name:ident: $ty:ident,)*) => {$(
        mod $name {
            use super::*;
            use tutti_units::$ty;

            fn contract() -> FiniteContract<$ty> {
                FiniteContract { new: $ty::new, finite: $ty::finite, get: $ty::get }
            }

            /// `finite` keeps a finite value and refuses NaN and the infinities.
            #[test]
            fn finite_refuses_nan_and_the_infinities() {
                check_finite_contract(&contract());
            }

            /// The serde form refuses NaN and the infinities, written and read.
            #[cfg(feature = "serde")]
            #[test]
            fn serde_refuses_nan_and_the_infinities() {
                tutti_test_support::finite_contract::check_finite_serde(&contract());
            }
        }
    )*};
}

finite_tests! {
    hz: Hz,
    db: Db,
    gain: Gain,
    drive: Drive,
    radians: Radians,
    semitones: Semitones,
    cents: Cents,
    octaves: Octaves,
    phase_increment: PhaseIncrement,
    azimuth: Azimuth,
    arc_degrees: ArcDegrees,
    timecode_frames: TimecodeFrames,
    seconds: Seconds,
    beat: Beat,
    beat_duration: BeatDuration,
}
