//! The plain quantities have a total `new`, since their arithmetic can make a NaN anyway, and a
//! `finite` constructor for a number that enters from outside: it refuses NaN and both
//! infinities, and so does the serde form, in both directions. `Db` is the exception in serde:
//! negative infinity is silence, so it is saved.

use tutti_test_support::finite_contract::{FiniteContract, check_finite_contract};

macro_rules! finite_tests {
    (@refused_in_serde) => {
        /// The serde form refuses NaN and the infinities, written and read.
        #[cfg(feature = "serde")]
        #[test]
        fn serde_refuses_nan_and_the_infinities() {
            tutti_test_support::finite_contract::check_finite_serde(&contract());
        }
    };
    ($($name:ident: $ty:ident $(, $serde_test:ident)?;)*) => {$(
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

            $(finite_tests!(@$serde_test);)?
        }
    )*};
}

finite_tests! {
    hz: Hz, refused_in_serde;
    db: Db;
    gain: Gain, refused_in_serde;
    drive: Drive, refused_in_serde;
    radians: Radians, refused_in_serde;
    semitones: Semitones, refused_in_serde;
    cents: Cents, refused_in_serde;
    octaves: Octaves, refused_in_serde;
    phase_increment: PhaseIncrement, refused_in_serde;
    azimuth: Azimuth, refused_in_serde;
    arc_degrees: ArcDegrees, refused_in_serde;
    timecode_frames: TimecodeFrames, refused_in_serde;
    seconds: Seconds, refused_in_serde;
    beat: Beat, refused_in_serde;
    beat_duration: BeatDuration, refused_in_serde;
}
