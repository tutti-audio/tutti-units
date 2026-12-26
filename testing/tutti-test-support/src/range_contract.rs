//! Checks a type with a range, whose constructor returns `None` outside it.
//!
//! [`check_range_contract`] checks the constructor and conversions, and [`check_range_serde`] the
//! serde form. You say how to build your type and which numbers it takes and refuses.

use serde::{Serialize, de::DeserializeOwned};
use std::fmt::Debug;

/// The functions of a type to check, and numbers it must take and refuse.
#[derive(Debug)]
pub struct RangeContract<'a, T, R> {
    /// The checked constructor, which returns `None` for a number the type cannot hold.
    pub new: fn(R) -> Option<T>,
    /// Returns the number inside.
    pub get: fn(T) -> R,
    /// Numbers that `new` must accept.
    pub valid: &'a [R],
    /// Numbers that `new` must refuse.
    pub invalid: &'a [R],
}

/// Checks the constructor and conversions.
///
/// For each valid number, `new`, `get`, `TryFrom` and `Into` must agree. For each invalid one,
/// `new` returns `None` and `TryFrom` fails, with the number in both the `Debug` and `Display` text
/// of its error.
///
/// # Panics
///
/// Panics if `valid` or `invalid` is empty, or, naming the number, if the type breaks a rule.
///
/// # Examples
///
/// A percentage from 0 to 100:
///
/// ```
/// use tutti_test_support::range_contract::{RangeContract, check_range_contract};
///
/// #[derive(Clone, Copy, Debug, PartialEq)]
/// struct Percent(u8);
/// #[derive(Debug)]
/// struct OutOfRange(u8);
/// impl core::fmt::Display for OutOfRange {
///     fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
///         write!(f, "{:?} is over 100", self.0)
///     }
/// }
/// impl TryFrom<u8> for Percent {
///     type Error = OutOfRange;
///     fn try_from(raw: u8) -> Result<Self, OutOfRange> {
///         if raw <= 100 { Ok(Percent(raw)) } else { Err(OutOfRange(raw)) }
///     }
/// }
/// impl From<Percent> for u8 {
///     fn from(p: Percent) -> u8 { p.0 }
/// }
///
/// check_range_contract(&RangeContract {
///     new: |raw| Percent::try_from(raw).ok(),
///     get: u8::from,
///     valid: &[0, 50, 100],
///     invalid: &[101, 255],
/// });
/// ```
pub fn check_range_contract<T, R>(c: &RangeContract<'_, T, R>)
where
    T: TryFrom<R> + Into<R> + Copy + PartialEq + Debug,
    R: Copy + Debug + PartialEq,
    <T as TryFrom<R>>::Error: Debug + std::fmt::Display,
{
    both_sides(c);
    for &r in c.valid {
        let t = (c.new)(r).unwrap_or_else(|| panic!("new refused valid {r:?}"));
        assert_eq!((c.get)(t), r, "get(new({r:?}))");
        assert_eq!(T::try_from(r).ok(), Some(t), "try_from({r:?})");
        assert_eq!(Into::<R>::into(t), r, "into({r:?})");
    }
    for &r in c.invalid {
        assert!((c.new)(r).is_none(), "new accepted {r:?}");
        let err = T::try_from(r).expect_err(&format!("try_from accepted {r:?}"));
        assert!(
            format!("{err:?}").contains(&format!("{r:?}")),
            "the error for {r:?} does not carry it: {err:?}"
        );
        assert!(
            err.to_string().contains(&format!("{r:?}")),
            "the error text for {r:?} does not carry it: {err}"
        );
    }
}

/// Checks the serde form.
///
/// A valid number must be written as the bare number and read back. An invalid one must be refused
/// when read. JSON writes NaN and infinity as `null`, which must be refused too.
///
/// # Panics
///
/// Panics if `valid` or `invalid` is empty, or, naming the number, if the type breaks a rule.
///
/// # Examples
///
/// The standard library's `NonZeroU8` keeps these rules:
///
/// ```
/// use core::num::NonZeroU8;
/// use tutti_test_support::range_contract::{RangeContract, check_range_serde};
///
/// check_range_serde(&RangeContract {
///     new: NonZeroU8::new,
///     get: NonZeroU8::get,
///     valid: &[1, 255],
///     invalid: &[0],
/// });
/// ```
pub fn check_range_serde<T, R>(c: &RangeContract<'_, T, R>)
where
    T: Copy + PartialEq + Debug + Serialize + DeserializeOwned,
    R: Copy + Debug + Serialize,
{
    both_sides(c);
    for &r in c.valid {
        let t = (c.new)(r).unwrap_or_else(|| panic!("new refused valid {r:?}"));
        let json = serde_json::to_string(&t).unwrap();
        assert_eq!(
            json,
            serde_json::to_string(&r).unwrap(),
            "serialises as the bare raw"
        );
        assert_eq!(
            serde_json::from_str::<T>(&json).unwrap(),
            t,
            "serde round trip of {r:?}"
        );
    }
    for &r in c.invalid {
        // JSON writes NaN and infinity as `null`, which must be refused too. A
        // raw that cannot be written at all (a unit refuses NaN) reaches the
        // type as that same `null`.
        let json = serde_json::to_string(&r).unwrap_or_else(|_| "null".to_owned());
        assert!(
            serde_json::from_str::<T>(&json).is_err(),
            "deserialize accepted {r:?}"
        );
    }
}

fn both_sides<T, R>(c: &RangeContract<'_, T, R>) {
    assert!(
        !c.valid.is_empty() && !c.invalid.is_empty(),
        "state both sides of the range"
    );
}
