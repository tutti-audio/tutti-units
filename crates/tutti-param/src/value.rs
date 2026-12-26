use alloc::sync::Arc;
use core::any::{Any, TypeId};

use tutti_units::{Quantity, Unit};

use crate::Stepped;

mod units;

/// How a [`ParamValue`] type is stored as an `f64`.
///
/// Implemented only by [`ByUnit`] (units) and [`ByStep`] (stepped values); you name one in
/// [`ParamValue::Encoding`].
pub trait Encoding<T>: sealed::Sealed {
    /// Whether the value is an angle ([`ParamValue::CIRCULAR`]).
    const CIRCULAR: bool;

    /// The number of steps, or `None` for a unit.
    const STEP_COUNT: Option<u32>;

    /// The names of the steps ([`Stepped::NAMES`]), empty for a unit.
    const STEP_NAMES: &'static [&'static str];

    /// Returns the `f64` that stores `value`.
    fn to_cell(value: T) -> f64;

    /// Returns the value stored as `cell`, the inverse of [`to_cell`](Self::to_cell). Every
    /// `f64` gives a value: an out-of-range number is clamped.
    fn from_cell(cell: f64) -> T;

    /// Returns the value for `cell`, or `None` if `cell` is not a valid value (for example NaN,
    /// or outside a unit's range).
    fn checked_from_cell(cell: f64) -> Option<T>;
}

mod sealed {
    pub trait Sealed {}
    impl Sealed for super::ByUnit {}
    impl Sealed for super::ByStep {}
}

/// The [`Encoding`] of a [`Unit`]: the cell holds the unit's number, and a value is valid if
/// [`Unit::from_raw_checked`] accepts it (a range-checked unit by its own `new`, a plain one by
/// being finite).
#[derive(Clone, Copy, Debug)]
pub struct ByUnit;

impl<U: Unit> Encoding<U> for ByUnit {
    const CIRCULAR: bool = U::CIRCULAR;
    const STEP_COUNT: Option<u32> = None;
    const STEP_NAMES: &'static [&'static str] = &[];

    fn to_cell(value: U) -> f64 {
        Quantity::get(value)
    }

    fn from_cell(cell: f64) -> U {
        U::from_raw(cell)
    }

    fn checked_from_cell(cell: f64) -> Option<U> {
        U::from_raw_checked(cell)
    }
}

/// The [`Encoding`] of a [`Stepped`] value: the cell holds the step index.
/// [`from_cell`](Encoding::from_cell) rounds to the nearest step and gives the last step for
/// anything past it, and [`checked_from_cell`](Encoding::checked_from_cell) accepts only a whole
/// number that is a step.
#[derive(Clone, Copy, Debug)]
pub struct ByStep;

impl<S: Stepped> Encoding<S> for ByStep {
    const CIRCULAR: bool = false;
    const STEP_COUNT: Option<u32> = Some(S::COUNT);
    const STEP_NAMES: &'static [&'static str] = {
        assert!(S::NAMES.is_empty() || S::NAMES.len() == S::COUNT as usize);
        S::NAMES
    };

    fn to_cell(value: S) -> f64 {
        f64::from(value.to_step())
    }

    fn from_cell(cell: f64) -> S {
        const { assert!(S::COUNT >= 1) };
        // The nearest step is the floor of `cell + 0.5`. `as` saturates: a NaN or a negative
        // cell is step 0, and `from_step` holds at the last step.
        S::from_step((cell + 0.5) as u32)
    }

    fn checked_from_cell(cell: f64) -> Option<S> {
        const { assert!(S::COUNT >= 1) };
        // A whole number below `COUNT` is exactly a `u32`, and a NaN fails every comparison.
        let step = cell >= 0.0 && cell < f64::from(S::COUNT) && f64::from(cell as u32) == cell;
        step.then(|| S::from_step(cell as u32))
    }
}

/// A type that can be stored in a [`Param`](crate::Param): a [`Unit`] from `tutti-units` (a
/// cutoff in `Hz`, a gain in `Db`), or a [`Stepped`] value (a switch, a mode; the cell holds the
/// step index).
///
/// Types that implement [`Stepped`] are `ParamValue`s automatically. To use your own unit as a
/// parameter, add `impl ParamValue for MyUnit { type Encoding = ByUnit; }`; this crate does it
/// for the units of `tutti-units`.
///
/// # Examples
///
/// ```
/// use tutti_param::ParamValue;
/// use tutti_units::{Hz, Pan};
///
/// assert_eq!(Hz::new(440.0).to_cell(), 440.0);
/// assert_eq!(Pan::checked_from_cell(0.5), Pan::new(0.5));
/// assert_eq!(Pan::checked_from_cell(2.0), None); // the unit refuses the write
/// assert_eq!(Pan::from_cell(2.0), Pan::MAX); // a stored cell saturates
/// assert_eq!(<bool as ParamValue>::from_cell(1.0), true);
/// ```
pub trait ParamValue: Copy + PartialEq + Send + Sync + 'static {
    /// How this type is stored as an `f64`: [`ByUnit`] or [`ByStep`].
    type Encoding: Encoding<Self>;

    /// `true` for an angle (such as a compass bearing), where 359 degrees is next to 1 degree.
    /// A move between two such values takes the short way round, and values outside the usual
    /// range wrap. See [`Unit::CIRCULAR`].
    const CIRCULAR: bool = <Self::Encoding as Encoding<Self>>::CIRCULAR;

    /// Returns the `f64` that stores this value: the unit's number, or the step index.
    #[must_use]
    fn to_cell(self) -> f64 {
        <Self::Encoding as Encoding<Self>>::to_cell(self)
    }

    /// Returns the value stored as `cell`, the inverse of [`to_cell`](Self::to_cell). Every
    /// `f64` gives a value: an out-of-range number is clamped to the nearest valid value.
    #[must_use]
    fn from_cell(cell: f64) -> Self {
        <Self::Encoding as Encoding<Self>>::from_cell(cell)
    }

    /// Returns the value for `cell`, or `None` if `cell` is not a valid value: a range-checked
    /// unit accepts what its own `new` accepts, another unit any finite number, and a stepped
    /// value a whole number that is a step. Use it to check a number someone wants to write;
    /// [`from_cell`](Self::from_cell) reads a cell that is already stored.
    #[must_use]
    fn checked_from_cell(cell: f64) -> Option<Self> {
        <Self::Encoding as Encoding<Self>>::checked_from_cell(cell)
    }
}

impl<S: Stepped> ParamValue for S {
    type Encoding = ByStep;
}

/// A description of the unit of a parameter, without the unit as a type parameter: whether an
/// `f64` is a valid value ([`accepts`](Self::accepts)), what value it is
/// ([`value`](Self::value)) and whether the unit is circular
/// ([`is_circular`](Self::is_circular)). Build one with [`DeclaredUnit::new`].
///
/// # Examples
///
/// ```
/// use tutti_param::DeclaredUnit;
/// use tutti_units::{Azimuth, Hz, Pan};
///
/// const PAN: DeclaredUnit = DeclaredUnit::new::<Pan>();
/// assert!(PAN.accepts(0.5) && !PAN.accepts(1.5));
/// assert_eq!(PAN.value(0.5).downcast_ref::<Pan>(), Pan::new(0.5).as_ref());
/// assert_ne!(PAN, DeclaredUnit::new::<Hz>());
/// assert!(DeclaredUnit::new::<Azimuth>().is_circular());
/// ```
#[derive(Clone, Copy)]
pub struct DeclaredUnit {
    value: fn(f64) -> Arc<dyn Any + Send + Sync>,
    accepts: fn(f64) -> bool,
    circular: bool,
    step_count: Option<u32>,
    step_names: &'static [&'static str],
    /// The unit's type, as a function so `new` stays `const`.
    type_id: fn() -> TypeId,
}

impl DeclaredUnit {
    /// Describes the unit `U`.
    #[must_use]
    pub const fn new<U: ParamValue>() -> Self {
        Self {
            value: |cell| Arc::new(U::from_cell(cell)),
            accepts: |cell| U::checked_from_cell(cell).is_some(),
            circular: U::CIRCULAR,
            step_count: <U::Encoding as Encoding<U>>::STEP_COUNT,
            step_names: <U::Encoding as Encoding<U>>::STEP_NAMES,
            type_id: TypeId::of::<U>,
        }
    }

    /// Returns the value that `cell` stands for, as a `U` in an `Arc<dyn Any>`; downcast it with
    /// `downcast_ref::<U>()`. Allocates.
    #[must_use]
    pub fn value(self, cell: f64) -> Arc<dyn Any + Send + Sync> {
        (self.value)(cell)
    }

    /// Returns whether `cell` is a valid value of the unit.
    #[must_use]
    pub fn accepts(self, cell: f64) -> bool {
        (self.accepts)(cell)
    }

    /// Returns the number of steps of a [`Stepped`] value, or `None` for a unit.
    #[must_use]
    pub const fn step_count(self) -> Option<u32> {
        self.step_count
    }

    /// Returns the names of the steps, in order ([`Stepped::NAMES`]). Empty for a unit, and for
    /// steps that are only numbered.
    #[must_use]
    pub const fn step_names(self) -> &'static [&'static str] {
        self.step_names
    }

    /// Returns whether the unit is an angle ([`ParamValue::CIRCULAR`]).
    #[must_use]
    pub const fn is_circular(self) -> bool {
        self.circular
    }
}

// Two descriptions are equal if they describe the same unit type.
impl PartialEq for DeclaredUnit {
    fn eq(&self, other: &Self) -> bool {
        (self.type_id)() == (other.type_id)()
    }
}

impl Eq for DeclaredUnit {}

impl core::fmt::Debug for DeclaredUnit {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("DeclaredUnit")
            .field("circular", &self.circular)
            .finish_non_exhaustive()
    }
}
