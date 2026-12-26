use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write;

use crate::{DeclaredUnit, Param, ParamCell, ParamValue};

/// A struct that can list its parameters by name.
///
/// Use it in code that does not know the struct: a generic editor, automation, or saving a
/// project. You rarely write it by hand. Derive it for a struct whose fields are [`Param`]s.
///
/// # Examples
///
/// A channel strip with a filter and one send level:
///
/// ```
/// use core::sync::atomic::Ordering;
///
/// use tutti_param::{Controls, Param, Stepped};
/// use tutti_units::{Db, Hz};
///
/// #[derive(Clone, Copy, Debug, PartialEq, Stepped)]
/// enum Shape {
///     LowPass,
///     HighPass,
/// }
///
/// #[derive(Controls)]
/// struct FilterControls {
///     cutoff: Param<Hz>,
///     shape: Param<Shape>,
/// }
///
/// #[derive(Controls)]
/// struct StripControls {
///     filter: FilterControls,
///     sends: Vec<Param<Db>>,
///     #[controls(skip)]
///     peak: f32,
/// }
///
/// let strip = StripControls {
///     filter: FilterControls {
///         cutoff: Param::new(Hz::new(1_000.0)),
///         shape: Param::new(Shape::LowPass),
///     },
///     sends: vec![Param::new(Db::UNITY)],
///     peak: 0.0,
/// };
///
/// let params = strip.params();
/// let names: Vec<_> = params.iter().map(|param| param.name()).collect();
/// assert_eq!(names, ["filter.cutoff", "filter.shape", "sends.0"]);
/// assert_eq!(params[1].unit().step_names(), ["LowPass", "HighPass"]);
///
/// params[0].cell().store(300.0, Ordering::Release);
/// assert_eq!(strip.filter.cutoff.load(), Hz::new(300.0));
/// ```
///
/// # How names are made
///
/// A parameter has the name of its field. A field can also hold more `Controls`: a struct that
/// derives it, an array, a `Vec`, a `Box` or an `Option`. The name is then a path with dots, such
/// as `filter.cutoff` or `bands.0.level`. A `Box` and an `Option` add nothing to the path.
///
/// In an enum, the variant is part of the path, in snake case. The parameter of `Rate(Param<Hz>)`
/// is called `rate`, and that of `Free { rate: Param<Hz> }` is called `free.rate`.
///
/// # Fields that are not parameters
///
/// Every field has to implement `Controls`, so a new parameter cannot be forgotten. Mark a field
/// that is not one, such as a meter, with `#[controls(skip)]`. Without the mark this does not
/// compile:
///
/// ```compile_fail,E0277
/// use tutti_param::{Controls, Param};
/// use tutti_units::Db;
///
/// #[derive(Controls)]
/// struct MeterControls {
///     level: Param<Db>,
///     peak: f32,
/// }
/// ```
///
/// # Real-time use
///
/// Listing the parameters allocates, so do not do it in the audio callback.
#[diagnostic::on_unimplemented(
    message = "`{Self}` has no parameters to list",
    note = "implement or derive `Controls` for it, or mark the field with `#[controls(skip)]`"
)]
pub trait Controls {
    /// Adds the parameters of `self` to `list`.
    ///
    /// The derive writes this method. To read the parameters, call [`params`](Self::params).
    fn list(&self, list: &mut ParamList);

    /// Returns all parameters, in the order of the fields.
    #[must_use]
    fn params(&self) -> Vec<NamedParam> {
        let mut list = ParamList {
            path: String::new(),
            params: Vec::new(),
        };
        self.list(&mut list);
        list.params
    }
}

impl<V: ParamValue> Controls for Param<V> {
    fn list(&self, list: &mut ParamList) {
        list.params.push(NamedParam {
            name: list.path.clone(),
            unit: DeclaredUnit::new::<V>(),
            cell: self.to_cell(),
        });
    }
}

/// The name of an element is its index.
impl<C: Controls> Controls for [C] {
    fn list(&self, list: &mut ParamList) {
        let mut name = String::new();
        for (index, controls) in self.iter().enumerate() {
            name.clear();
            write!(name, "{index}").expect("a `String` takes any text");
            list.field(&name, controls);
        }
    }
}

impl<C: Controls, const N: usize> Controls for [C; N] {
    fn list(&self, list: &mut ParamList) {
        self.as_slice().list(list);
    }
}

impl<C: Controls> Controls for Vec<C> {
    fn list(&self, list: &mut ParamList) {
        self.as_slice().list(list);
    }
}

impl<C: Controls + ?Sized> Controls for Box<C> {
    fn list(&self, list: &mut ParamList) {
        (**self).list(list);
    }
}

/// `None` has no parameters.
impl<C: Controls> Controls for Option<C> {
    fn list(&self, list: &mut ParamList) {
        if let Some(controls) = self {
            controls.list(list);
        }
    }
}

/// The list that [`Controls::list`] adds parameters to.
#[derive(Debug)]
pub struct ParamList {
    /// The name of the controls being listed, empty for the outermost ones.
    path: String,
    params: Vec<NamedParam>,
}

impl ParamList {
    /// Adds the parameters of a field, with `name` in front of their own names.
    ///
    /// `name` should not contain a dot, since a dot separates the parts of a path.
    ///
    /// # Examples
    ///
    /// A hand-written [`Controls`], for a struct the derive cannot describe:
    ///
    /// ```
    /// use tutti_param::{Controls, Param, ParamList};
    /// use tutti_units::Db;
    ///
    /// struct Mixer {
    ///     main: Param<Db>,
    /// }
    ///
    /// impl Controls for Mixer {
    ///     fn list(&self, list: &mut ParamList) {
    ///         list.field("master", &self.main);
    ///     }
    /// }
    ///
    /// let mixer = Mixer { main: Param::new(Db::UNITY) };
    /// assert_eq!(mixer.params()[0].name(), "master");
    /// ```
    pub fn field<C: Controls + ?Sized>(&mut self, name: &str, controls: &C) {
        let len = self.path.len();
        if len > 0 {
            self.path.push('.');
        }
        self.path.push_str(name);
        controls.list(self);
        self.path.truncate(len);
    }
}

/// One parameter found by [`Controls`]: its name, unit and value.
///
/// It shares the value of the [`Param`] it was made from.
#[derive(Clone, Debug)]
pub struct NamedParam {
    name: String,
    unit: DeclaredUnit,
    cell: ParamCell,
}

impl NamedParam {
    /// Returns the name, a path with dots such as `filter.cutoff`.
    ///
    /// It is empty if you listed a single [`Param`] instead of a struct.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the unit of the value.
    #[must_use]
    pub fn unit(&self) -> DeclaredUnit {
        self.unit
    }

    /// Returns the shared value as a number.
    #[must_use]
    pub fn cell(&self) -> &ParamCell {
        &self.cell
    }
}
