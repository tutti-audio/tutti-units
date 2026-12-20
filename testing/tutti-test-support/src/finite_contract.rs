//! Checks that a plain quantity (one whose `new` is total, so its arithmetic may make a NaN)
//! refuses NaN and infinity where a number enters from outside: [`check_finite_contract`] for
//! its `finite` constructor, [`check_finite_serde`] for its serde form.

use serde::{Serialize, de::DeserializeOwned};
use std::fmt::Debug;

/// A plain quantity's total constructor, its checked `finite` and its accessor.
#[derive(Debug)]
pub struct FiniteContract<T> {
    /// The total constructor: keeps any `f64`, NaN included.
    pub new: fn(f64) -> T,
    /// The constructor for a number from outside: `None` for NaN and an infinity.
    pub finite: fn(f64) -> Option<T>,
    /// The accessor that returns the raw the type wraps.
    pub get: fn(T) -> f64,
}

/// The finite values every check tries, `-0.0` and the extremes included.
const FINITE: [f64; 7] = [0.0, -0.0, 1.0, -2.5, 440.0, f64::MAX, f64::MIN];
/// The values `finite` must refuse.
const NOT_FINITE: [f64; 3] = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY];

/// Checks `finite`: it keeps each finite value as it is (the bits of `-0.0` too), agrees with
/// `new` on it, and returns `None` for NaN and both infinities.
///
/// # Panics
///
/// Panics, naming the raw, if the type breaks the contract.
pub fn check_finite_contract<T: Copy + Debug + PartialEq>(c: &FiniteContract<T>) {
    for raw in FINITE {
        let t = (c.finite)(raw).unwrap_or_else(|| panic!("finite refused {raw:?}"));
        assert_eq!((c.get)(t).to_bits(), raw.to_bits(), "get(finite({raw:?}))");
        assert_eq!(t, (c.new)(raw), "finite({raw:?}) agrees with new");
    }
    for raw in NOT_FINITE {
        assert!((c.finite)(raw).is_none(), "finite accepted {raw:?}");
    }
}

/// Checks the serde form: a finite value serialises as the bare `f64` and reads back, a
/// non-finite one refuses to serialise (it was made with `new`), and a NaN or an infinity
/// refuses to deserialise.
///
/// # Panics
///
/// Panics, naming the raw, if the type breaks the serde contract.
pub fn check_finite_serde<T>(c: &FiniteContract<T>)
where
    T: Copy + Debug + PartialEq + Serialize + DeserializeOwned,
{
    for raw in FINITE {
        let t = (c.new)(raw);
        let json = serde_json::to_string(&t).unwrap();
        assert_eq!(json, serde_json::to_string(&raw).unwrap(), "bare f64");
        assert_eq!(serde_json::from_str::<T>(&json).unwrap(), t, "{raw:?}");
    }
    for raw in NOT_FINITE {
        assert!(
            serde_json::to_string(&(c.new)(raw)).is_err(),
            "serialize accepted {raw:?}"
        );
        // JSON has no NaN or infinity: hand the value to the deserializer directly.
        let de = serde::de::value::F64Deserializer::<serde::de::value::Error>::new(raw);
        assert!(T::deserialize(de).is_err(), "deserialize accepted {raw:?}");
    }
}
