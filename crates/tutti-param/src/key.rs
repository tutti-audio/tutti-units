use core::marker::PhantomData;

use crate::ParamId;

/// The name of one parameter, with its owner and unit in the type.
///
/// Setting a `Hz` parameter to a `Db` value through its key does not compile. Declare one
/// constant per parameter. `D` is the type that has the parameter, and `U` is its unit.
///
/// A key is `Copy`, `Eq` and `Hash` whatever `D` and `U` are. It stores only a [`ParamId`].
///
/// # Examples
///
/// The key of an equalizer's band levels:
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
    /// Creates the key of the parameter called `name`.
    ///
    /// Its id is [`ParamId::from_name`], at member 0.
    ///
    /// See [`ParamKey`](Self#examples) for an example.
    #[must_use]
    pub const fn from_name(name: &str) -> Self {
        Self {
            id: ParamId::from_name(name),
            marker: PhantomData,
        }
    }

    /// Returns the key of member `index` of a group, such as one band of an equalizer.
    ///
    /// [`ParamKey`](Self#examples) shows it.
    #[must_use]
    pub const fn at(self, index: u8) -> Self {
        Self {
            id: self.id.at(index),
            marker: PhantomData,
        }
    }

    /// Returns the [`ParamId`] of this key.
    ///
    /// See [`ParamKey`](Self#examples) for an example.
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
