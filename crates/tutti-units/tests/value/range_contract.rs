//! One check that a range-checked type keeps the contract.
//! It names none of this crate's types.

#[cfg(feature = "serde")]
use serde::{Serialize, de::DeserializeOwned};
use std::fmt::Debug;
use std::panic::{AssertUnwindSafe, catch_unwind};

/// What a type's author states: how to build it and which raws it takes.
#[derive(Debug)]
pub(crate) struct RangeContract<'a, T, R> {
    /// The checked constructor.
    pub new: fn(R) -> Option<T>,
    /// The accessor back to the raw.
    pub get: fn(T) -> R,
    /// Present when the type has `of`.
    pub of: Option<fn(R) -> T>,
    /// Raws the type accepts.
    pub valid: &'a [R],
    /// Raws the type refuses.
    pub invalid: &'a [R],
}

/// Checks that a type keeps the range contract.
///
/// For each valid raw, `new`, `get`, `TryFrom`, `Into` and `of` agree. For each
/// invalid raw, `new` is `None`, `TryFrom` errs with an error that carries the
/// raw (its `Debug` shows it) and `of` panics. The serde half is
/// [`check_range_serde`].
///
/// # Panics
///
/// Panics, naming the raw, when the type breaks the contract.
pub(crate) fn check_range_contract<T, R>(c: &RangeContract<'_, T, R>)
where
    T: TryFrom<R> + Into<R> + Copy + PartialEq + Debug,
    R: Copy + Debug + PartialEq,
    <T as TryFrom<R>>::Error: Debug,
{
    both_sides(c);
    for &r in c.valid {
        let t = (c.new)(r).unwrap_or_else(|| panic!("new refused valid {r:?}"));
        assert_eq!((c.get)(t), r, "get(new({r:?}))");
        assert_eq!(T::try_from(r).ok(), Some(t), "try_from({r:?})");
        assert_eq!(Into::<R>::into(t), r, "into({r:?})");
        if let Some(of) = c.of {
            assert_eq!(of(r), t, "of({r:?})");
        }
    }
    for &r in c.invalid {
        assert!((c.new)(r).is_none(), "new accepted {r:?}");
        let err = T::try_from(r).expect_err(&format!("try_from accepted {r:?}"));
        assert!(
            format!("{err:?}").contains(&format!("{r:?}")),
            "the error for {r:?} does not carry it: {err:?}"
        );
        if let Some(of) = c.of {
            assert!(
                catch_unwind(AssertUnwindSafe(|| of(r))).is_err(),
                "of accepted {r:?}"
            );
        }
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
/// Panics, naming the raw, when the type breaks the serde contract.
#[cfg(feature = "serde")]
pub(crate) fn check_range_serde<T, R>(c: &RangeContract<'_, T, R>)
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
