//! [`Stepped`]: a value that is one of a fixed number of steps.

/// A value that is one of a fixed number of steps: what a switch or a mode is, so a
/// parameter can store it as its step index in the same `f64` cell as a continuous one.
///
/// A `bool` has two steps, an enum its variants in declaration order
/// (`#[derive(Stepped)]`), a `u8` or `u16` its values. The decode is total, so a read on the
/// audio thread cannot fail: an index past the last step holds at the last.
///
/// ```
/// use tutti_param::Stepped;
///
/// assert_eq!(<bool as Stepped>::COUNT, 2);
/// assert_eq!(true.to_step(), 1);
/// assert_eq!(u8::from_step(300), 255); // holds at the last step
/// ```
pub trait Stepped: Copy + PartialEq + Send + Sync + 'static {
    /// How many steps there are: at least one.
    const COUNT: u32;

    /// This value's step, below [`COUNT`](Self::COUNT).
    fn to_step(self) -> u32;

    /// The value at `index`, holding at the last step for any index at or
    /// past [`COUNT`](Self::COUNT): a total decode, so an audio-thread read
    /// cannot fail.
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
