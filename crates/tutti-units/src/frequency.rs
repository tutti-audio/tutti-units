//! Frequency and rate: `Hz` and `SampleRate`.

use crate::{Radians, Samples, Seconds, Unit};

/// Frequency in Hertz. Used for filter cutoffs, LFO rates, EQ centers.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(Ordered, Bounded, Additive, Signed, Scalable, Ratio, Atomic)]
pub struct Hz(f64);

impl Hz {
    /// No frequency: a rate of zero. Not a `Default`: no frequency is the one to rest at.
    pub const ZERO: Hz = Hz(0.0);

    /// The period of this frequency (`1 / f`), or `None` for a zero, a negative or a
    /// non-finite frequency, which has none. The one route from a frequency to the time of
    /// a cycle: [`Seconds::frequency`] is its inverse.
    #[inline]
    #[must_use]
    pub fn period(self) -> Option<Seconds> {
        if self.0.is_finite() && self.0 > 0.0 {
            Some(Seconds::new(1.0 / self.0))
        } else {
            None
        }
    }

    /// The angle a phasor at this frequency turns in one frame at `rate`: `TAU * f / fs`,
    /// the digital angular frequency ω. The cycles per frame, `f / fs`, is formed first, so a
    /// whole fraction of the rate (a quarter, an eighth) turns an exact fraction of `TAU`.
    #[inline]
    #[must_use]
    pub fn to_radians_per_frame(self, rate: SampleRate) -> Radians {
        Radians::new(core::f64::consts::TAU * (self.get() / rate.get()))
    }
}

/// Audio sample rate in Hertz.
///
/// `f64`-backed because sample rates routinely exceed `f32`'s
/// integer-precision range (192 kHz is exact, but `1.0 / 48_000.0` in `f32`
/// carries ~6e-8 of relative error, and a phase accumulator integrating
/// that over a long render drifts audibly).
///
/// Defined once, here, so every crate names the same type.
///
/// A rate is finite and above zero: [`new`](Self::new) refuses anything else
/// and `SampleRate::new(..).unwrap()` is a constant for a literal. The common
/// rates are named constants (`HZ_44100`, `HZ_48000`, ...).
///
/// There is no `Default` (a missing rate is visible where it is missing; the
/// placeholder before a device's is known is [`DEFAULT`](Self::DEFAULT)) and
/// no `Unit` impl (its `from_raw` could not refuse). A `u32` (file headers,
/// device configs) goes through [`from_hz`](Self::from_hz), which refuses zero.
/// Deliberately **not** from `f32`: that widening is lossless in isolation, but
/// an `f32` rate has nearly always already lost precision upstream, and an
/// implicit conversion would launder it in silently. A site that genuinely
/// holds one writes `SampleRate::new(f64::from(x))`, where review can see it.
///
/// `new` takes Hertz; serde reads and writes the bare `f64` and
/// refuses what `new` refuses.
/// [`get`](Self::get) is for a boundary the unit types do not cross (C ABI,
/// IPC, WIT), not for arithmetic the type deliberately omits.
#[repr(transparent)]
#[derive(PartialOrd, Clone, Copy, Debug, PartialEq, Unit)]
#[cfg_attr(feature = "serde", unit(Serde))]
#[unit(range(what = "a sample rate: finite and above zero", valid = |raw| raw > 0.0 && raw < f64::INFINITY), Atomic)]
pub struct SampleRate(f64);

impl SampleRate {
    /// The rate of a whole number of Hertz (a file header, a device config),
    /// or `None` for zero.
    #[inline]
    #[must_use]
    pub const fn from_hz(hz: u32) -> Option<Self> {
        Self::new(hz as f64)
    }

    /// Returns the smaller of the two, in this unit.
    #[inline]
    #[must_use]
    pub fn min(self, other: Self) -> Self {
        Self(f64::min(self.0, other.0))
    }

    /// Returns the larger of the two, in this unit.
    #[inline]
    #[must_use]
    pub fn max(self, other: Self) -> Self {
        Self(f64::max(self.0, other.0))
    }

    /// Clamps into `lo..=hi`, in this unit.
    ///
    /// # Panics
    ///
    /// Panics if `min > max`, matching `f64::clamp`.
    #[inline]
    #[must_use]
    pub fn clamp(self, min: Self, max: Self) -> Self {
        Self(f64::clamp(self.0, min.0, max.0))
    }
}

impl core::fmt::Display for SampleRate {
    #[inline]
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Display::fmt(&self.0, f)
    }
}

// Deliberately absent, and the omissions are load-bearing:
//
// - `Add` / `Sub` (`Additive`) — 44.1 kHz plus 48 kHz is not a rate.
// - `Mul<f64>` / `Div<f64>` (`Scalable`) — a scaled rate is a *different
//   device rate*; re-derive it from the device rather than scaling a stale one.
// - `Div<SampleRate> -> f64` (`Ratio`) — that quotient is a sample-rate
//   conversion ratio, which a consumer derives with its own tolerance
//   and its non-positive guard. A bare operator here would let callers bypass
//   both.
//
// `Mul<f64>`'s replacement is `nyquist_scaled` below, per the rule
// that an omission ships with the method that supersedes it. Without them the
// scaling escapes to raw floats (`sample_rate * 0.499`,
// `sample_rate.get() / 2.0`), each an unlabelled anti-aliasing margin.

impl SampleRate {
    /// 44.1 kHz — the historic CD-audio rate.
    pub const HZ_44100: Self = Self(44_100.0);

    /// 48 kHz — the typical pro-audio default.
    pub const HZ_48000: Self = Self(48_000.0);

    /// 88.2 kHz, twice the CD rate.
    pub const HZ_88200: Self = Self(88_200.0);

    /// 96 kHz.
    pub const HZ_96000: Self = Self(96_000.0);

    /// 192 kHz.
    pub const HZ_192000: Self = Self(192_000.0);

    /// 22.05 kHz, half the CD rate.
    pub const HZ_22050: Self = Self(22_050.0);

    /// 8 kHz, the telephone rate.
    pub const HZ_8000: Self = Self(8_000.0);

    /// The placeholder rate for anything built before the device's is known.
    ///
    /// The **one** such constant. Everything that has not been given a rate
    /// must start from the *same* one, or things built before the device
    /// opens are inconsistent with each other, so the value has one owner and it is
    /// the unit's.
    ///
    /// 44.1 kHz. The placeholder is replaced before the first real block, so
    /// its value only affects rate-dependent defaults computed before
    /// `prepare` (a filter's initial coefficients).
    pub const DEFAULT: Self = Self::HZ_44100;

    /// The frames in one second at this rate, rounded up: what a buffer holding
    /// a second of audio needs. A rate is above zero, so at least one frame.
    #[inline]
    #[must_use]
    pub fn one_second(self) -> Samples {
        Seconds::new(1.0).to_samples_ceil(self)
    }

    /// The Nyquist frequency, the highest representable at this rate, scaled by `margin`:
    /// `margin` 1.0 is Nyquist itself.
    ///
    /// Returns [`Hz`] because the result is a *signal* frequency, something to compare a
    /// cutoff against, not a clock rate. That crossing is the one sanctioned bridge between
    /// the two, so a filter clamping its cutoff does not reach for a raw float.
    ///
    /// A filter must stay *below* Nyquist: a biquad or ladder evaluated exactly at it is
    /// degenerate (`tan` diverges), so cutoffs clamp slightly under. The margin is the caller's
    /// because the safe distance is topology-specific (an SVF tolerates 0.499,
    /// an all-pass chain wants more headroom); naming it as an argument keeps
    /// that a stated choice rather than a bare literal beside a multiply.
    ///
    /// `margin` is clamped to `0.0..=1.0`: above 1.0 it would return a
    /// frequency *above* Nyquist, which is the bug this guards.
    #[inline]
    #[must_use]
    pub fn nyquist_scaled(self, margin: f64) -> Hz {
        Hz(self.0 * margin.clamp(0.0, 1.0) * 0.5)
    }
}

/// What a domain deliberately lacks is as load-bearing as what it has. Each omitted
/// operator below is a `compile_fail` example, so adding the operator fails a test.
///
/// - `From<raw> for Unit`, `From<Unit> for raw`, so `.into()` between a unit and its bare number: a bare float must not become a unit unnamed at the call site, and a unit must not leave as a float by an `.into()` that hides which quantity it was. Build with `new`, read with `get` (generic code: the `Unit` trait's `from_raw` / `Quantity::get`).
///
/// ```compile_fail,E0277
/// use tutti_units::Hz;
/// let _: Hz = 1.0_f64.into();
/// ```
///
/// ```compile_fail,E0277
/// use tutti_units::Hz;
/// let _: f64 = Hz::new(440.0).into();
/// ```
///
/// - Reciprocal operators (`1.0 / Hz`, `Seconds / Hz`): a frequency and a period are one quantity read two ways, and `Hz::period` / `Seconds::frequency` are the one route, with their `None` for a value that has no reciprocal.
///
/// ```compile_fail,E0277
/// use tutti_units::Hz;
/// let _ = 1.0 / Hz::new(440.0);
/// ```
///
/// ```compile_fail,E0277
/// use tutti_units::{Hz, Seconds};
/// let _ = Seconds::new(1.0) / Hz::new(440.0);
/// ```
#[cfg(doctest)]
struct OmittedFrequencyOperators;

/// `Default` is listed only where zero is the type's obvious resting value (`Db` 0 dB,
/// `Seconds::ZERO`, the angles' and offsets' 0). A unit whose zero is outside its range or a
/// trap has none, and each omission is a `compile_fail` example.
///
/// - `Hz`, `Velocity`, `Drive`: no frequency, velocity or drive is the one to rest at.
///
/// ```compile_fail,E0277
/// use tutti_units::Hz;
/// let _ = Hz::default();
/// ```
#[cfg(doctest)]
struct OmittedFrequencyDefaults;

#[cfg(test)]
mod tests;
