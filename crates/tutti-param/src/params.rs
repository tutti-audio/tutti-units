//! A struct's params as data: [`Params`], its [`Row`]s and their [`Reading`], the typed
//! [`ParamKey`] a struct declares for each and the [`Hosts`] relation that says who takes it.

use core::marker::PhantomData;

use tutti_units::ParamId;

use crate::{DeclaredUnit, ParamValue};

/// A param's address in the struct `D` that declares it, typed by the unit `U` its value is in.
///
/// A struct writes one const per param (`const CUTOFF: ParamKey<Svf, Hz> = ParamKey::of("cutoff")`),
/// so an app names a param by the struct's word and the compiler checks the unit of what it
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
///     const GAINS: ParamKey<Eq, Db> = ParamKey::of("gains");
/// }
///
/// assert_eq!(Eq::GAINS.id(), ParamId::of("gains"));
/// assert_eq!(Eq::GAINS.at(3).id(), ParamId::of("gains").at(3));
/// ```
pub struct ParamKey<D: ?Sized, U> {
    id: ParamId,
    marker: PhantomData<fn() -> (*const D, U)>,
}

impl<D: ?Sized, U> ParamKey<D, U> {
    /// The key of the param named `name`: its id is [`ParamId::of`], at lane 0.
    #[must_use]
    pub const fn of(name: &str) -> Self {
        Self {
            id: ParamId::of(name),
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

/// That a type has the params the struct `D` declares: `T: Hosts<D>` lets a key of `D` address
/// a `T`.
///
/// Every impl is written: a type that carries a `D` (a node built from a config, a node that
/// forwards to an inner one, a wrapper over a hosting node) writes `impl Hosts<D> for T {}`, and
/// so does `D` for itself where a key of `D` addresses a `D`. There is no blanket impl of
/// `Hosts<D> for D`: it overlaps every generic forwarding impl (`impl<N: Hosts<D>, D> Hosts<D>
/// for Wrapper<N>`, `impl<K: Kernel> Hosts<K::Controls> for KernelNode<K>`), because coherence
/// cannot rule out `Wrapper<N> == D` or `KernelNode<K> == K::Controls`.
///
/// Whether a counted param has the index a key names is for the one that resolves the key to
/// say.
///
/// A type that does not host a struct's params does not take its keys:
///
/// ```compile_fail
/// use tutti_param::{Hosts, ParamKey};
/// use tutti_units::Hz;
///
/// struct Osc;
/// struct Gate;
/// fn address<D, U, T: Hosts<D>>(_: &T, _: ParamKey<D, U>) {}
/// address(&Gate, ParamKey::<Osc, Hz>::of("frequency"));
/// ```
pub trait Hosts<D: ?Sized> {}

/// How a param's value reaches the consumer from its cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Read {
    /// The consumer smooths a moved cell: it ramps toward the new value.
    Ramp,
    /// A moved cell lands whole, with no ramp: a param whose ramp is the consumer's own (a
    /// detector's, a makeup's) is not ramped twice.
    Whole,
    /// Read per frame by the consumer, from a control signal it fills in row order. The reader
    /// takes only the cell, the base the member is designed at.
    Fast,
}

/// The values a param accepts: what it does not is read as the last value it accepted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Valid {
    /// Finite values.
    Finite,
    /// Everything but NaN: a ceiling in dB is valid at `+-inf`.
    NotNan,
}

/// What a param does to the ring-out of the processor that reads it: whether the tail depends
/// on it and, if so, where it is longest.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ring {
    /// The tail never reads it: driving it leaves the ring-out as it is.
    Never,
    /// The tail is non-decreasing toward this raw value (the `f64` the cell carries, in the
    /// param's unit), whatever the other params are: the value is the end of the range, or any
    /// value at or past the point the processor clamps it at.
    LongestAt(f64),
    /// The tail reads it and the longest value is not stated: driving it gives the
    /// processor's ceiling.
    Unstated,
}

/// How the consumer reads one param: [`Read`], [`Valid`] and [`Ring`].
///
/// [`RAMP`](Self::RAMP) is a row with no flags; each builder is one flag.
///
/// ```
/// use tutti_param::{Read, Reading, Ring, Valid};
///
/// let drive = Reading::RAMP.whole().not_nan().longest(60.0);
/// assert_eq!(drive.read(), Read::Whole);
/// assert_eq!(drive.valid(), Valid::NotNan);
/// assert_eq!(drive.ring(), Ring::LongestAt(60.0));
/// assert!(drive.accepts(f64::INFINITY) && !drive.accepts(f64::NAN));
/// assert!(!Reading::RAMP.accepts(f64::INFINITY));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reading {
    read: Read,
    valid: Valid,
    ring: Ring,
}

impl Reading {
    /// A param that is ramped, accepts finite values and has no ring-out stated: a row with no
    /// flags.
    pub const RAMP: Self = Self {
        read: Read::Ramp,
        valid: Valid::Finite,
        ring: Ring::Unstated,
    };

    /// As `self`, landing a moved cell whole ([`Read::Whole`]).
    #[must_use]
    pub const fn whole(self) -> Self {
        Self {
            read: Read::Whole,
            ..self
        }
    }

    /// As `self`, read per frame ([`Read::Fast`]).
    #[must_use]
    pub const fn fast(self) -> Self {
        Self {
            read: Read::Fast,
            ..self
        }
    }

    /// As `self`, with the tail never reading the param ([`Ring::Never`]). A param without a
    /// ring flag is read by the tail and [`Ring::Unstated`]: forgetting the flag errs long.
    #[must_use]
    pub const fn no_ring(self) -> Self {
        Self {
            ring: Ring::Never,
            ..self
        }
    }

    /// As `self`, with the tail longest at `raw`, the param's own raw scale
    /// ([`Ring::LongestAt`]).
    #[must_use]
    pub const fn longest(self, raw: f64) -> Self {
        Self {
            ring: Ring::LongestAt(raw),
            ..self
        }
    }

    /// As `self`, accepting everything but NaN ([`Valid::NotNan`]).
    #[must_use]
    pub const fn not_nan(self) -> Self {
        Self {
            valid: Valid::NotNan,
            ..self
        }
    }

    /// How the param reaches the consumer.
    #[must_use]
    pub const fn read(self) -> Read {
        self.read
    }

    /// Which values the param accepts.
    #[must_use]
    pub const fn valid(self) -> Valid {
        self.valid
    }

    /// What the param does to the ring-out.
    #[must_use]
    pub const fn ring(self) -> Ring {
        self.ring
    }

    /// Whether the param takes `cell`.
    #[must_use]
    pub const fn accepts(self, cell: f64) -> bool {
        match self.valid {
            Valid::Finite => cell.is_finite(),
            Valid::NotNan => !cell.is_nan(),
        }
    }
}

/// One cell of a [`Params`] struct: its name, its [`ParamId`], the unit its value is in and how
/// it is read.
///
/// ```
/// use tutti_param::{DeclaredUnit, Reading, Row};
/// use tutti_units::{Hz, ParamId};
///
/// const CUTOFF: Row = Row::new("cutoff", ParamId::of("cutoff"), DeclaredUnit::of::<Hz>(), Reading::RAMP);
/// assert_eq!(CUTOFF.name(), "cutoff");
/// assert_eq!(CUTOFF.unit(), DeclaredUnit::of::<Hz>());
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Row {
    name: &'static str,
    id: ParamId,
    unit: DeclaredUnit,
    reading: Reading,
}

impl Row {
    /// A row. The rows of a counted param share a `name` and have the lanes of one id.
    #[must_use]
    pub const fn new(
        name: &'static str,
        id: ParamId,
        unit: DeclaredUnit,
        reading: Reading,
    ) -> Self {
        Self {
            name,
            id,
            unit,
            reading,
        }
    }

    /// The param's name: the string its id is the hash of.
    #[must_use]
    pub const fn name(self) -> &'static str {
        self.name
    }

    /// The param's address.
    #[must_use]
    pub const fn id(self) -> ParamId {
        self.id
    }

    /// The unit the param's value is in.
    #[must_use]
    pub const fn unit(self) -> DeclaredUnit {
        self.unit
    }

    /// How the param is read.
    #[must_use]
    pub const fn reading(self) -> Reading {
        self.reading
    }
}

/// The ids a [`Params`] struct declares, as a tree: its own fields' ids and the tree of each
/// part it flattens in. A counted field is one id, and its lanes share the hash.
///
/// What a declaration asserts in a `const`: [`is_distinct`](Self::is_distinct) is false when two
/// ids anywhere in the tree [collide](ParamId::collides). A tree rather than a flat list because
/// a struct that flattens a generic part cannot concatenate that part's ids in a `const`.
///
/// ```
/// use tutti_param::Ids;
/// use tutti_units::ParamId;
///
/// const INNER: Ids = Ids::new(&[ParamId::of("decay")], &[]);
/// const OUTER: Ids = Ids::new(&[ParamId::of("mix")], &[INNER]);
/// const _: () = assert!(OUTER.is_distinct());
/// const CLASH: Ids = Ids::new(&[ParamId::of("decay")], &[INNER]);
/// assert!(!CLASH.is_distinct());
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Ids {
    own: &'static [ParamId],
    parts: &'static [Ids],
}

impl Ids {
    /// The ids of a struct's own fields and of its flattened parts.
    #[must_use]
    pub const fn new(own: &'static [ParamId], parts: &'static [Ids]) -> Self {
        Self { own, parts }
    }

    /// Whether no two ids in the tree [collide](ParamId::collides).
    #[must_use]
    pub const fn is_distinct(&self) -> bool {
        let mut i = 0;
        while i < self.own.len() {
            let mut j = i + 1;
            while j < self.own.len() {
                if self.own[i].collides(self.own[j]) {
                    return false;
                }
                j += 1;
            }
            let mut p = 0;
            while p < self.parts.len() {
                if self.parts[p].has_hash_of(self.own[i]) {
                    return false;
                }
                p += 1;
            }
            i += 1;
        }
        let mut p = 0;
        while p < self.parts.len() {
            if !self.parts[p].is_distinct() {
                return false;
            }
            let mut q = p + 1;
            while q < self.parts.len() {
                if self.parts[p].shares_a_hash_with(&self.parts[q]) {
                    return false;
                }
                q += 1;
            }
            p += 1;
        }
        true
    }

    /// Whether any id in the tree collides with `id`.
    const fn has_hash_of(&self, id: ParamId) -> bool {
        let mut i = 0;
        while i < self.own.len() {
            if self.own[i].collides(id) {
                return true;
            }
            i += 1;
        }
        let mut p = 0;
        while p < self.parts.len() {
            if self.parts[p].has_hash_of(id) {
                return true;
            }
            p += 1;
        }
        false
    }

    /// Whether any id in this tree collides with an id in `other`'s.
    const fn shares_a_hash_with(&self, other: &Ids) -> bool {
        let mut i = 0;
        while i < self.own.len() {
            if other.has_hash_of(self.own[i]) {
                return true;
            }
            i += 1;
        }
        let mut p = 0;
        while p < self.parts.len() {
            if self.parts[p].shares_a_hash_with(other) {
                return true;
            }
            p += 1;
        }
        false
    }
}

/// A struct whose fields are params, described as data: a table of [`Row`]s and the
/// conversion of the struct to and from the `f64` cells those rows name.
///
/// The struct holds the params' values and the *structure* around them (a band count, a mode
/// that is no param). A row is a cell of the flattened struct: a plain field is one row, an
/// array field is one row per element (lanes `0..N` of one id), and a flattened part
/// contributes its own rows. [`put`](Self::put) writes a cell over the struct as it is, so the
/// structure fields stay and a value assembled from cells starts from a template.
///
/// Nothing here names a graph: a consumer turns the rows into ports, cells and a reader. The
/// trait is written by `#[derive(Params)]` in tutti; a hand impl follows the same contract.
///
/// ```
/// use tutti_param::{DeclaredUnit, Ids, ParamKey, Params, Reading, Row};
/// use tutti_units::{Hz, ParamId};
///
/// #[derive(Clone, Copy, Debug, PartialEq)]
/// struct Tone {
///     frequency: Hz,
/// }
///
/// impl Tone {
///     const FREQUENCY: ParamKey<Tone, Hz> = ParamKey::of("frequency");
/// }
///
/// impl Params for Tone {
///     const ROWS: usize = 1;
///     const IDS: Ids = Ids::new(&[Self::FREQUENCY.id()], &[]);
///
///     fn row(i: usize) -> Row {
///         assert_eq!(i, 0);
///         Row::new("frequency", Self::FREQUENCY.id(), DeclaredUnit::of::<Hz>(), Reading::RAMP)
///     }
///     fn live(&self) -> usize {
///         1
///     }
///     fn cell(&self, i: usize) -> f64 {
///         assert_eq!(i, 0);
///         self.frequency.get()
///     }
///     fn put(&mut self, i: usize, cell: f64) {
///         assert_eq!(i, 0);
///         self.frequency = Hz::new(cell);
///     }
/// }
///
/// let mut tone = Tone { frequency: Hz::new(440.0) };
/// tone.put(0, 880.0);
/// assert_eq!(tone.cell(0), 880.0);
/// ```
pub trait Params: Copy + PartialEq {
    /// How many cells the struct has at full width: every element of every array field, every
    /// row of every flattened part.
    const ROWS: usize;

    /// The ids the struct declares ([`Ids`]), for a `const` check that no two collide.
    const IDS: Ids;

    /// The row of cell `i`, for `i < ROWS`. A table: every call for one `i` answers the same.
    ///
    /// # Panics
    ///
    /// When `i >= ROWS`.
    #[must_use]
    fn row(i: usize) -> Row;

    /// How many of the rows, from the first, are live in this value: a graphic EQ's band count
    /// bounds its gain rows. At most [`ROWS`](Self::ROWS); `cell` and `put` answer every row,
    /// live or not.
    #[must_use]
    fn live(&self) -> usize;

    /// The cell `i` holds, for `i < ROWS`: the value as the `f64` of its [`DeclaredUnit`].
    ///
    /// # Panics
    ///
    /// When `i >= ROWS`.
    #[must_use]
    fn cell(&self, i: usize) -> f64;

    /// Writes cell `i` over this value, for `i < ROWS`: the value is the template, and its
    /// structure fields stay. A cell the unit would refuse is read as
    /// [`ParamValue::from_cell`] reads it (saturated).
    ///
    /// # Panics
    ///
    /// When `i >= ROWS`.
    fn put(&mut self, i: usize, cell: f64);
}

/// A [`ParamValue`] row of unit `U` for a hand `Params` impl: the unit's row with no flags.
impl Row {
    /// The row of `name` in the unit `U`, id `ParamId::of(name)` and [`Reading::RAMP`].
    #[must_use]
    pub const fn of<U: ParamValue>(name: &'static str) -> Self {
        Self::new(
            name,
            ParamId::of(name),
            DeclaredUnit::of::<U>(),
            Reading::RAMP,
        )
    }
}
