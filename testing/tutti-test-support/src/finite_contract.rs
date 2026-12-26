//! Checks that a type whose `new` takes any number still refuses NaN and infinity from outside.
//!
//! "Outside" means a user or a saved file. [`check_finite_contract`] checks the `finite`
//! constructor, and [`check_finite_serde`] the serde form.

use serde::{Serialize, de::DeserializeOwned};
use std::fmt::Debug;

/// The functions of a type to check: `new`, `finite` and `get`.
#[derive(Debug)]
pub struct FiniteContract<T> {
    /// The constructor that takes any `f64`, NaN included.
    pub new: fn(f64) -> T,
    /// The constructor that returns `None` for NaN and infinity.
    pub finite: fn(f64) -> Option<T>,
    /// Returns the number inside.
    pub get: fn(T) -> f64,
}

/// The finite values every check tries, `-0.0` and the extremes included.
const FINITE: [f64; 7] = [0.0, -0.0, 1.0, -2.5, 440.0, f64::MAX, f64::MIN];
/// The values `finite` must refuse.
const NOT_FINITE: [f64; 3] = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY];

/// Checks the `finite` constructor.
///
/// It must keep each finite number exactly, `-0.0` included, agree with `new`, and return `None`
/// for NaN and both infinities.
///
/// # Panics
///
/// Panics, naming the number, if the type breaks a rule.
///
/// # Examples
///
/// ```
/// use tutti_test_support::finite_contract::{FiniteContract, check_finite_contract};
///
/// #[derive(Clone, Copy, Debug, PartialEq)]
/// struct Level(f64);
///
/// check_finite_contract(&FiniteContract {
///     new: Level,
///     finite: |x| x.is_finite().then_some(Level(x)),
///     get: |level| level.0,
/// });
/// ```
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

/// Checks the serde form.
///
/// A finite value must be written as the bare number and read back. NaN and infinity must be
/// refused both ways.
///
/// # Panics
///
/// Panics, naming the number, if the type breaks a rule.
///
/// # Examples
///
/// A type that writes and reads only finite numbers:
///
/// ```
/// use serde::{Deserialize, Deserializer, Serialize, Serializer, de, ser};
/// use tutti_test_support::finite_contract::{FiniteContract, check_finite_serde};
///
/// #[derive(Clone, Copy, Debug, PartialEq)]
/// struct Level(f64);
///
/// impl Serialize for Level {
///     fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
///         if !self.0.is_finite() {
///             return Err(ser::Error::custom("not finite"));
///         }
///         s.serialize_f64(self.0)
///     }
/// }
///
/// impl<'de> Deserialize<'de> for Level {
///     fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
///         let x = f64::deserialize(d)?;
///         x.is_finite().then_some(Level(x)).ok_or_else(|| de::Error::custom("not finite"))
///     }
/// }
///
/// check_finite_serde(&FiniteContract {
///     new: Level,
///     finite: |x| x.is_finite().then_some(Level(x)),
///     get: |level| level.0,
/// });
/// ```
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
