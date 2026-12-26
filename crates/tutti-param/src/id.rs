//! The number that identifies a parameter.

/// The number that identifies one parameter of a plugin.
///
/// It is the number the plugin format uses (VST3 `ParamID`, CLAP `clap_id`, AU
/// `AudioUnitParameterID`), or one made from a name with [`from_name`](Self::from_name). The older
/// VST2 format has only a position, counted from 0, and that position is the id.
///
/// The number means nothing outside the plugin that issued it. Ids need not be consecutive or
/// sorted, and two plugins may use one number for unrelated parameters.
///
/// # Arithmetic
///
/// An id is not a position in a list. So `ParamId` has no arithmetic, no `Default` and no
/// `From<usize>`; [`new`](Self::new) shows what does not compile.
///
/// `Ord` is there so that ids can be keys of a map or a sorted list. It says nothing about the
/// parameters.
///
/// With the `serde` feature it is saved as the `u32` it wraps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(transparent)
)]
pub struct ParamId(u32);

impl ParamId {
    /// Creates an id from the number a plugin format uses.
    ///
    /// # Examples
    ///
    /// Creating an id and reading the number back:
    ///
    /// ```
    /// # use tutti_param::ParamId;
    /// let id = ParamId::new(0x4000_0001);
    /// assert_eq!(id.get(), 0x4000_0001);
    /// ```
    ///
    /// Ids cannot be added:
    ///
    /// ```compile_fail
    /// # use tutti_param::ParamId;
    /// let id = ParamId::new(3);
    /// let _ = id + ParamId::new(1);
    /// ```
    ///
    /// They cannot be counted through:
    ///
    /// ```compile_fail
    /// # use tutti_param::ParamId;
    /// for _id in ParamId::new(0)..ParamId::new(4) {}
    /// ```
    ///
    /// They cannot index a list:
    ///
    /// ```compile_fail
    /// # use tutti_param::ParamId;
    /// let params = ["a", "b"];
    /// let _ = params[ParamId::new(0)];
    /// ```
    ///
    /// There is no default, because 0 is a real id (the first parameter of a VST2 plugin):
    ///
    /// ```compile_fail
    /// # use tutti_param::ParamId;
    /// let _ = ParamId::default();
    /// ```
    ///
    /// And a count does not turn into an id:
    ///
    /// ```compile_fail
    /// # use tutti_param::ParamId;
    /// let _: ParamId = 0usize.into();
    /// ```
    #[must_use]
    pub const fn new(id: u32) -> Self {
        Self(id)
    }

    /// Returns the number, to give back to the plugin format.
    ///
    /// See [`new`](Self::new#examples) for an example.
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }
}

impl ParamId {
    /// Creates an id from a name. The same name always gives the same id.
    ///
    /// Different names can give the same id; [`collides`](Self::collides) checks for that.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_param::ParamId;
    ///
    /// const CUTOFF: ParamId = ParamId::from_name("cutoff");
    /// assert_eq!(CUTOFF.get(), 0x62f1_4b00);
    /// assert_eq!(ParamId::from_name("gain").at(3).get(), 0x5426_e503);
    /// ```
    ///
    /// # Algorithm
    ///
    /// The name's UTF-8 bytes are hashed with FNV-1a (32 bit, offset basis `0x811c9dc5`, prime
    /// `0x01000193`). The hash is folded to 24 bits as `h >> 24 ^ h & 0xffffff`.
    ///
    /// Those 24 bits are the upper bits of the id, and the low 8 bits are zero;
    /// [`at`](Self::at) sets them. This never changes, because a saved id is this number.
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

    /// Returns the id of member `index` of a group of parameters with one name.
    ///
    /// It sets the low 8 bits of the id to `index`.
    ///
    /// # Examples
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

    /// Returns `true` if the two ids can clash: their upper 24 bits are the same.
    ///
    /// An id made from one name with [`at`](Self::at) can then equal one made from the other.
    ///
    /// # Examples
    ///
    /// Checking two names when the program is compiled:
    ///
    /// ```
    /// use tutti_param::ParamId;
    ///
    /// const _: () = assert!(!ParamId::from_name("cutoff").collides(ParamId::from_name("gain")));
    /// assert!(ParamId::from_name("cutoff").collides(ParamId::from_name("cutoff").at(7)));
    /// ```
    ///
    /// A pair that clashes does not compile:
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
