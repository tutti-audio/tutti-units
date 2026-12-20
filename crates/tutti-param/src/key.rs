use core::marker::PhantomData;

use crate::ParamId;

/// A name for one parameter of the type `D`, with the parameter's unit `U` in the type, so that
/// setting a `Hz` parameter to a `Db` value does not compile.
///
/// Declare one constant per parameter, such as
/// `const CUTOFF: ParamKey<Svf, Hz> = ParamKey::from_name("cutoff")`. A key is `Copy`, `Eq` and
/// `Hash` whatever `D` and `U` are, and holds only the untyped [`ParamId`] ([`id`](Self::id)).
///
/// # Examples
///
/// ```
/// use tutti_param::ParamKey;
/// use tutti_param::ParamId;
/// use tutti_units::Db;
///
/// struct Equalizer;
///
/// impl Equalizer {
///     const GAINS: ParamKey<Equalizer, Db> = ParamKey::from_name("gains");
/// }
///
/// assert_eq!(Equalizer::GAINS.id(), ParamId::from_name("gains"));
/// assert_eq!(Equalizer::GAINS.at(3).id(), ParamId::from_name("gains").at(3));
/// ```
pub struct ParamKey<D: ?Sized, U> {
    id: ParamId,
    marker: PhantomData<fn() -> (*const D, U)>,
}

impl<D: ?Sized, U> ParamKey<D, U> {
    /// Creates the key of the parameter called `name`; its id is [`ParamId::from_name`], at
    /// element 0.
    #[must_use]
    pub const fn from_name(name: &str) -> Self {
        Self {
            id: ParamId::from_name(name),
            marker: PhantomData,
        }
    }

    /// Returns the key of element `index` of an array of parameters, such as band `index` of an
    /// equaliser.
    #[must_use]
    pub const fn at(self, index: u8) -> Self {
        Self {
            id: self.id.at(index),
            marker: PhantomData,
        }
    }

    /// Returns the untyped [`ParamId`] of this key.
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
