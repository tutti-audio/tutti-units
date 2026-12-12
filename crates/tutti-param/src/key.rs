//! [`ParamKey`]: the typed address of a param.

use core::marker::PhantomData;

use tutti_units::ParamId;

/// A param's address in the type `D` that declares it, typed by the unit `U` its value is in.
///
/// A type writes one const per param (`const CUTOFF: ParamKey<Svf, Hz> = ParamKey::from_name("cutoff")`),
/// so a caller names a param by the type's word and the compiler checks the unit of what it
/// writes. The key holds only the [`ParamId`]: it is `Copy`, `Eq` and `Hash` and has no bound on
/// `D` or `U`, and `ParamId` is its erased form ([`id`](Self::id)).
///
/// ```
/// use tutti_param::ParamKey;
/// use tutti_units::{Db, ParamId};
///
/// struct Eq;
///
/// impl Eq {
///     const GAINS: ParamKey<Eq, Db> = ParamKey::from_name("gains");
/// }
///
/// assert_eq!(Eq::GAINS.id(), ParamId::from_name("gains"));
/// assert_eq!(Eq::GAINS.at(3).id(), ParamId::from_name("gains").at(3));
/// ```
pub struct ParamKey<D: ?Sized, U> {
    id: ParamId,
    marker: PhantomData<fn() -> (*const D, U)>,
}

impl<D: ?Sized, U> ParamKey<D, U> {
    /// The key of the param named `name`: its id is [`ParamId::from_name`], at lane 0.
    #[must_use]
    pub const fn from_name(name: &str) -> Self {
        Self {
            id: ParamId::from_name(name),
            marker: PhantomData,
        }
    }

    /// The key of lane `index` of a counted param (an array field's element).
    #[must_use]
    pub const fn at(self, index: u8) -> Self {
        Self {
            id: self.id.at(index),
            marker: PhantomData,
        }
    }

    /// The erased address.
    #[must_use]
    pub const fn id(self) -> ParamId {
        self.id
    }
}

impl<D: ?Sized, U> Clone for ParamKey<D, U> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<D: ?Sized, U> Copy for ParamKey<D, U> {}

impl<D: ?Sized, U> PartialEq for ParamKey<D, U> {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl<D: ?Sized, U> Eq for ParamKey<D, U> {}

impl<D: ?Sized, U> core::hash::Hash for ParamKey<D, U> {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}

impl<D: ?Sized, U> core::fmt::Debug for ParamKey<D, U> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("ParamKey").field(&self.id).finish()
    }
}
