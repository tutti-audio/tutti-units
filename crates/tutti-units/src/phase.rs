//! `Phase`, `PhaseIncrement`, `RunningPhase`, `PhaseStep` and `Radians`.

#[cfg(doc)]
use crate::Azimuth;
use crate::{Hz, SampleRate, Unit};

/// How far through one cycle a repeating wave is, from 0.0 up to but not including 1.0.
///
/// It is measured in turns, not radians: 0.5 is halfway. Create one with [`Phase::new`], which
/// returns `None` outside `[0.0, 1.0)`, or with [`Phase::wrapped`], which brings any finite number
/// into it.
///
/// # Examples
///
/// A phase that passes the end of a cycle starts again:
///
/// ```
/// use tutti_units::{Phase, PhaseIncrement};
///
/// assert_eq!(Phase::wrapped(-0.25), Phase::new(0.75));
/// assert_eq!(Phase::new(1.0), None);
/// let advanced = Phase::new(0.75).unwrap().wrapping_add(PhaseIncrement::new(0.5));
/// assert_eq!(advanced, Phase::new(0.25));
/// ```
///
/// # Arithmetic
///
/// `Phase` can be compared. It has no `+`, `*`, `%` or `clamp`. A phase just past the end of a
/// cycle belongs at the start of the next, not pinned at 0.999.
///
/// Use [`wrapping_add`](Phase::wrapping_add) to advance a phase and [`wrapped`](Phase::wrapped) to
/// bring a number into range. [`to_radians`](Phase::to_radians) gives the angle.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(range(min = 0.0, max_exclusive = 1.0, neutral = 0.0), Atomic)]
pub struct Phase(f64);
// NOT `Bounded`: clamping a phase is never the right answer — a phase
// past the end of a cycle belongs at the *start* of the next one, not pinned to
// 0.999. `wrapped` is the constraint.
// NOT `Additive`: `Phase + Phase` is two positions summed, with the same
// no-origin problem as `Beat + Beat`. Advancing is `wrapping_add(PhaseIncrement)`.
// NOT `Scalable`: scaling a position depends on where zero is.
// NOT `Modular`: it generates `%`, which is one of the two wrong wraps
// this type exists to eliminate.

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

    /// Returns the phase `d` later, wrapped into `[0.0, 1.0)`. `d` may be negative.
    ///
    /// Returns `None` if the sum is not finite (a NaN or infinite `d`).
    ///
    /// See the [type's example](Phase#examples).
    #[inline]
    #[must_use]
    pub fn wrapping_add(self, d: PhaseIncrement) -> Option<Phase> {
        Phase::wrapped(self.0 + d.0)
    }

    /// Returns the sine of this phase as an angle, `sin(2 * pi * phase)`.
    ///
    /// The result is the same on every platform, and a quarter turn gives exactly 1.0.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_units::Phase;
    ///
    /// assert_eq!(Phase::new(0.25).unwrap().sin(), 1.0);
    /// ```
    #[inline]
    #[must_use]
    pub fn sin(self) -> f64 {
        libm::sin(self.0 * core::f64::consts::TAU)
    }

    /// Returns this phase as an angle in radians, in `[0, 2 * pi)`.
    ///
    /// For the sine of a phase use [`sin`](Self::sin), which is more exact than
    /// [`Radians::sin`] of the result.
    ///
    /// # Examples
    ///
    /// Half a cycle is pi radians:
    ///
    /// ```
    /// use tutti_units::{Phase, Radians};
    ///
    /// assert_eq!(Phase::new(0.5).unwrap().to_radians(), Radians::new(core::f64::consts::PI));
    /// ```
    #[inline]
    #[must_use]
    pub fn to_radians(self) -> Radians {
        Radians(self.0 * core::f64::consts::TAU)
    }
}

/// How far a wave moves through its cycle in one frame, in turns.
///
/// A negative value runs an oscillator backwards. Create one with
/// [`from_frequency`](PhaseIncrement::from_frequency) from a frequency and a sample rate.
///
/// # Examples
///
/// 12 kHz at 48 kHz moves a quarter of a cycle each frame:
///
/// ```
/// use tutti_units::{Hz, PhaseIncrement, SampleRate};
///
/// let step = PhaseIncrement::from_frequency(Hz::new(12_000.0), SampleRate::HZ_48000);
/// assert_eq!(step, PhaseIncrement::new(0.25));
/// ```
///
/// Advance a phase with [`Phase::wrapping_add`]. `Phase + PhaseIncrement` does not compile,
/// because it would not wrap.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit, bytemuck::NoUninit)]
#[unit(Serde(feature = "serde"))]
#[unit(Default, Ordered, Bounded, Additive, Signed, Scalable, Atomic)]
pub struct PhaseIncrement(f64);
// Deliberately NOT `Affine(PhaseIncrement)`, for the same reason
// `Azimuth` declines it: the generated `+` does not wrap, and an unwrapped
// phase is the bug. `wrapping_add` is the wrapping form.

impl PhaseIncrement {
    /// Returns the increment per frame of an oscillator at `frequency`: `frequency / sample_rate`.
    ///
    /// See the [type's example](PhaseIncrement#examples).
    #[inline]
    pub fn from_frequency(frequency: Hz, sample_rate: SampleRate) -> PhaseIncrement {
        PhaseIncrement::new(frequency.get() / sample_rate.get())
    }

    /// Half a cycle per frame, the fastest an oscillator can run without aliasing.
    ///
    /// This is the *Nyquist frequency*, half the sample rate. Above it, a tone folds back to a
    /// different, lower one (*aliasing*).
    ///
    /// # Examples
    ///
    /// To stop an oscillator at Nyquist, first replace a frequency that is not finite, then limit
    /// the increment with [`clamp`](Self::clamp):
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

/// The position of a running oscillator within its cycle, kept exactly in 64-bit fixed point.
///
/// Use a [`Phase`] to say where an oscillator starts, then [`RunningPhase::at`] to run from it.
/// Each step is a [`PhaseStep`].
///
/// # Examples
///
/// Four steps of a quarter cycle come back to the start:
///
/// ```
/// use tutti_units::{PhaseIncrement, PhaseStep, RunningPhase};
///
/// let step = PhaseStep::from(PhaseIncrement::new(0.25));
/// let mut phase = RunningPhase::ZERO;
/// for _ in 0..4 {
///     phase = phase.wrapping_add(step);
/// }
/// assert_eq!(phase, RunningPhase::ZERO);
/// ```
///
/// # Why fixed point
///
/// A float rounds each addition, so an oscillator's rate depends on where in the cycle it is. An
/// `f32` phase at 0.01 Hz and 192 kHz runs about 15% fast.
///
/// This type adds exactly: after `n` steps it holds `n * step` modulo one cycle. The count is in
/// units of `2^-64` cycles, so `2^63` is halfway, and wrapping costs nothing.
///
/// # Saving
///
/// `RunningPhase` is not serialized. It is the state of a render in progress, which can be rebuilt
/// from the [`Phase`] that a document holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct RunningPhase(u64);

impl RunningPhase {
    /// The start of a cycle.
    pub const ZERO: RunningPhase = RunningPhase(0);

    /// Returns the running phase that starts at `phase`. NaN and the infinities give
    /// [`ZERO`](Self::ZERO).
    ///
    /// # Examples
    ///
    /// Starting a quarter of the way through a cycle:
    ///
    /// ```
    /// use tutti_units::{Phase, RunningPhase};
    ///
    /// let phase = RunningPhase::at(Phase::new(0.25).unwrap());
    /// assert_eq!(phase.get(), 1 << 62);
    /// ```
    #[inline]
    #[must_use]
    pub fn at(phase: Phase) -> RunningPhase {
        RunningPhase(PhaseStep::from(PhaseIncrement(phase.0)).0)
    }

    /// Returns the phase as a count of `2^-64` cycles.
    ///
    /// See the [example of `at`](Self::at).
    #[inline]
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }

    /// Returns the phase advanced by `step`, wrapping at one cycle.
    ///
    /// See the [type's example](RunningPhase#examples).
    #[inline]
    #[must_use]
    pub const fn wrapping_add(self, step: PhaseStep) -> RunningPhase {
        RunningPhase(self.0.wrapping_add(step.0))
    }
}

/// How far a [`RunningPhase`] moves in one frame, as a count of `2^-64` cycles.
///
/// Create one once with `PhaseStep::from(increment)` from a [`PhaseIncrement`], then reuse it every
/// frame. A negative increment gives the matching step, so a phase can run backwards.
///
/// # Examples
///
/// ```
/// use tutti_units::{PhaseIncrement, PhaseStep};
///
/// assert_eq!(PhaseStep::from(PhaseIncrement::new(0.5)).get(), 1 << 63);
/// assert_eq!(
///     PhaseStep::from(PhaseIncrement::new(-0.25)),
///     PhaseStep::from(PhaseIncrement::new(0.75)),
/// );
/// ```
///
/// # Saving
///
/// `PhaseStep` is not serialized. It is derived from an increment and a sample rate, which a
/// document holds instead.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PhaseStep(u64);

impl PhaseStep {
    /// A step of zero: the phase does not move.
    pub const ZERO: PhaseStep = PhaseStep(0);

    /// Creates a step of `count` times `2^-64` cycles.
    ///
    /// See the [type's example](PhaseStep#examples).
    #[inline]
    #[must_use]
    pub const fn new(count: u64) -> PhaseStep {
        PhaseStep(count)
    }

    /// Returns the step as a count of `2^-64` cycles, modulo one cycle.
    ///
    /// See the [type's example](PhaseStep#examples).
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
        // Without a call, since this runs per sample: under `2^63` the cast to `i64` truncates
        // exactly, and from there up a float is whole, as a NaN or an infinity has no
        // fraction: 0 for all of them.
        let fraction = if inc.0.abs() < 9_223_372_036_854_775_808.0 {
            inc.0 - inc.0 as i64 as f64
        } else {
            0.0
        };
        // `|fraction| < 1`, so the count's magnitude is below 2^64, and a negative one is its
        // value modulo 2^64.
        let count = fraction * CYCLE;
        PhaseStep(if count < 0.0 {
            ((-count) as u64).wrapping_neg()
        } else {
            count as u64
        })
    }
}

/// An angle in radians, where a full circle is [`Radians::TAU`] (`2 * pi`).
///
/// Create one with [`Radians::new`]. [`Phase`] measures turns and [`Azimuth`] degrees; they are
/// separate types so that one is not used for another.
///
/// # Examples
///
/// ```
/// use tutti_units::{Phase, Radians};
///
/// assert_eq!(Phase::new(0.5).unwrap().to_radians(), Radians::new(core::f64::consts::PI));
/// assert_eq!(Radians::TAU.to_phase(), Some(Phase::START));
/// ```
///
/// # Arithmetic
///
/// `Radians` can be added, subtracted, negated and scaled by an `f64`.
///
/// It cannot be compared with `<` and has no `clamp`, because angles lie on a circle. Compare the
/// results of [`wrapped_signed`](Radians::wrapped_signed) instead.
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
    ///
    /// # Examples
    ///
    /// A quarter turn is the top of the wave:
    ///
    /// ```
    /// use tutti_units::Radians;
    ///
    /// assert_eq!(Radians::new(core::f64::consts::FRAC_PI_2).sin(), 1.0);
    /// ```
    #[inline]
    #[must_use]
    pub fn sin(self) -> f64 {
        libm::sin(self.0)
    }

    /// Returns the cosine of this angle.
    ///
    /// # Examples
    ///
    /// The cosine starts at the top:
    ///
    /// ```
    /// use tutti_units::Radians;
    ///
    /// assert_eq!(Radians::new(0.0).cos(), 1.0);
    /// ```
    #[inline]
    #[must_use]
    pub fn cos(self) -> f64 {
        libm::cos(self.0)
    }

    /// Returns this angle as a [`Phase`], wrapped into `[0.0, 1.0)`, or `None` if the angle is
    /// NaN or infinite.
    ///
    /// # Examples
    ///
    /// A turn and a half is half a cycle, and NaN has none:
    ///
    /// ```
    /// use tutti_units::{Phase, Radians};
    ///
    /// assert_eq!(Radians::new(3.0 * core::f64::consts::PI).to_phase(), Phase::new(0.5));
    /// assert_eq!(Radians::new(f64::NAN).to_phase(), None);
    /// ```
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
/// - `Radians < Radians`, `Radians.clamp(..)`: the same, for the radian coordinate;
///   `wrapped_signed` is the constraint.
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
/// - `Phase + Phase`, `Phase * f64`: a cycle position. `clamp` and `clamped` exist with every range
///   type, but a phase past the end of a cycle belongs at the start of the next: use `wrapped`.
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
///
/// - `Phase % Phase`: `%` is one of the two sign-preserving wraps this type was introduced to
///   eliminate. `wrapped` is the only wrap.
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
