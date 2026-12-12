//! [`ParamId`], the id a plugin format gives one of its parameters.

/// A plugin-chosen parameter id: VST3 `ParamID`, CLAP `clap_id`, AU
/// `AudioUnitParameterID`.
///
/// **Opaque.** The number is chosen by the plugin and is meaningful only
/// against the instance that reported it — plenty of plugins derive it from a
/// hash of the parameter name. It is not an index, not dense, not ordered, and
/// two plugins may use the same number for unrelated parameters.
///
/// That is the whole reason this is a newtype rather than a `u32`: the type has
/// no algebra, deliberately. There is no `Add`, no `From<usize>`, no `Step`, so
/// `id + 1` and `for id in 0..n` do not compile. A `u32` in a struct field
/// invites exactly those.
///
/// VST2's parameter has no id of its own, only a position in `[0, numParams)`,
/// and that position is what its `ParamId` carries (the host converts at its boundary). The type's algebra is still absent for it: a caller holding a
/// `ParamId` does not know which format it came from, and must not rely on the
/// position.
///
/// [`Ord`] is derived and is arbitrary-but-total, for map keys and binary
/// search only (AU's parameter-bounds table sorts by it on the load path). A
/// comparison between two ids carries no meaning about the parameters; do not
/// read one as "earlier" or "lower".
///
/// Serializes as the bare `u32` it wraps — conversion happens where a format's
/// number enters, via [`new`](Self::new) / [`get`](Self::get).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(transparent)
)]
pub struct ParamId(u32);

impl ParamId {
    /// Wraps a format-native parameter id.
    ///
    /// The absent algebra is the point, so it is pinned here rather than only
    /// asserted in the type's docs — each of these is a way a `u32` field
    /// invites treating an opaque id as a position:
    ///
    /// ```compile_fail
    /// # use tutti_units::ParamId;
    /// let id = ParamId::new(3);
    /// let _ = id + ParamId::new(1);
    /// ```
    /// ```compile_fail
    /// # use tutti_units::ParamId;
    /// for _id in ParamId::new(0)..ParamId::new(4) {}
    /// ```
    /// ```compile_fail
    /// # use tutti_units::ParamId;
    /// let params = ["a", "b"];
    /// let _ = params[ParamId::new(0)];
    /// ```
    /// ```compile_fail
    /// # use tutti_units::ParamId;
    /// // Id 0 is a real id (VST2's first parameter): there is no default to hold it by accident.
    /// let _ = ParamId::default();
    /// ```
    /// ```compile_fail
    /// # use tutti_units::ParamId;
    /// // A count is not an id: no `From<usize>` to make enumerate() fit.
    /// let _: ParamId = 0usize.into();
    /// ```
    ///
    /// What *does* compile is the deliberate crossing at a format boundary:
    ///
    /// ```
    /// # use tutti_units::ParamId;
    /// let id = ParamId::new(0x4000_0001);
    /// assert_eq!(id.get(), 0x4000_0001);
    /// ```
    #[must_use]
    pub const fn new(id: u32) -> Self {
        Self(id)
    }

    /// Returns the underlying number, for handing back to the format that
    /// issued it.
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }
}

impl core::fmt::Display for ParamId {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.0)
    }
}
