//! Checks that a range-checked type (one whose constructor returns `None` for a value it cannot
//! hold) keeps the contract: [`check_range_contract`] for the constructor and conversions,
//! [`check_range_serde`] for the serde form. They name none of the types they check: a crate
//! states, for its own type, how to build it and which raws (the plain numbers the type wraps)
//! it takes and refuses.

use serde::{Serialize, de::DeserializeOwned};
use std::fmt::Debug;

/// A type's constructor and accessor, with a list of raw values it should accept and a list it
/// should refuse, as input to [`check_range_contract`] and [`check_range_serde`].
#[derive(Debug)]
pub struct RangeContract<'a, T, R> {
    /// The checked constructor: returns `None` for a raw the type cannot hold.
    pub new: fn(R) -> Option<T>,
    /// The accessor that returns the raw the type wraps.
    pub get: fn(T) -> R,
    /// Values of the raw type that `new` must accept.
    pub valid: &'a [R],
    /// Values of the raw type that `new` must refuse.
    pub invalid: &'a [R],
}

/// Checks the constructor and conversions of a range-checked type.
///
/// For each valid raw, `new`, `get`, `TryFrom`, and `Into` agree. For each
/// invalid raw, `new` is `None`, `TryFrom` errs with an error that carries the
/// raw (its `Debug` and its `Display` show it). The serde half is
/// [`check_range_serde`].
///
/// # Examples
///
/// ```
/// use tutti_test_support::range_contract::{RangeContract, check_range_contract};
///
/// // A percentage from 0 to 100.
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
///
/// # Panics
///
/// Panics if `valid` or `invalid` is empty, or, naming the raw, if the type breaks the
/// contract.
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

/// Checks that the type's serde form is its range.
///
/// For each valid raw, the value serialises as the bare raw and deserialises
/// back to itself. For each invalid raw, deserialising refuses. NaN and
/// infinity reach serde as JSON `null`, and so does a raw whose own
/// serialisation refuses it (a NaN unit).
///
/// # Panics
///
/// Panics if `valid` or `invalid` is empty, or, naming the raw, if the type breaks the serde
/// contract.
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
