//! Phase and angle in radians: `Phase`, its increments and steps, and `Radians`.

#[cfg(doc)]
use crate::Azimuth;
use crate::{Hz, SampleRate, Unit};

/// Oscillator phase in *turns*: `0.0` starts a cycle, `1.0` completes it.
///
/// Always in `[0, 1)` — [`wrapped`](Self::wrapped) is the only constructor
/// that can be trusted with arbitrary input, and it is the only wrap this
/// type performs.
///
/// Turns rather than radians because that is what a shape table is indexed
/// by; [`to_radians`](Self::to_radians) converts at the trig call.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(Default, Ordered, Atomic)]
pub struct Phase(f64);
// NOT `Bounded`: clamping a phase is never the right answer — a phase
// past the end of a cycle belongs at the *start* of the next one, not pinned to
// 0.999. `wrapped` is the constraint.
// NOT `Additive`: `Phase + Phase` is two positions summed, with the same
// no-origin problem as `Beat + Beat`. Advancing is `advance(PhaseIncrement)`.
// NOT `Scalable`: scaling a position depends on where zero is.
// NOT `Modular`: it generates `%`, which is one of the two wrong wraps
// this type exists to eliminate.

impl Phase {
    /// The start of a cycle.
    pub const START: Phase = Phase(0.0);

    /// Wraps any finite value into `[0, 1)`. NaN and the infinities give NaN,
    /// which no later `wrapping_add` recovers from.
    ///
    /// `rem_euclid`, not `%` and not `.fract()`: both of those keep the sign of
    /// the input, so `-0.25` stays `-0.25` instead of becoming `0.75`. That is
    /// the whole bug class — a negative phase indexes off the front of a shape
    /// table, and no consumer checks for it.
    ///
    /// A tiny negative input (`-1e-9`) is within half an ulp of a whole cycle
    /// below zero, and `rem_euclid` rounds it up to `1.0`; it gives the largest
    /// value under 1 instead.
    ///
    /// The two ranges an advance by less than one cycle lands in — already in
    /// `[0, 1)`, or one cycle past it — are taken without the `fmod` call
    /// `rem_euclid` makes, which was a libm call per sample per channel on
    /// every LFO. Both shortcuts are bit-identical to `rem_euclid`: in
    /// `[1, 2)` the subtraction `v - 1` is exact (Sterbenz).
    #[inline]
    #[must_use]
    pub fn wrapped(v: f64) -> Phase {
        if (0.0..1.0).contains(&v) {
            Phase(v)
        } else if (1.0..2.0).contains(&v) {
            Phase(v - 1.0)
        } else {
            let r = crate::maths::rem_euclid_f64(v, 1.0);
            Phase(if r >= 1.0 { 1.0_f64.next_down() } else { r })
        }
    }

    /// Advances by one step, wrapping. The replacement for `+`.
    ///
    /// Correct for negative increments too, which is what a reverse-rate
    /// modulator produces.
    #[inline]
    #[must_use]
    pub fn wrapping_add(self, d: PhaseIncrement) -> Phase {
        Phase::wrapped(self.0 + d.0)
    }

    /// `sin(2·pi·phase)`: the one sine of a phase. The turn is multiplied by
    /// `2·pi` in f64 and the sine is `libm`'s, so the value is the same on
    /// every target and `Phase::new(0.25).sin()` is exactly `1.0`.
    #[inline]
    #[must_use]
    pub fn sin(self) -> f64 {
        libm::sin(self.0 * core::f64::consts::TAU)
    }

    /// This phase in radians, `[0, 2·pi)`. An oscillator's sine of a phase is
    /// [`sin`](Self::sin), which keeps the turn in f64; [`Radians::sin`] is
    /// `libm`'s sine of the radians, which carries the `2·pi` product's own rounding.
    #[inline]
    #[must_use]
    pub fn to_radians(self) -> Radians {
        Radians(self.0 * core::f64::consts::TAU)
    }
}

/// A per-sample phase step, in turns. The displacement partner to
/// [`Phase`].
///
/// Signed: a negative increment runs a modulator backwards, which is
/// exactly the case a sign-preserving `%` or `.fract()` wrap gets wrong.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(Default, Ordered, Bounded, Additive, Signed, Scalable, Atomic)]
pub struct PhaseIncrement(f64);
// Deliberately NOT `Affine(PhaseIncrement)`, for the same reason
// `Azimuth` declines it: the generated `+` does not wrap, and an unwrapped
// phase is the bug. `wrapping_add` is the wrapping form.

impl PhaseIncrement {
    /// The step that completes `frequency` cycles per second at `sample_rate`.
    ///
    /// At 20 Hz against 192 kHz the step is ~1.04e-4.
    #[inline]
    pub fn from_frequency(frequency: Hz, sample_rate: SampleRate) -> PhaseIncrement {
        PhaseIncrement::new(frequency.get() / sample_rate.get())
    }
}

/// A running oscillator phase: a position in the cycle as a `u64` fixed-point count of
/// `2^-64` cycles (Q0.64), `0` the start of a cycle and `2^63` the half.
///
/// A phase that accumulates a step every sample is a position, never a float: a float
/// rounds each add, so its rate depends on where in the cycle it is (an `f32` phase at
/// 0.01 Hz and 192 kHz runs about 15% fast). This one adds exactly with a wrapping
/// `u64` add, so `n` steps are `n * step mod 2^64` for as long as it runs, and the wrap
/// of a cycle is free. The step's own quantum is `2^-64` cycles, which is 3e-13 of
/// 0.01 Hz at 192 kHz.
///
/// A [`Phase`] is a setting; [`at`](Self::at) turns one into a running phase once, and a
/// processor reads a running phase as a float through one crossing in its own crate.
///
/// Not serialized: a running phase is the state of a render in progress, rebuilt from the
/// [`Phase`] setting it was made from, which a document holds instead.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct RunningPhase(u64);

impl RunningPhase {
    /// The start of a cycle.
    pub const ZERO: RunningPhase = RunningPhase(0);

    /// The running phase at a setting `phase`, wrapped into one cycle. NaN and the
    /// infinities give [`ZERO`](Self::ZERO).
    #[inline]
    #[must_use]
    pub fn at(phase: Phase) -> RunningPhase {
        RunningPhase(PhaseStep::from(PhaseIncrement(phase.0)).0)
    }

    /// The position in cycles as a `u64` count of `2^-64` cycles.
    #[inline]
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }

    /// Advances by one step, wrapping at a cycle with a wrapping add.
    #[inline]
    #[must_use]
    pub const fn wrapping_add(self, step: PhaseStep) -> RunningPhase {
        RunningPhase(self.0.wrapping_add(step.0))
    }
}

/// A [`RunningPhase`]'s per-sample step: a `u64` count of `2^-64` cycles, modulo one cycle.
///
/// A negative [`PhaseIncrement`] is its two's-complement count, so a reverse-running phase
/// is the same wrapping add. Built once from a [`PhaseIncrement`] with `From`, then
/// [`RunningPhase::wrapping_add`] reuses it every sample.
///
/// Not serialized: a step is derived from a [`PhaseIncrement`] and a rate, which a document
/// holds instead.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PhaseStep(u64);

impl PhaseStep {
    /// No movement: a held phase.
    pub const ZERO: PhaseStep = PhaseStep(0);

    /// A step of `count` times `2^-64` cycles.
    #[inline]
    #[must_use]
    pub const fn new(count: u64) -> PhaseStep {
        PhaseStep(count)
    }

    /// The step as a count of `2^-64` cycles, modulo one cycle.
    #[inline]
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

impl From<PhaseIncrement> for PhaseStep {
    /// The increment's fraction of a cycle, `inc - trunc(inc)` (exact, in `(-1, 1)`), scaled
    /// by `2^64` and truncated toward zero to a signed count, taken modulo one cycle: `-0.25`
    /// is `0.75`, and a negative increment's step is the two's complement of the positive
    /// one's, so a reverse run has the forward run's rate. A non-finite increment is
    /// [`ZERO`](Self::ZERO).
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

/// An angle in radians — the argument `sin`/`cos` actually take.
///
/// Distinct from [`Phase`] (turns) and [`Azimuth`] (degrees) because all
/// three are bare `f64` at the call site, and feeding one where another is
/// expected is silent: the oscillator keeps running, just at the wrong
/// rate. It sounds like detuning, not like a bug.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(Default, Additive, Signed, Scalable, Atomic)]
pub struct Radians(f64);
// NOT `Ordered` / `Bounded`, for the reason `Azimuth` gives: a
// circle has no ends, so `Radians(6.2) < Radians(0.1)` is false while the two
// are a tenth of a turn apart, and `clamp` saturates a coordinate that should
// have wrapped. `wrapped_signed` is the replacement — wrap first, then the
// comparison is against a magnitude and `.get()` is honest.

impl Radians {
    /// Full circle, `2·pi`.
    pub const TAU: Radians = Radians(core::f64::consts::TAU);

    /// `sin` of this angle.
    #[inline]
    #[must_use]
    pub fn sin(self) -> f64 {
        libm::sin(self.0)
    }

    /// `cos` of this angle.
    #[inline]
    #[must_use]
    pub fn cos(self) -> f64 {
        libm::cos(self.0)
    }

    /// The equivalent [`Phase`] in turns, wrapped into `[0, 1)`.
    #[inline]
    #[must_use]
    pub fn to_phase(self) -> Phase {
        Phase::wrapped(self.0 / core::f64::consts::TAU)
    }

    /// Wrapped into `[-pi, pi)` — the signed-deviation form, with `pi` the
    /// `f64` constant, for every finite input.
    ///
    /// Half-open at `+pi`, which lands on `-pi`: the same convention
    /// [`Phase::wrapped`] uses at the top of its cycle, and the same reason —
    /// the two are one point on the circle, and a closed interval at both ends
    /// would have to pick one arbitrarily per call. An input already in the
    /// range comes back unchanged.
    ///
    /// The counterpart to [`Azimuth::wrap`] for the radian coordinate, and the
    /// answer to "how far apart are these two angles" once the difference has
    /// been taken: a deviation of `+3pi/2` is really `-pi/2`, and keeping the
    /// larger number makes a partial jump the wrong way.
    ///
    /// Constant time, not a `while` loop with one iteration per turn of input:
    /// a phase accumulated over minutes of audio would take unbounded time in a real-time caller.
    /// The reduction is modulo `2pi` held to `2e-16` relative, so the error is
    /// that times the turn count; the range holds regardless. NaN and the infinities give
    /// NaN. Wrapping *before* comparing is also why [`Ord`] on this type is a
    /// trap — see the omission note above.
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
/// let _ = Radians::new(1.0).clamp(Radians::new(0.0), Radians::new(2.0));
/// ```
///
/// - `Phase + Phase`, `Phase * f64`, `Phase.clamp(..)`: a cycle position. Clamping pins it at 0.999 where it belongs at the next cycle's start.
///
/// ```compile_fail,E0369
/// use tutti_units::Phase;
/// let _ = Phase::new(0.5) + Phase::new(0.25);
/// ```
///
/// ```compile_fail,E0369
/// use tutti_units::Phase;
/// let _ = Phase::new(0.5) * 2.0;
/// ```
///
/// ```compile_fail,E0599
/// use tutti_units::Phase;
/// let _ = Phase::new(0.5).clamp(Phase::new(0.0), Phase::new(0.9));
/// ```
///
/// - `Phase % Phase`: `%` is one of the two sign-preserving wraps this type was introduced to eliminate. `wrapped` is the only wrap.
///
/// ```compile_fail,E0369
/// use tutti_units::Phase;
/// let _ = Phase::new(1.5) % Phase::new(1.0);
/// ```
///
/// - `Phase + PhaseIncrement`: `wrapping_add`, which wraps; the operator would not.
///
/// ```compile_fail,E0369
/// use tutti_units::{Phase, PhaseIncrement};
/// let _ = Phase::new(0.5) + PhaseIncrement::new(0.75);
/// ```
#[cfg(doctest)]
struct OmittedPhaseOperators;

#[cfg(test)]
mod tests;
