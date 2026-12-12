use crate::Unit;

/// How hard a note was struck or released, `0..1`.
///
/// Normalized rather than a 7-bit code because MIDI 2.0's field is 16-bit:
/// storing `u8` would quantize to 128 steps permanently, and the widening
/// back out is not a multiply. Note-on and note-off velocity are the same quantity, which is why one type serves
/// both.
///
/// **Not an [`Amplitude`](crate::Amplitude)**, despite `0..1` and the temptation. A velocity
/// is never multiplied onto a signal: it selects a sample layer, sets an
/// envelope's peak, and opens a filter — a synth may be *louder* at low
/// velocity if that is how it is programmed. Giving it a gain's algebra
/// would license `sample * velocity`, silently turning a soft note into a
/// volume dip.
///
/// **Not a [`Mix`](crate::Mix)**: nothing is being blended, and a crossfade
/// position (a linear interpolation's `t`) is meaningless here. **Not a [`Bipolar`](crate::Bipolar)**: that
/// is bipolar, and there is no such thing as negative velocity.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[unit(Ordered, Bounded, Serde, Atomic)]
pub struct Velocity(f64);
// NOT `Scalable`: `velocity * 0.5` reads as "half as loud", which is
// exactly the amplitude confusion this type exists to prevent — the mapping
// from velocity to loudness is the instrument's, not arithmetic's. Scaling a
// performance is `Velocity::scaled`, which says what it does.
// NOT `Additive`: two velocities do not sum into a third.

impl Velocity {
    /// Silence — a note-on at zero velocity is a note-off by MIDI convention.
    pub const SILENT: Velocity = Velocity(0.0);
    /// The hardest strike.
    pub const MAX: Velocity = Velocity(1.0);
    /// MIDI 2.0's center code (`0x8000`) — mezzo-forte, and the value a
    /// controller sending no velocity data should be treated as.
    pub const CENTER: Velocity = Velocity(0.5);

    /// Constrain into `0..=1`. A NaN stays NaN, where a range-checked type's `clamped` maps it to
    /// the neutral.
    #[inline]
    #[must_use]
    pub fn clamped(v: f64) -> Velocity {
        Velocity(v).clamp(Self::SILENT, Self::MAX)
    }

    /// Scale a whole performance's dynamics, staying in range.
    ///
    /// The named replacement for the omitted `Mul<f64>`: this is the one
    /// operation that is genuinely a rescale (a "soften the take" edit), and
    /// naming it keeps the *loudness* reading — which is the instrument's job,
    /// not arithmetic's — from being spelled the same way.
    #[inline]
    #[must_use]
    pub fn scaled(self, factor: f64) -> Velocity {
        Velocity::clamped(self.0 * factor)
    }
}

/// What a family deliberately lacks is as load-bearing as what it has. Each omitted
/// operator below is a `compile_fail` example, so adding the operator fails a test.
///
/// - `Velocity * f64`: `scaled`, which clamps. The bare operator reads as half as loud, and velocity to loudness is the instrument's mapping, not arithmetic's: a patch may be louder at low velocity.
///
/// ```compile_fail,E0369
/// use tutti_units::Velocity;
/// let _ = Velocity::new(0.5) * 0.5;
/// ```
///
/// - `Velocity + Velocity`: two strikes do not sum into a harder one.
///
/// ```compile_fail,E0369
/// use tutti_units::Velocity;
/// let _ = Velocity::new(0.5) + Velocity::new(0.25);
/// ```
///
/// - `Velocity` is not an `Amplitude`, even though the ranges coincide: `sample * velocity` is not just meaningless but plausible, since it compiles as a volume dip and sounds like a quiet note.
///
/// ```compile_fail,E0277
/// use tutti_units::{Amplitude, Velocity};
/// let _: Amplitude = Velocity::new(0.5).into();
/// ```
///
/// - `From<raw> for Unit`, `From<Unit> for raw`, so `.into()` between a unit and its bare number: a bare float must not become a unit unnamed at the call site, and a unit must not leave as a float by an `.into()` that hides which quantity it was. Build with `new`, read with `get` (generic code: the `Unit` trait's `from_raw` / `Quantity::get`).
///
/// ```compile_fail,E0277
/// use tutti_units::Velocity;
/// let _: Velocity = 1.0_f64.into();
/// ```
///
/// ```compile_fail,E0277
/// use tutti_units::Velocity;
/// let _: f64 = Velocity::new(0.5).into();
/// ```
#[cfg(doctest)]
struct OmittedVelocityOperators;

#[cfg(test)]
mod tests;
