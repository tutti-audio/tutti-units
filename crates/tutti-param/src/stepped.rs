/// A value with a fixed number of states, numbered from 0.
///
/// A `bool`, a `u8`, a `u16` and an enum with `#[derive(Stepped)]` are stepped values. Use one
/// for a switch or a mode. A [`Param`](crate::Param) stores it as the number of its step.
///
/// A `bool` has two steps. An enum has one for each variant, in the order written, and an integer
/// one for each value.
///
/// # Examples
///
/// Going to a step number and back:
///
/// ```
/// use tutti_param::Stepped;
///
/// assert_eq!(<bool as Stepped>::COUNT, 2);
/// assert_eq!(true.to_step(), 1);
/// assert_eq!(u8::from_step(300), 255); // past the end gives the last
/// ```
pub trait Stepped: Copy + PartialEq + Send + Sync + 'static {
    /// The number of steps, at least one.
    const COUNT: u32;

    /// The names of the steps in order, or an empty slice.
    ///
    /// A `bool` or an integer has none, and the derive gives the names of the variants. A list that
    /// is not empty needs [`COUNT`](Self::COUNT) names. With another number, a
    /// [`DeclaredUnit`](crate::DeclaredUnit) of the type does not compile.
    ///
    /// A project can be saved with these names, so renaming a variant can change what an old file
    /// means.
    const NAMES: &'static [&'static str] = &[];

    /// Returns this value's step, below [`COUNT`](Self::COUNT).
    fn to_step(self) -> u32;

    /// Returns the value at step `index`.
    ///
    /// An `index` of [`COUNT`](Self::COUNT) or more gives the last value, so this never fails.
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
