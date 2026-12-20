//! `Phase`, `PhaseIncrement`, `RunningPhase`, `PhaseStep` and `Radians`.

#[cfg(doc)]
use crate::Azimuth;
use crate::{Hz, SampleRate, Unit};

/// The position within one cycle of a repeating waveform, in turns rather than radians: 0.0 is
/// the start of the cycle and 0.5 the halfway point.
///
/// A `Phase` is always in `[0.0, 1.0)`: [`Phase::new`] refuses a number outside it, NaN and the
/// infinities included, and every operator keeps the value inside. [`Phase::wrapped`] brings
/// any finite number into range. Convert to radians with [`to_radians`](Phase::to_radians).
///
/// # Arithmetic
///
/// `Phase` can be compared. It has no `+`, `*`, `%` or `clamp`: adding two positions has no
/// origin, `%` and `clamp` do not wrap a phase correctly (a phase just past the end of a cycle
/// belongs at the start of the next one, not at 0.999), and `Phase + PhaseIncrement` would not
/// wrap. Use [`wrapping_add`](Phase::wrapping_add) to advance a phase and
/// [`wrapped`](Phase::wrapped) to bring a number into range.
///
/// # Examples
///
/// ```
/// use tutti_units::{Phase, PhaseIncrement};
///
/// assert_eq!(Phase::wrapped(-0.25), Phase::new(0.75));
/// assert_eq!(Phase::new(1.0), None);
/// let advanced = Phase::new(0.75).unwrap().wrapping_add(PhaseIncrement::new(0.5));
/// assert_eq!(advanced, Phase::new(0.25));
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(what = "within 0 (included) and 1 (excluded)", valid = |raw| raw >= 0.0 && raw < 1.0), Atomic)]
pub struct Phase(f64);
// NOT `Bounded`: clamping a phase is never the right answer — a phase
// past the end of a cycle belongs at the *start* of the next one, not pinned to
// 0.999. `wrapped` is the constraint.
// NOT `Additive`: `Phase + Phase` is two positions summed, with the same
// no-origin problem as `Beat + Beat`. Advancing is `wrapping_add(PhaseIncrement)`.
// NOT `Scalable`: scaling a position depends on where zero is.
// NOT `Modular`: it generates `%`, which is one of the two wrong wraps
// this type exists to eliminate.

impl PartialOrd for Phase {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.0.partial_cmp(&other.0)
    }
}

impl Default for Phase {
    /// The start of a cycle, [`Phase::START`].
    #[inline]
    fn default() -> Self {
        Phase::START
    }
}

impl core::fmt::Display for Phase {
    #[inline]
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Display::fmt(&self.0, f)
    }
}

impl Phase {
    /// The start of a cycle, 0.0.
    pub const START: Phase = Phase(0.0);

    /// Returns `v` wrapped into `[0.0, 1.0)`, so that -0.25 becomes 0.75, or `None` if `v` is
    /// NaN or infinite.
    ///
    /// A tiny negative value such as `-1e-9` gives the largest value below 1.0, not 1.0.
    ///
    /// ```
    /// use tutti_units::Phase;
    /// assert_eq!(Phase::wrapped(1.25), Phase::new(0.25));
    /// assert!(Phase::wrapped(-1e-9).unwrap().get() < 1.0);
    /// assert_eq!(Phase::wrapped(f64::NAN), None);
    /// assert_eq!(Phase::wrapped(f64::INFINITY), None);
    /// ```
    #[inline]
    #[must_use]
    pub fn wrapped(v: f64) -> Option<Phase> {
        // A value already in range, or one cycle past it (the usual result of advancing by less
        // than a cycle), is taken without the `fmod` call that `rem_euclid` makes. `v - 1.0` is
        // exact in `[1, 2)`, so both shortcuts equal `rem_euclid`.
        if (0.0..1.0).contains(&v) {
            Some(Phase(v + 0.0))
        } else if (1.0..2.0).contains(&v) {
            Some(Phase(v - 1.0))
        } else if !v.is_finite() {
            None
        } else {
            // `rem_euclid` rounds a tiny negative value up to 1.0; it becomes the largest value
            // below 1.0 instead.
            let r = crate::maths::rem_euclid_f64(v, 1.0);
            Some(Phase(if r >= 1.0 {
                1.0_f64.next_down()
            } else {
                r + 0.0
            }))
        }
    }

    /// Returns the phase `d` later, wrapped into `[0.0, 1.0)`, or `None` if the sum is not
    /// finite (a NaN or infinite `d`). `d` may be negative.
    #[inline]
    #[must_use]
    pub fn wrapping_add(self, d: PhaseIncrement) -> Option<Phase> {
        Phase::wrapped(self.0 + d.0)
    }

    /// Returns the sine of this phase as an angle, `sin(2 * pi * phase)`.
    ///
    /// The result is the same on every platform, and `Phase::new(0.25)` has a sine of exactly 1.0.
    #[inline]
    #[must_use]
    pub fn sin(self) -> f64 {
        libm::sin(self.0 * core::f64::consts::TAU)
    }

    /// Returns this phase as an angle in radians, in `[0, 2 * pi)`.
    ///
    /// For the sine of a phase use [`sin`](Self::sin), which is more exact than
    /// [`Radians::sin`] of the result.
    #[inline]
    #[must_use]
    pub fn to_radians(self) -> Radians {
        Radians(self.0 * core::f64::consts::TAU)
    }
}

/// The amount a [`Phase`] advances each frame, in turns.
///
/// It may be negative, which runs an oscillator backwards.
/// [`from_frequency`](PhaseIncrement::from_frequency) computes it from a frequency. Advance a
/// phase with [`Phase::wrapping_add`]; `Phase + PhaseIncrement` is not implemented, because it
/// would not wrap.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(Default, Ordered, Bounded, Additive, Signed, Scalable, Atomic)]
pub struct PhaseIncrement(f64);
// Deliberately NOT `Affine(PhaseIncrement)`, for the same reason
// `Azimuth` declines it: the generated `+` does not wrap, and an unwrapped
// phase is the bug. `wrapping_add` is the wrapping form.

impl PhaseIncrement {
    /// Returns the increment per frame of an oscillator at `frequency` when the sample rate is
    /// `sample_rate`: `frequency / sample_rate`.
    ///
    /// ```
    /// use tutti_units::{Hz, PhaseIncrement, SampleRate};
    /// let step = PhaseIncrement::from_frequency(Hz::new(12_000.0), SampleRate::HZ_48000);
    /// assert_eq!(step, PhaseIncrement::new(0.25));
    /// ```
    #[inline]
    pub fn from_frequency(frequency: Hz, sample_rate: SampleRate) -> PhaseIncrement {
        PhaseIncrement::new(frequency.get() / sample_rate.get())
    }

    /// The increment of an oscillator at the Nyquist frequency, half the sample rate: half a
    /// cycle a frame, the fastest a sampled oscillator can run without aliasing.
    ///
    /// An oscillator that must stay at or below Nyquist limits its increment with the derived
    /// [`clamp`](Self::clamp), after it has replaced a frequency that is not finite:
    ///
    /// ```
    /// use tutti_units::{Hz, PhaseIncrement, SampleRate};
    ///
    /// let rate = SampleRate::HZ_48000;
    /// let step = |hz: f64| {
    ///     PhaseIncrement::from_frequency(Hz::finite(hz).unwrap_or(Hz::ZERO), rate)
    ///         .clamp(PhaseIncrement::ZERO, PhaseIncrement::NYQUIST)
    /// };
    /// assert_eq!(step(12_000.0), PhaseIncrement::new(0.25));
    /// assert_eq!(step(30_000.0), PhaseIncrement::NYQUIST);
    /// assert_eq!(step(-5.0), PhaseIncrement::ZERO);
    /// assert_eq!(step(f64::NAN), PhaseIncrement::ZERO);
    /// ```
    pub const NYQUIST: PhaseIncrement = PhaseIncrement(0.5);
}

/// The position of an oscillator within its cycle, stored as a 64-bit fixed-point fraction of a
/// cycle (units of `2^-64` cycles; 0 is the start and `2^63` the halfway point).
///
/// A phase that is advanced every frame is kept in fixed point rather than in a float, because a
/// float rounds each addition and so its rate depends on where in the cycle it is: an `f32`
/// phase at 0.01 Hz and 192 kHz runs about 15% fast. A `RunningPhase` adds exactly, with a
/// wrapping integer addition, so after `n` additions it is `n * step` modulo one cycle, and
/// wrapping at the end of a cycle costs nothing.
///
/// Use a [`Phase`] to describe where an oscillator should start, and [`RunningPhase::at`] to
/// begin running from it.
///
/// `RunningPhase` is not serialized: it is the state of a render in progress, which can be
/// rebuilt from the [`Phase`] that a document holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct RunningPhase(u64);

impl RunningPhase {
    /// The start of a cycle.
    pub const ZERO: RunningPhase = RunningPhase(0);

    /// Returns the running phase that starts at `phase`. NaN and the infinities give
    /// [`ZERO`](Self::ZERO).
    #[inline]
    #[must_use]
    pub fn at(phase: Phase) -> RunningPhase {
        RunningPhase(PhaseStep::from(PhaseIncrement(phase.0)).0)
    }

    /// Returns the phase as a count of `2^-64` cycles.
    #[inline]
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }

    /// Returns the phase advanced by `step`, wrapping at one cycle.
    #[inline]
    #[must_use]
    pub const fn wrapping_add(self, step: PhaseStep) -> RunningPhase {
        RunningPhase(self.0.wrapping_add(step.0))
    }
}

/// The amount a [`RunningPhase`] advances each frame, as a count of `2^-64` cycles.
///
/// A negative [`PhaseIncrement`] converts to the matching step, so a phase can run backwards.
/// Create one with `PhaseStep::from(increment)` once, then reuse it with
/// [`RunningPhase::wrapping_add`] every frame.
///
/// `PhaseStep` is not serialized: it is derived from a [`PhaseIncrement`] and a sample rate,
/// which a document holds instead.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PhaseStep(u64);

impl PhaseStep {
    /// A step of zero: the phase does not move.
    pub const ZERO: PhaseStep = PhaseStep(0);

    /// Creates a step of `count` times `2^-64` cycles.
    #[inline]
    #[must_use]
    pub const fn new(count: u64) -> PhaseStep {
        PhaseStep(count)
    }

    /// Returns the step as a count of `2^-64` cycles, modulo one cycle.
    #[inline]
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

impl From<PhaseIncrement> for PhaseStep {
    /// Converts the increment to a step.
    ///
    /// Only the fractional part of a cycle counts, so an increment of 1.25 is a step of 0.25
    /// cycles, and -0.25 is 0.75. A NaN or infinite increment gives [`PhaseStep::ZERO`].
    #[inline]
    fn from(inc: PhaseIncrement) -> PhaseStep {
        const CYCLE: f64 = 18_446_744_073_709_551_616.0; // 2^64
        let fraction = inc.0 - libm::trunc(inc.0);
        // `|fraction| < 1`, so the product's magnitude is below 2^64 and fits an `i128`; the
        // `u64` cast of the signed count is its value modulo 2^64. NaN (an infinite or NaN
        // increment) casts to 0.
        PhaseStep((fraction * CYCLE) as i128 as u64)
    }
}

/// An angle in radians. A full circle is [`Radians::TAU`].
///
/// [`Phase`] measures angles in turns, and [`Azimuth`] in degrees; they are different types so
/// that one cannot be used for another by mistake.
///
/// # Arithmetic
///
/// `Radians` can be added, subtracted, negated and scaled by an `f64`. It cannot be compared
/// with `<` and has no `clamp`, because angles are on a circle: 6.2 radians is not greater than
/// 0.1 radians when they are a tenth of a turn apart. Compare the results of
/// [`wrapped_signed`](Radians::wrapped_signed) instead.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(Default, Additive, Signed, Scalable, Atomic)]
pub struct Radians(f64);
// NOT `Ordered` / `Bounded`, for the reason `Azimuth` gives: a
// circle has no ends, so `Radians(6.2) < Radians(0.1)` is false while the two
// are a tenth of a turn apart, and `clamp` saturates a coordinate that should
// have wrapped. `wrapped_signed` is the replacement — wrap first, then the
// comparison is against a magnitude and `.get()` is honest.

impl Radians {
    /// A full circle, `2 * pi` radians.
    pub const TAU: Radians = Radians(core::f64::consts::TAU);

    /// Returns the sine of this angle.
    #[inline]
    #[must_use]
    pub fn sin(self) -> f64 {
        libm::sin(self.0)
    }

    /// Returns the cosine of this angle.
    #[inline]
    #[must_use]
    pub fn cos(self) -> f64 {
        libm::cos(self.0)
    }

    /// Returns this angle as a [`Phase`], wrapped into `[0.0, 1.0)`, or `None` if the angle is
    /// NaN or infinite.
    #[inline]
    #[must_use]
    pub fn to_phase(self) -> Option<Phase> {
        Phase::wrapped(self.0 / core::f64::consts::TAU)
    }

    /// Returns this angle wrapped into `[-pi, pi)`, so that `3 * pi / 2` becomes `-pi / 2`.
    ///
    /// An angle already in the range is returned unchanged, and `pi` itself becomes `-pi`. NaN
    /// and the infinities give NaN. The result is accurate to about `2e-16` times the number of
    /// turns removed. The time taken does not depend on the size of the angle.
    ///
    /// ```
    /// use tutti_units::Radians;
    /// let angle = Radians::new(3.0 * core::f64::consts::FRAC_PI_2).wrapped_signed();
    /// assert!((angle.get() + core::f64::consts::FRAC_PI_2).abs() < 1e-12);
    /// ```
    #[inline]
    #[must_use]
    pub fn wrapped_signed(self) -> Radians {
        use core::f64::consts::PI;
        let x = self.0;
        if (-PI..PI).contains(&x) {
            return self;
        }
        if x == PI {
            return Radians(-PI);
        }
        if !x.is_finite() {
            return Radians(f64::NAN);
        }
        Radians(Self::wrap_out_of_range(x))
    }

    /// The reduction for a finite `x` outside `[-pi, pi)`.
    fn wrap_out_of_range(x: f64) -> f64 {
        use core::f64::consts::{PI, TAU};
        // `2^24` is not an accuracy boundary: `f64` holds the quotient to
        // about `2^53`. It only picks where `rem_euclid` takes over.
        // The turn count multiplies by `1 / TAU`: a divide is the longest link
        // in this chain, and the vocoder's per-bin wraps wait on it. Every
        // input gives the same bits as dividing (swept).
        let s = if x.abs() < 16_777_216.0 {
            x - TAU * libm::floor((x + PI) * (1.0 / TAU))
        } else {
            // `fmod` is exact, so a huge `x` costs one libm call and no
            // accumulated rounding beyond `TAU`'s own.
            let r = crate::maths::rem_euclid_f64(x, TAU);
            if r >= PI { r - TAU } else { r }
        };
        // The true `pi` is a hair under the `f64` one, so a value just below
        // it can round up to the constant; that is the excluded end, and the
        // same point as `-pi`.
        if s >= core::f64::consts::PI {
            -core::f64::consts::PI
        } else {
            s
        }
    }
}

/// What a domain deliberately lacks is as load-bearing as what it has. Each omitted
/// operator below is a `compile_fail` example, so adding the operator fails a test.
///
/// - `Radians < Radians`, `Radians.clamp(..)`: the same, for the radian coordinate; `wrapped_signed` is the constraint.
///
/// ```compile_fail,E0369
/// use tutti_units::Radians;
/// let _ = Radians::new(1.0) < Radians::new(2.0);
/// ```
///
/// ```compile_fail,E0599
/// use tutti_units::Radians;
/// let _ = Radians::new(1.0).clamp(Radians::ZERO, Radians::new(2.0));
/// ```
///
/// - `Phase + Phase`, `Phase * f64`, `Phase.clamp(..)`: a cycle position. Clamping pins it at 0.999 where it belongs at the next cycle's start.
///
/// ```compile_fail,E0369
/// use tutti_units::Phase;
/// let _ = Phase::new(0.5).unwrap() + Phase::new(0.25).unwrap();
/// ```
///
/// ```compile_fail,E0369
/// use tutti_units::Phase;
/// let _ = Phase::new(0.5).unwrap() * 2.0;
/// ```
///
/// ```compile_fail,E0599
/// use tutti_units::Phase;
/// let _ = Phase::new(0.5).unwrap().clamp(Phase::START, Phase::new(0.9).unwrap());
/// ```
///
/// - `Phase % Phase`: `%` is one of the two sign-preserving wraps this type was introduced to eliminate. `wrapped` is the only wrap.
///
/// ```compile_fail,E0369
/// use tutti_units::Phase;
/// let _ = Phase::new(0.5).unwrap() % Phase::new(0.25).unwrap();
/// ```
///
/// - `Phase + PhaseIncrement`: `wrapping_add`, which wraps; the operator would not.
///
/// ```compile_fail,E0369
/// use tutti_units::{Phase, PhaseIncrement};
/// let _ = Phase::new(0.5).unwrap() + PhaseIncrement::new(0.75);
/// ```
#[cfg(doctest)]
struct OmittedPhaseOperators;

#[cfg(test)]
mod tests;
