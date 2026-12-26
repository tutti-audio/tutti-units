use alloc::sync::Arc;
use core::any::{Any, TypeId};

use tutti_units::{Quantity, Unit};

use crate::Stepped;

mod units;

/// The way a [`ParamValue`] type is stored as an `f64`.
///
/// The two implementations are [`ByUnit`] and [`ByStep`], and there can be no others. You name
/// one of them in [`ParamValue::Encoding`].
pub trait Encoding<T>: sealed::Sealed {
    /// Whether the value is an angle ([`ParamValue::CIRCULAR`]).
    const CIRCULAR: bool;

    /// The number of steps, or `None` for a unit.
    const STEP_COUNT: Option<u32>;

    /// The names of the steps ([`Stepped::NAMES`]), empty for a unit.
    const STEP_NAMES: &'static [&'static str];

    /// Returns the number that stores `value`.
    fn to_cell(value: T) -> f64;

    /// Returns the value stored as `cell`.
    ///
    /// It is the inverse of [`to_cell`](Self::to_cell) and accepts every `f64`, as
    /// [`ParamValue::from_cell`] describes.
    fn from_cell(cell: f64) -> T;

    /// Returns the value for `cell`, or `None` if `cell` is not a valid value.
    fn checked_from_cell(cell: f64) -> Option<T>;
}

mod sealed {
    pub trait Sealed {}
    impl Sealed for super::ByUnit {}
    impl Sealed for super::ByStep {}
}

/// Stores a [`Unit`] as its number.
///
/// A unit with a range accepts what its own `new` accepts. Any other unit accepts every finite
/// number.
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

/// Stores a [`Stepped`] value as the number of its step.
///
/// Reading rounds to the nearest step and gives the last step for anything past it. A checked
/// read accepts only a whole number that is a step.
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

/// A type that a [`Param`](crate::Param) can hold.
///
/// It is either a [`Unit`] from `tutti-units`, such as a cutoff in `Hz`, or a [`Stepped`] value,
/// such as a switch or a mode. Every `Stepped` type is a `ParamValue` already, and so are the
/// units of `tutti-units`.
///
/// For a unit of your own, write `impl ParamValue for MyUnit { type Encoding = ByUnit; }`.
///
/// # Examples
///
/// A value becomes a number and comes back:
///
/// ```
/// use tutti_param::ParamValue;
/// use tutti_units::Hz;
///
/// assert_eq!(Hz::new(440.0).to_cell(), 440.0);
/// assert_eq!(<bool as ParamValue>::from_cell(1.0), true);
/// ```
///
/// A *pan* (the left to right position of a sound) has a range, so a number outside it is treated
/// in one of two ways:
///
/// ```
/// use tutti_param::ParamValue;
/// use tutti_units::Pan;
///
/// assert_eq!(Pan::checked_from_cell(0.5), Pan::new(0.5));
/// assert_eq!(Pan::checked_from_cell(2.0), None); // checking refuses it
/// assert_eq!(Pan::from_cell(2.0), Pan::MAX); // reading limits it
/// ```
pub trait ParamValue: Copy + PartialEq + Send + Sync + 'static {
    /// The way this type is stored: [`ByUnit`] or [`ByStep`].
    type Encoding: Encoding<Self>;

    /// `true` for an angle, such as a compass direction.
    ///
    /// 359 degrees is next to 1 degree, so a move between two angles takes the short way round, and
    /// numbers past the usual range wrap. See [`Unit::CIRCULAR`].
    const CIRCULAR: bool = <Self::Encoding as Encoding<Self>>::CIRCULAR;

    /// Returns the number that stores this value: the unit's number, or the step.
    #[must_use]
    fn to_cell(self) -> f64 {
        <Self::Encoding as Encoding<Self>>::to_cell(self)
    }

    /// Returns the value that the stored number `cell` stands for.
    ///
    /// It is the inverse of [`to_cell`](Self::to_cell) and accepts every `f64`. A unit with a range
    /// limits the number to its range. A unit without one keeps it as it is, even NaN. A stepped
    /// value takes the nearest step.
    #[must_use]
    fn from_cell(cell: f64) -> Self {
        <Self::Encoding as Encoding<Self>>::from_cell(cell)
    }

    /// Returns the value for `cell`, or `None` if `cell` is not a valid value.
    ///
    /// Use it on a number that someone wants to write. A unit with a range accepts what its own
    /// `new` accepts, and any other unit accepts a finite number. A stepped value accepts a whole
    /// number that is a step.
    #[must_use]
    fn checked_from_cell(cell: f64) -> Option<Self> {
        <Self::Encoding as Encoding<Self>>::checked_from_cell(cell)
    }
}

impl<S: Stepped> ParamValue for S {
    type Encoding = ByStep;
}

/// The unit of a parameter, as a value instead of a type.
///
/// Code that holds parameters of different units uses it to check and read their numbers.
///
/// # Examples
///
/// Asking what a pan accepts:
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
///
/// A stepped value has a number of steps and their names; a unit has neither:
///
/// ```
/// use tutti_param::{DeclaredUnit, Stepped};
/// use tutti_units::Hz;
///
/// #[derive(Clone, Copy, Debug, PartialEq, Stepped)]
/// enum Wave {
///     Sine,
///     Saw,
/// }
///
/// let wave = DeclaredUnit::new::<Wave>();
/// assert_eq!(wave.step_count(), Some(2));
/// assert_eq!(wave.step_names(), ["Sine", "Saw"]);
/// assert_eq!(DeclaredUnit::new::<Hz>().step_count(), None);
/// assert!(DeclaredUnit::new::<Hz>().step_names().is_empty());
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
    /// Creates the description of the unit `U`.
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

    /// Returns the value that `cell` stands for, as a `U` inside an `Arc<dyn Any>`.
    ///
    /// Get at it with `downcast_ref::<U>()`. Allocates.
    ///
    /// See [`DeclaredUnit`](Self#examples) for an example.
    #[must_use]
    pub fn value(self, cell: f64) -> Arc<dyn Any + Send + Sync> {
        (self.value)(cell)
    }

    /// Returns `true` if `cell` is a valid value of the unit.
    ///
    /// See [`DeclaredUnit`](Self#examples) for an example.
    #[must_use]
    pub fn accepts(self, cell: f64) -> bool {
        (self.accepts)(cell)
    }

    /// Returns the number of steps of a [`Stepped`] value, or `None` for a unit.
    ///
    /// See [`DeclaredUnit`](Self#examples) for an example.
    #[must_use]
    pub const fn step_count(self) -> Option<u32> {
        self.step_count
    }

    /// Returns the names of the steps in order ([`Stepped::NAMES`]).
    ///
    /// It is empty for a unit, and for steps that are only numbered.
    ///
    /// See [`DeclaredUnit`](Self#examples) for an example.
    #[must_use]
    pub const fn step_names(self) -> &'static [&'static str] {
        self.step_names
    }

    /// Returns `true` if the unit is an angle ([`ParamValue::CIRCULAR`]).
    ///
    /// See [`DeclaredUnit`](Self#examples) for an example.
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
