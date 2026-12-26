/// A value with a fixed number of possible states, numbered from 0: a `bool`, a small integer,
/// or an enum with `#[derive(Stepped)]`.
///
/// A `Param` stores such a value as its number (the step) in the same `f64` cell as a
/// continuous value. A `bool` has two steps, an enum one for each variant in the order
/// written, and a `u8` or `u16` one for each value. [`from_step`](Self::from_step) never
/// fails: an index past the end gives the last state, so a read in the audio callback cannot
/// fail.
///
/// # Examples
///
/// ```
/// use tutti_param::Stepped;
///
/// assert_eq!(<bool as Stepped>::COUNT, 2);
/// assert_eq!(true.to_step(), 1);
/// assert_eq!(u8::from_step(300), 255); // holds at the last step
/// ```
pub trait Stepped: Copy + PartialEq + Send + Sync + 'static {
    /// The number of steps, at least one.
    const COUNT: u32;

    /// The names of the steps, in order, or an empty slice if they are only numbered, as for a
    /// `bool` or an integer. The derive gives the names of the variants.
    ///
    /// If it is not empty, it has to have [`COUNT`](Self::COUNT) names: with another number, a
    /// [`DeclaredUnit`](crate::DeclaredUnit) of the type does not build.
    ///
    /// A project can be saved with these names, so renaming a variant can change what an old file
    /// means.
    const NAMES: &'static [&'static str] = &[];

    /// Returns this value's step, below [`COUNT`](Self::COUNT).
    fn to_step(self) -> u32;

    /// Returns the value at step `index`, or the last value if `index` is
    /// [`COUNT`](Self::COUNT) or more.
    fn from_step(index: u32) -> Self;
}

impl Stepped for bool {
    const COUNT: u32 = 2;

    fn to_step(self) -> u32 {
        u32::from(self)
    }

    fn from_step(index: u32) -> Self {
        index != 0
    }
}

impl Stepped for u8 {
    const COUNT: u32 = u8::MAX as u32 + 1;

    fn to_step(self) -> u32 {
        u32::from(self)
    }

    fn from_step(index: u32) -> Self {
        u8::try_from(index).unwrap_or(u8::MAX)
    }
}

impl Stepped for u16 {
    const COUNT: u32 = u16::MAX as u32 + 1;

    fn to_step(self) -> u32 {
        u32::from(self)
    }

    fn from_step(index: u32) -> Self {
        u16::try_from(index).unwrap_or(u16::MAX)
    }
}
