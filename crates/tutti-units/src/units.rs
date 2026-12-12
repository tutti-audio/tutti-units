//! The unit traits: `Unit`, a newtype over an `f64` a cell or a table can be generic over, and
//! `Quantity`, a value readable as an `f64`.

/// Marker trait implemented by every unit newtype over an `f64`.
///
/// Counts and positions over an integer are not units; they are never a [`Quantity`].
pub trait Unit: Quantity + Clone + core::fmt::Debug + PartialEq {
    /// Wraps a raw number, asserting it is already in this unit's denomination.
    ///
    /// No conversion, and for a plain unit no validation either: a caller passing seconds
    /// to `Hz::from_raw` gets a wrong-but-well-typed value, and a NaN or an infinity is
    /// wrapped as it is. A range-checked unit with a declared neutral saturates instead, so
    /// every raw gives a value in its range: a raw outside the range reads the nearer end,
    /// an infinity the end on its side and a NaN the neutral (`Pan::from_raw(f64::NAN)` is
    /// centre, `Pan::from_raw(9.0)` is hard right). Use that type's `new` to refuse such a
    /// raw instead. Prefer a named converter where one exists.
    fn from_raw(v: f64) -> Self;

    /// Whether the unit is a position on a circle (a bearing): a value past one end of its
    /// canonical range is the same value wrapped to the other, so a move between two of them
    /// takes the shorter way round. False unless the type lists the `Circular` ability.
    const CIRCULAR: bool = false;

    /// The value for a raw number a caller wrote, or `None` when the unit refuses it: a
    /// range-checked unit by its own `new`, every other unit by being finite.
    ///
    /// [`from_raw`](Self::from_raw) is the reading of a number already held (it saturates and
    /// wraps a NaN or an infinity in); this is the judgement of a write.
    #[must_use]
    fn from_raw_checked(v: f64) -> Option<Self> {
        v.is_finite().then(|| Self::from_raw(v))
    }
}

/// A value read as an `f64`: what crosses into data with
/// [`Real::from_unit`](crate::Real::from_unit). Every [`Unit`] is one, and so is a range-checked
/// type over `f64`. Counts and positions (integer raws) are not.
///
/// A concrete type's inherent `get` is the same function; this method is for generic code.
pub trait Quantity: Copy {
    /// The value as an `f64`.
    fn get(self) -> f64;
}

// One way per conversion. Between a unit and its own bare number there is no `From`: a bare
// float becomes a unit with `new` and leaves with `get` (`Unit::from_raw` and `Quantity::get`
// in generic code), so the quantity is named where the number is written. Between two units
// there is one named method, on the unit the value comes from (`Cents::to_semitones`,
// `Phase::to_radians`) or the one it lands on (`Db::from_amplitude`), and no `From` beside it.
// A conversion that needs a second input (`Seconds::to_samples` takes a `SampleRate`) or lands on
// a bare scalar (`to_pitch_ratio`) is a named method too. The omission ledgers in the domain
// tests record each omitted conversion.

#[cfg(test)]
mod tests;
