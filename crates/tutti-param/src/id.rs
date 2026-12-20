//! `ParamId`.

/// The identifier a plugin gives one of its parameters.
///
/// It is the number the plugin format uses (VST3 `ParamID`, CLAP `clap_id`, AU
/// `AudioUnitParameterID`), or one made from a name with [`from_name`](Self::from_name). The
/// number has no meaning outside the plugin that issued it: ids need not be consecutive or
/// sorted, and two plugins may use the same number for unrelated parameters. A format that has
/// only a position in `0..count` (VST2) is carried by that position.
///
/// # Arithmetic
///
/// `ParamId` has no arithmetic, no `Default` and no `From<usize>`, so `id + 1` and
/// `for id in 0..n` do not compile; the examples of [`new`](Self::new) show each. Its `Ord`
/// exists so that ids can be keys of a map or a sorted list; it says nothing about the
/// parameters.
///
/// With the `serde` feature it serializes as the `u32` it wraps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(transparent)
)]
pub struct ParamId(u32);

impl ParamId {
    /// Creates a `ParamId` from the number a plugin format uses for a parameter.
    ///
    /// # Examples
    ///
    /// Each of these is a way a plain `u32` invites treating an id as a position, and none
    /// compiles for a `ParamId`:
    ///
    /// ```compile_fail
    /// # use tutti_param::ParamId;
    /// let id = ParamId::new(3);
    /// let _ = id + ParamId::new(1);
    /// ```
    /// ```compile_fail
    /// # use tutti_param::ParamId;
    /// for _id in ParamId::new(0)..ParamId::new(4) {}
    /// ```
    /// ```compile_fail
    /// # use tutti_param::ParamId;
    /// let params = ["a", "b"];
    /// let _ = params[ParamId::new(0)];
    /// ```
    /// ```compile_fail
    /// # use tutti_param::ParamId;
    /// // Id 0 is a real id (VST2's first parameter): there is no default to hold it by accident.
    /// let _ = ParamId::default();
    /// ```
    /// ```compile_fail
    /// # use tutti_param::ParamId;
    /// // A count is not an id: no `From<usize>` to make enumerate() fit.
    /// let _: ParamId = 0usize.into();
    /// ```
    ///
    /// What does compile is creating an id from a format's number, and reading it back:
    ///
    /// ```
    /// # use tutti_param::ParamId;
    /// let id = ParamId::new(0x4000_0001);
    /// assert_eq!(id.get(), 0x4000_0001);
    /// ```
    #[must_use]
    pub const fn new(id: u32) -> Self {
        Self(id)
    }

    /// Returns the number, to give back to the plugin format that issued it.
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }
}

impl ParamId {
    /// Creates an id from a name, so that the same name always gives the same id.
    ///
    /// The name is hashed with FNV-1a (32 bit, offset basis `0x811c9dc5`, prime `0x01000193`)
    /// over its UTF-8 bytes, and the hash is xor-folded to 24 bits (`h >> 24 ^ h & 0xffffff`).
    /// The id is that 24-bit hash in the upper bits and zero in the low 8 bits;
    /// [`at`](Self::at) sets the low bits.
    ///
    /// The function never changes, because a saved id is this number. Different names can give
    /// the same hash: use [`collides`](Self::collides) to check, for example in a `const`.
    ///
    /// ```
    /// use tutti_param::ParamId;
    ///
    /// const CUTOFF: ParamId = ParamId::from_name("cutoff");
    /// assert_eq!(CUTOFF.get(), 0x62f1_4b00);
    /// assert_eq!(ParamId::from_name("gain").at(3).get(), 0x5426_e503);
    /// ```
    #[must_use]
    pub const fn from_name(name: &str) -> Self {
        let bytes = name.as_bytes();
        let mut hash: u32 = 0x811c_9dc5;
        let mut i = 0;
        while i < bytes.len() {
            hash ^= bytes[i] as u32;
            hash = hash.wrapping_mul(0x0100_0193);
            i += 1;
        }
        Self(((hash >> 24) ^ (hash & 0x00ff_ffff)) << 8)
    }

    /// Returns this id with its low 8 bits set to `index`, to name the `index`th member of a
    /// group of parameters that share a name.
    ///
    /// ```
    /// use tutti_param::ParamId;
    ///
    /// let gains = ParamId::from_name("gains");
    /// assert_eq!(gains.at(0), gains);
    /// assert_eq!(gains.at(30).get() & 0xff, 30);
    /// assert_eq!(gains.at(30).get() >> 8, gains.get() >> 8);
    /// ```
    #[must_use]
    pub const fn at(self, index: u8) -> Self {
        Self((self.0 & !0xff) | index as u32)
    }

    /// Returns `true` if both ids have the same upper 24 bits, so that an id made from one name
    /// with [`at`](Self::at) can equal an id made from the other.
    ///
    /// Use it to check ids made by [`from_name`](Self::from_name); in a `const` assertion, a
    /// collision is a compile error.
    ///
    /// ```
    /// use tutti_param::ParamId;
    ///
    /// const _: () = assert!(!ParamId::from_name("cutoff").collides(ParamId::from_name("gain")));
    /// assert!(ParamId::from_name("cutoff").collides(ParamId::from_name("cutoff").at(7)));
    /// ```
    ///
    /// A pair that collides fails to compile:
    ///
    /// ```compile_fail
    /// use tutti_param::ParamId;
    ///
    /// const _: () = assert!(!ParamId::from_name("same").collides(ParamId::from_name("same")));
    /// ```
    #[must_use]
    pub const fn collides(self, other: Self) -> bool {
        self.0 >> 8 == other.0 >> 8
    }
}

impl core::fmt::Display for ParamId {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[cfg(test)]
mod tests;
