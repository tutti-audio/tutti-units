//! [`ParamValue`]: what a param's value is, and how its cell's `f64` stands for it.

use alloc::sync::Arc;
use core::any::{Any, TypeId};

use tutti_units::{Quantity, Unit};

use crate::Stepped;

mod units;

/// How a cell's `f64` stands for the values of one kind of type: the encoding a
/// [`ParamValue`] names.
///
/// [`ByUnit`] is for a [`Unit`] and [`ByStep`] for a [`Stepped`] value; the trait is sealed to
/// them.
pub trait Encoding<T>: sealed::Sealed {
    /// Whether the value is a position on a circle ([`ParamValue::CIRCULAR`]).
    const CIRCULAR: bool;

    /// The value as the `f64` the cell carries.
    fn to_cell(value: T) -> f64;

    /// The value a cell's `f64` stands for: the inverse of [`to_cell`](Self::to_cell), total.
    fn from_cell(cell: f64) -> T;

    /// The value a cell's `f64` stands for when the type accepts it as a write.
    fn from_cell_checked(cell: f64) -> Option<T>;
}

mod sealed {
    pub trait Sealed {}
    impl Sealed for super::ByUnit {}
    impl Sealed for super::ByStep {}
}

/// The [`Encoding`] of a [`Unit`]: the cell holds the unit's raw number, and a write is judged
/// by [`Unit::from_raw_checked`] (a range-checked unit by its own `new`, a plain one by being
/// finite).
#[derive(Clone, Copy, Debug)]
pub struct ByUnit;

impl<U: Unit> Encoding<U> for ByUnit {
    const CIRCULAR: bool = U::CIRCULAR;

    fn to_cell(value: U) -> f64 {
        Quantity::get(value)
    }

    fn from_cell(cell: f64) -> U {
        U::from_raw(cell)
    }

    fn from_cell_checked(cell: f64) -> Option<U> {
        U::from_raw_checked(cell)
    }
}

/// The [`Encoding`] of a [`Stepped`] value: the cell holds the step index.
/// [`from_cell`](Encoding::from_cell) rounds to the nearest step and holds at the last, and
/// [`from_cell_checked`](Encoding::from_cell_checked) accepts a whole step only.
#[derive(Clone, Copy, Debug)]
pub struct ByStep;

impl<S: Stepped> Encoding<S> for ByStep {
    const CIRCULAR: bool = false;

    fn to_cell(value: S) -> f64 {
        f64::from(value.to_step())
    }

    fn from_cell(cell: f64) -> S {
        const { assert!(S::COUNT >= 1) };
        // The nearest step is the floor of `cell + 0.5`. `as` saturates: a NaN or a negative
        // cell is step 0, and `from_step` holds at the last step.
        S::from_step((cell + 0.5) as u32)
    }

    fn from_cell_checked(cell: f64) -> Option<S> {
        const { assert!(S::COUNT >= 1) };
        // A whole number below `COUNT` is exactly a `u32`, and a NaN fails every comparison.
        let step = cell >= 0.0 && cell < f64::from(S::COUNT) && f64::from(cell as u32) == cell;
        step.then(|| S::from_step(cell as u32))
    }
}

/// What a param's value is: a [`Unit`] (a cutoff in `Hz`, a gain in `Db`) or a [`Stepped`]
/// value (a switch, a mode: the cell holds the step index). Both live in the same `f64` cell.
///
/// A `Stepped` type is a `ParamValue` through one blanket impl. A unit is one by an impl that
/// names its [`Encoding`]: this crate writes it for the units a param can be in, and a crate's
/// own unit is one line (`impl ParamValue for MyUnit { type Encoding = ByUnit; }`). Two
/// blanket impls (over `Unit` and over `Stepped`) cannot both exist, since a type may be
/// both as far as coherence can tell.
///
/// ```
/// use tutti_param::ParamValue;
/// use tutti_units::{Hz, Pan};
///
/// assert_eq!(Hz::new(440.0).to_cell(), 440.0);
/// assert_eq!(Pan::from_cell_checked(0.5), Pan::new(0.5));
/// assert_eq!(Pan::from_cell_checked(2.0), None); // the unit refuses the write
/// assert_eq!(Pan::from_cell(2.0), Pan::MAX); // a held cell saturates
/// assert_eq!(<bool as ParamValue>::from_cell(1.0), true);
/// ```
pub trait ParamValue: Copy + PartialEq + Send + Sync + 'static {
    /// How the cell's `f64` stands for this type: [`ByUnit`] or [`ByStep`].
    type Encoding: Encoding<Self>;

    /// Whether the value is a position on a circle (a bearing): a move between two values
    /// takes the shorter way round, and a value past the canonical range wraps. True only for
    /// a unit that lists the `Circular` ability ([`Unit::CIRCULAR`]).
    const CIRCULAR: bool = <Self::Encoding as Encoding<Self>>::CIRCULAR;

    /// The value as the `f64` the param's cell carries: the unit's raw, or the step index.
    #[must_use]
    fn to_cell(self) -> f64 {
        <Self::Encoding as Encoding<Self>>::to_cell(self)
    }

    /// The value a cell's `f64` stands for: the inverse of [`to_cell`](Self::to_cell). It is
    /// the saturating read of a cell already written; every `f64` has a value.
    #[must_use]
    fn from_cell(cell: f64) -> Self {
        <Self::Encoding as Encoding<Self>>::from_cell(cell)
    }

    /// The value a cell's `f64` stands for when the type accepts it, `None` when it refuses: a
    /// range-checked unit by its own `new`, every other unit by being finite, a stepped value
    /// by being a whole step. [`from_cell`](Self::from_cell) is the read of a cell already
    /// written; this is the judgement of a write.
    #[must_use]
    fn from_cell_checked(cell: f64) -> Option<Self> {
        <Self::Encoding as Encoding<Self>>::from_cell_checked(cell)
    }
}

impl<S: Stepped> ParamValue for S {
    type Encoding = ByStep;
}

/// A type that holds a `U` a param is written in, and reads back as one: what a field stores
/// when the app sees the param as `U` (`#[param(as = Db)]` on a field of a range-checked type
/// built over `Db`).
///
/// A `U` holds itself, so every field is a `Held<U>` of its own unit and one path reads and
/// writes them all.
///
/// ```
/// use tutti_param::Held;
/// use tutti_units::Db;
///
/// /// A drive of at least 0 dB.
/// #[derive(Clone, Copy, Debug, PartialEq)]
/// struct Drive(Db);
///
/// impl Held<Db> for Drive {
///     fn held(unit: Db) -> Self {
///         Drive(Db::new(unit.get().max(0.0)))
///     }
///     fn to_unit(self) -> Db {
///         self.0
///     }
/// }
///
/// assert_eq!(Drive::held(Db::new(-6.0)).to_unit(), Db::new(0.0));
/// assert_eq!(<Db as Held<Db>>::held(Db::new(-6.0)), Db::new(-6.0));
/// ```
pub trait Held<U: ParamValue>: Copy {
    /// The value that holds `unit`, as a live value that has no caller to refuse it to: one
    /// out of range is changed, to the nearest the type holds.
    #[must_use]
    fn held(unit: U) -> Self;

    /// The `U` this value holds.
    #[must_use]
    fn to_unit(self) -> U;
}

impl<U: ParamValue> Held<U> for U {
    fn held(unit: U) -> Self {
        unit
    }

    fn to_unit(self) -> U {
        self
    }
}

/// The unit a param's value is in, erased: how code that reaches a param by address names a
/// cell's `f64` as the value of the unit the param is declared in.
///
/// ```
/// use tutti_param::DeclaredUnit;
/// use tutti_units::{Azimuth, Hz, Pan};
///
/// const PAN: DeclaredUnit = DeclaredUnit::of::<Pan>();
/// assert!(PAN.accepts(0.5) && !PAN.accepts(1.5));
/// assert_eq!(PAN.value(0.5).downcast_ref::<Pan>(), Pan::new(0.5).as_ref());
/// assert_ne!(PAN, DeclaredUnit::of::<Hz>());
/// assert!(DeclaredUnit::of::<Azimuth>().is_circular());
/// ```
#[derive(Clone, Copy)]
pub struct DeclaredUnit {
    value: fn(f64) -> Arc<dyn Any + Send + Sync>,
    accepts: fn(f64) -> bool,
    circular: bool,
    /// The unit's type, as a function so `of` stays `const`.
    type_id: fn() -> TypeId,
}

impl DeclaredUnit {
    /// The unit `U`.
    #[must_use]
    pub const fn of<U: ParamValue>() -> Self {
        Self {
            value: |cell| Arc::new(U::from_cell(cell)),
            accepts: |cell| U::from_cell_checked(cell).is_some(),
            circular: U::CIRCULAR,
            type_id: TypeId::of::<U>,
        }
    }

    /// The unit's value for a cell's `f64`: a `U` behind the pointer. Allocates.
    #[must_use]
    pub fn value(self, cell: f64) -> Arc<dyn Any + Send + Sync> {
        (self.value)(cell)
    }

    /// Whether the unit accepts `cell` as a write.
    #[must_use]
    pub fn accepts(self, cell: f64) -> bool {
        (self.accepts)(cell)
    }

    /// Whether the unit is a position on a circle ([`ParamValue::CIRCULAR`]).
    #[must_use]
    pub const fn is_circular(self) -> bool {
        self.circular
    }
}

/// Two declarations of one unit `U`.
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
