//! Musical meter: the [`TimeSignature`] value and the [`MeterMap`] of changes.
//!
//! Where [`Beat`] answers "where am I in beats", meter answers "what does
//! that mean musically" — which bar, which beat within it, and whether that beat
//! is the downbeat. That mapping is pure integer/float math with no audio
//! dependency, so it lives here as a layer *over* a playhead rather than as
//! state inside one.
//!
//! ```
//! use tutti_music::BarNumber;
//! use tutti_music::{BeatsPerBar, MeterChange, MeterMap, TimeSignature};
//! use tutti_units::{Beat, BeatDuration};
//!
//! // 4/4 for two bars, then 7/8.
//! let map = MeterMap::new([
//!     MeterChange::new(Beat::new(0.0), TimeSignature::from_numbers(4, 4).unwrap()),
//!     MeterChange::new(Beat::new(8.0), TimeSignature::from_numbers(7, 8).unwrap()),
//! ])
//! .unwrap();
//!
//! let pos = map.bar_at(Beat::new(9.0));
//! assert_eq!(pos.bar, BarNumber::new(3));
//! assert_eq!(pos.beat_in_bar, BeatsPerBar::new(3).unwrap()); // third eighth note of the bar
//! assert_eq!(map.at(Beat::new(9.0)).bar_length(), BeatDuration::new(3.5));
//! assert_eq!(map.bar_start(BarNumber::new(4)), Beat::new(11.5));
//! ```
//!
//! # Value and map
//!
//! [`TimeSignature`] is the value a document stores and a UI edits, and answers
//! the bar queries for one signature over the whole piece (bar 1 at beat 0).
//! A [`MeterMap`] answers the same queries across changes, taking the position
//! as an argument and binary-searching on it.
//!
//! # Quarter notes are the unit of position
//!
//! [`Beat`] is always a quarter note. A time signature
//! describes how those quarter notes group into bars and what the *notated* beat
//! is: in 7/8 a bar is 3.5 quarter notes long and the notated beat is an eighth
//! (0.5 quarter notes). Keeping position in quarters and asking the meter for the
//! grouping is what lets tempo and meter stay orthogonal.

use crate::{BarCount, BarNumber, BeatsPerBar, NoteValue};
use alloc::vec;
use alloc::vec::Vec;
use tutti_units::{Beat, BeatDuration};

/// A musical time signature, e.g. 4/4 or 7/8.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TimeSignature {
    beats_per_bar: BeatsPerBar,
    note_value: NoteValue,
}

impl TimeSignature {
    /// Creates a signature from its two halves.
    ///
    /// Total: each half is already checked by its own type.
    #[inline]
    #[must_use]
    pub const fn new(beats_per_bar: BeatsPerBar, note_value: NoteValue) -> Self {
        Self {
            beats_per_bar,
            note_value,
        }
    }

    /// Creates a signature from raw numbers, if both are legal.
    ///
    /// For the document/ABI edges, where the numbers arrive untyped, and for a
    /// literal (`from_numbers(7, 8).unwrap()`). Prefer [`new`](Self::new) in
    /// code that holds the two halves, where the types make transposition a
    /// compile error.
    #[inline]
    #[must_use]
    pub const fn from_numbers(beats_per_bar: u32, note_value: u32) -> Option<Self> {
        match (BeatsPerBar::new(beats_per_bar), NoteValue::new(note_value)) {
            (Some(b), Some(n)) => Some(Self::new(b, n)),
            _ => None,
        }
    }

    /// Returns the numerator. **Not** a bar length — see
    /// [`bar_length`](Self::bar_length).
    #[inline]
    #[must_use]
    pub const fn beats_per_bar(self) -> BeatsPerBar {
        self.beats_per_bar
    }

    /// Returns the denominator: which note value gets one notated beat.
    #[inline]
    #[must_use]
    pub const fn note_value(self) -> NoteValue {
        self.note_value
    }

    /// Returns one bar's length in quarter-note beats. 7/8 is 3.5, **not** 7.
    ///
    /// This is the conversion every bar-math site needs, and treating the
    /// numerator as the bar length is the bug this type exists to prevent.
    #[inline]
    #[must_use]
    pub fn bar_length(self) -> BeatDuration {
        BeatDuration::new(
            f64::from(self.beats_per_bar.get()) * 4.0 / f64::from(self.note_value.get()),
        )
    }

    /// Returns one *notated* beat's length in quarter-note beats — 0.5 in 7/8.
    ///
    /// What the metronome clicks and what the ruler subdivides, as distinct from
    /// [`bar_length`](Self::bar_length), which is what bars are counted in.
    #[inline]
    #[must_use]
    pub fn beat_length(self) -> BeatDuration {
        BeatDuration::new(4.0 / f64::from(self.note_value.get()))
    }
}

impl core::fmt::Display for TimeSignature {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}/{}", self.beats_per_bar, self.note_value)
    }
}

/// Where a beat position falls in musical bar/beat terms.
///
/// The answer to one query with the arithmetic already done, so no consumer
/// re-derives it.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct BarPosition {
    /// Which bar, 1-based.
    pub bar: BarNumber,
    /// Which notated beat within the bar, 1-based — `1..=signature.beats_per_bar()`.
    pub beat_in_bar: BeatsPerBar,
    /// Beat position of this bar's downbeat.
    pub bar_start: Beat,
    /// How far past the current notated beat's onset, in quarter notes.
    ///
    /// Scale by [`TimeSignature::beat_length`] to get a 0..1 fraction of the
    /// notated beat — which is what a tick display or a MIDI PPQN figure wants.
    pub fraction: BeatDuration,
    /// The signature in force here.
    pub signature: TimeSignature,
}

impl BarPosition {
    /// Returns whether this position sits on a bar's downbeat (within a
    /// thousandth of a quarter note).
    #[inline]
    #[must_use]
    pub fn is_downbeat(&self) -> bool {
        self.beat_in_bar.get() == 1 && self.fraction.get().abs() < DOWNBEAT_EPSILON
    }

    /// The beat position of the onset of the notated beat this position
    /// is in.
    #[inline]
    #[must_use]
    pub fn beat_onset(&self) -> Beat {
        self.bar_start + self.signature.beat_length() * (self.beat_in_bar.get() - 1) as f64
    }

    /// The length of a notated beat under the signature in force here, in
    /// quarter notes.
    #[inline]
    #[must_use]
    pub fn beat_length(&self) -> BeatDuration {
        self.signature.beat_length()
    }
}

/// How close to a beat's onset counts as being *on* it.
///
/// Beat positions arrive as accumulated `f64`s, so an exact compare would miss a
/// downbeat by an ULP. One-thousandth of a quarter note is far below audible
/// placement and far above the accumulated error of a realistic project.
const DOWNBEAT_EPSILON: f64 = 1e-3;

/// Slack when counting whole bars in a segment, as a fraction of one bar.
///
/// A segment whose length is an exact multiple of its bar length can divide to
/// `3.9999999996`; without this, rounding up would credit it a bar it does not
/// have. Small enough that a genuinely short final bar — the case the rounding
/// exists for — still counts.
const BAR_COUNT_EPSILON: f64 = 1e-9;

/// Split a position into (whole units elapsed, remainder), flooring.
///
/// Floor rather than truncate, because pre-roll sits at negative beats: `-1.0` in
/// 4/4 is bar 0 beat 4, not bar 0 beat -1. Rust's `/` and `%` truncate toward
/// zero, which gets both wrong on the negative side.
#[inline]
fn floor_div_rem(value: BeatDuration, unit: BeatDuration) -> (i64, BeatDuration) {
    let quotient = libm::floor(value / unit);
    let rem = value - unit * quotient;
    // Rounding can put the remainder of a position a hair off a boundary on
    // the wrong side of it: `unit` itself (a tiny negative `value`), or just
    // under zero (a `value / unit` that rounds to a whole number or underflows
    // to `-0.0`, as the smallest negative subnormal does). Either way the
    // position belongs to the unit below the boundary, at its last
    // representable offset.
    if rem >= unit {
        (quotient as i64, BeatDuration::new(unit.get().next_down()))
    } else if rem < BeatDuration::ZERO {
        (
            (quotient - 1.0) as i64,
            BeatDuration::new(unit.get().next_down()),
        )
    } else {
        (quotient as i64, rem)
    }
}

/// Bar/beat for `beat` under a single signature, measured from `origin`.
///
/// Total over every beat: a beat whose bar index leaves the `i64` range (or an infinite one)
/// saturates at the last bar on its side, with `bar_start` that bar's start and the offset
/// inside the bar, and a NaN beat reads as `origin`.
///
/// Shared by [`TimeSignature::bar_at`] and [`MeterMap::bar_at`]: the constant case passes beat 0, bar 1 and no
/// last bar, and [`MeterMap`] passes the start of whichever segment `beat` lands
/// in and, before the last change, the index of that segment's last bar, so a
/// position just under the next change stays in this segment.
#[inline]
fn bar_position_within(
    beat: Beat,
    origin: Beat,
    origin_bar: BarNumber,
    signature: TimeSignature,
    last_bar: Option<i64>,
) -> BarPosition {
    let bar_length = signature.bar_length();
    // Bar `k` starts at `origin + bar_length * k`, rounded as `bar_start`
    // rounds it. The quotient can land a rounding step either side of that line
    // when `origin` is not a dyadic beat (`4.1 - 0.1` divides to just under 1),
    // so the bar is settled against the start itself: the last bar whose start
    // is at or before `beat`. `bar_at(bar_start(n))` is then bar `n`, on its
    // downbeat, at every origin.
    let start_of = |bars: i64| origin + bar_length * bars as f64;
    let (mut bars, _) = floor_div_rem(beat - origin, bar_length);
    if start_of(bars.saturating_add(1)) <= beat {
        bars = bars.saturating_add(1);
    } else if start_of(bars) > beat {
        bars = bars.saturating_sub(1);
    }
    if let Some(last) = last_bar {
        bars = bars.min(last);
    }
    let bar_start = start_of(bars);
    // In `[0, bar_length)`: `bar_start <= beat < start_of(bars + 1)`, and a
    // difference that rounds up to the bar length is the bar's last offset.
    // A beat past the saturated bar range is cut to the bar's ends, and a NaN offset reads zero.
    let into_bar = BeatDuration::new(
        (beat - bar_start)
            .get()
            .max(0.0)
            .min(bar_length.get().next_down()),
    );

    let (beat_index, fraction) = floor_div_rem(into_bar, signature.beat_length());
    // No clamp here. `into_bar` is in `[0, bar_length)` (above), and
    // `bar_length == beats_per_bar * beat_length` exactly (every denominator is a
    // power of two, so the division is exact in binary), so the index is always
    // in `0..beats_per_bar`. A clamp would only mask a regression in
    // `floor_div_rem` — and the obvious spelling of it panics outright when
    // `beats_per_bar` is 0, turning a bad document into a crash.
    debug_assert!(
        (0..i64::from(signature.beats_per_bar().get())).contains(&beat_index),
        "beat index {beat_index} outside 0..{} for {signature}",
        signature.beats_per_bar()
    );

    BarPosition {
        bar: BarNumber::new(origin_bar.get().saturating_add(bars)),
        beat_in_bar: BeatsPerBar::clamped(beat_index as u32 + 1),
        bar_start,
        fraction,
        signature,
    }
}

/// A constant meter: this signature over the whole piece, with bar 1
/// starting at beat 0.
impl TimeSignature {
    /// Returns where `beat` falls in bar/beat terms.
    ///
    /// Total over every beat: a NaN beat reads as beat 0, and a beat whose bar leaves the `i64`
    /// range (an infinite one included) saturates at the last bar on its side, `bar_start`
    /// that bar's start.
    #[inline]
    #[must_use]
    pub fn bar_at(&self, beat: Beat) -> BarPosition {
        let beat = if beat.get().is_nan() {
            Beat::new(0.0)
        } else {
            beat
        };
        bar_position_within(beat, Beat::new(0.0), BarNumber::FIRST, *self, None)
    }

    /// Returns the beat position of a bar's downbeat: the inverse of
    /// [`bar_at`](Self::bar_at).
    #[inline]
    #[must_use]
    pub fn bar_start(&self, bar: BarNumber) -> Beat {
        Beat::new(0.0) + self.bar_length() * bar.index() as f64
    }
}

/// A change of meter at a beat.
#[derive(Copy, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MeterChange {
    /// Where the new signature takes effect. Always a bar line — see
    /// [`MeterMap`].
    pub beat: Beat,
    /// The signature in force from `beat` until the next change, or forever.
    pub signature: TimeSignature,
}

impl MeterChange {
    /// Pairs a signature with the bar line it takes effect on.
    ///
    /// The beat is checked when the change goes into a [`MeterMap::new`], not
    /// here.
    #[inline]
    #[must_use]
    pub const fn new(beat: Beat, signature: TimeSignature) -> Self {
        Self { beat, signature }
    }
}

/// Why a list of changes is not a [`MeterMap`]: the first invariant it breaks.
#[derive(Clone, Copy, Debug, PartialEq, thiserror::Error)]
pub enum TryFromMeterMapError {
    /// A change's beat is NaN or infinite.
    #[error("the meter change at index {index} has a beat that is not finite: {}", .beat.get())]
    NotFinite {
        /// Where the change is in the list.
        index: usize,
        /// The beat given.
        beat: Beat,
    },
    /// A change comes before the one ahead of it in the list.
    #[error("the meter change at index {index} (beat {}) comes before the one ahead of it (beat {})", .beat.get(), .previous.get())]
    Unsorted {
        /// Where the change is in the list.
        index: usize,
        /// The beat of the change ahead of it.
        previous: Beat,
        /// The beat given.
        beat: Beat,
    },
    /// Two changes are at one beat.
    #[error("the meter change at index {index} repeats beat {}", .beat.get())]
    Duplicate {
        /// Where the second change is in the list.
        index: usize,
        /// The beat both are at.
        beat: Beat,
    },
    /// The first change is not at beat 0 (or the list is empty).
    #[error("the first meter change must be at beat 0, not {}", display_first(*.first))]
    NoChangeAtOrigin {
        /// The beat of the first change, `None` for an empty list.
        first: Option<Beat>,
    },
}

/// The first change's beat as text, for [`TryFromMeterMapError::NoChangeAtOrigin`].
fn display_first(first: Option<Beat>) -> alloc::string::String {
    match first {
        Some(beat) => alloc::format!("beat {}", beat.get()),
        None => alloc::string::String::from("an empty list"),
    }
}

/// The meter changes of a piece, keyed by beat.
///
/// # Invariants
///
/// [`new`](Self::new) refuses a list that breaks any of these, so every lookup is a plain binary
/// search with no empty case and no "before the first change" case:
///
/// - Every beat is finite.
/// - `changes` is sorted by beat and has no two entries at the same beat.
/// - The first entry is at beat 0, so every position — including
///   negative pre-roll — has a signature in force.
/// - `starts[i]` is the [`BarNumber`] of `changes[i]`'s downbeat.
///
/// # A change always begins a bar
///
/// If a change's beat falls mid-bar, the bar before it is simply short. Every
/// major sequencer does this, and it is what keeps `starts` exact: no fractional bar
/// accumulates across segments, so bar numbering stays integral no matter how
/// many changes precede a position.
#[derive(Clone, Debug, PartialEq)]
pub struct MeterMap {
    changes: Vec<MeterChange>,
    starts: Vec<BarNumber>,
}

/// Serialize as the change list alone, and rebuild through [`MeterMap::new`].
///
/// # Why `Serialize` is hand-written too
///
/// [`BeatsPerBar`]/[`NoteValue`] keep a derived `Serialize`, because writing out
/// an already-valid value needs no checking. `MeterMap` cannot: `starts` is a
/// *derived cache*, and a derived `Serialize` would put it on the wire.
///
/// Emitting it would make the format carry two fields that can contradict each
/// other, and [`bar_at`](MeterMap::bar_at) / [`bar_start`](MeterMap::bar_start)
/// read `starts`, not `changes` — so a hand-edited or version-skewed file could
/// return bar numbers derived from a meter the file does not describe. Leaving it
/// off makes that unrepresentable rather than merely validated. It also keeps a
/// application's `save → load → save` byte-identical: the round trip re-derives `starts`,
/// so a persisted cache that ever drifted would surface as a mystery
/// fixed-point failure instead of the corruption it is.
///
/// # Why `Deserialize` routes through `new`
///
/// `Deserialize` routes through `new()` for the reason the whole module already
/// gives for [`TimeSignature`]: deserialization is the untrusted edge the
/// validation exists for, so it is the last place that should bypass it. Every
/// invariant in [`MeterMap`]'s docs is therefore inherited for free: a document that is
/// unsorted, repeats a beat, has no change at beat 0 or holds a non-finite beat fails to
/// load with the [`TryFromMeterMapError`]'s text, where a NaN beat would otherwise make the
/// sort non-transitive and break `PartialEq` reflexivity.
#[cfg(feature = "serde")]
mod meter_map_serde {
    use super::{MeterChange, MeterMap};
    use alloc::vec::Vec;
    use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};

    impl Serialize for MeterMap {
        fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
            self.changes.serialize(s)
        }
    }

    impl<'de> Deserialize<'de> for MeterMap {
        fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
            Self::new(Vec::<MeterChange>::deserialize(d)?).map_err(D::Error::custom)
        }
    }
}

impl MeterMap {
    /// Creates a map from the changes given in beat order, or says which invariant
    /// above the list breaks. Nothing is repaired: a list that is unsorted, repeats a beat,
    /// holds a non-finite beat or has no change at beat 0 is refused, so the caller decides
    /// what such a list means.
    ///
    /// ```
    /// use tutti_music::{MeterChange, MeterMap, TimeSignature, TryFromMeterMapError};
    /// use tutti_units::Beat;
    ///
    /// let four_four = TimeSignature::from_numbers(4, 4).unwrap();
    /// assert!(MeterMap::new([MeterChange::new(Beat::new(0.0), four_four)]).is_ok());
    /// assert!(matches!(
    ///     MeterMap::new([MeterChange::new(Beat::new(8.0), four_four)]),
    ///     Err(TryFromMeterMapError::NoChangeAtOrigin { first: Some(_) })
    /// ));
    /// ```
    ///
    /// # Errors
    ///
    /// A [`TryFromMeterMapError`] for the first fault found: a non-finite beat is reported
    /// before an ordering fault, and the origin is checked last.
    pub fn new(
        changes: impl IntoIterator<Item = MeterChange>,
    ) -> Result<Self, TryFromMeterMapError> {
        let changes: Vec<MeterChange> = changes.into_iter().collect();
        // A NaN compares false against everything, so it is refused before any comparison.
        if let Some((index, change)) = changes
            .iter()
            .enumerate()
            .find(|(_, c)| !c.beat.get().is_finite())
        {
            return Err(TryFromMeterMapError::NotFinite {
                index,
                beat: change.beat,
            });
        }
        for (index, pair) in changes.windows(2).enumerate() {
            let (previous, beat) = (pair[0].beat, pair[1].beat);
            if beat == previous {
                return Err(TryFromMeterMapError::Duplicate {
                    index: index + 1,
                    beat,
                });
            }
            if beat < previous {
                return Err(TryFromMeterMapError::Unsorted {
                    index: index + 1,
                    previous,
                    beat,
                });
            }
        }
        let first = changes.first().map(|c| c.beat);
        if first != Some(Beat::new(0.0)) {
            return Err(TryFromMeterMapError::NoChangeAtOrigin { first });
        }
        let starts = Self::bar_starts(&changes);
        Ok(Self { changes, starts })
    }

    /// The bar number each change's downbeat falls on.
    ///
    /// Walked once here rather than per query.
    ///
    /// **Rounds up, with a floor of one bar.** A change always begins a bar, so a
    /// segment that does not divide evenly ends in a short bar — and that short
    /// bar still counts. Flooring (or rounding) would let a segment shorter than
    /// a bar contribute zero, so the next change would reuse the same bar number
    /// and bar N would have two different downbeats. The epsilon absorbs float
    /// error on a segment that *is* an exact multiple, which must not be rounded
    /// up to one bar too many.
    fn bar_starts(changes: &[MeterChange]) -> Vec<BarNumber> {
        let mut starts = Vec::with_capacity(changes.len());
        let mut bar = BarNumber::FIRST;
        starts.push(bar);

        for pair in changes.windows(2) {
            let span = pair[1].beat - pair[0].beat;
            let exact = span / pair[0].signature.bar_length();
            let bars = libm::ceil(exact - BAR_COUNT_EPSILON) as i64;
            bar += BarCount::new(bars.max(1));
            starts.push(bar);
        }
        starts
    }

    /// Index of the change in force at `beat`.
    #[inline]
    fn segment_at(&self, beat: Beat) -> usize {
        match self.changes.binary_search_by(|c| {
            c.beat
                .get()
                .partial_cmp(&beat.get())
                .unwrap_or(core::cmp::Ordering::Equal)
        }) {
            Ok(i) => i,
            // `Err(i)` is the insertion point, so the change in force is the one
            // before it. `Err(0)` is the pre-roll case — a beat before the first
            // change — and `saturating_sub` correctly resolves it to the origin
            // segment, which the origin invariant guarantees exists.
            Err(i) => i.saturating_sub(1),
        }
    }

    /// Index of the segment containing `bar`.
    #[inline]
    fn segment_of_bar(&self, bar: BarNumber) -> usize {
        match self.starts.binary_search(&bar) {
            Ok(i) => i,
            // As in `segment_at`: `Err(0)` is a bar before the first change, and
            // resolves to the origin segment.
            Err(i) => i.saturating_sub(1),
        }
    }

    /// The first bar line at or after `beat` (a downbeat, within the bar
    /// arithmetic's tolerance, is its own bar line).
    #[must_use]
    pub fn next_bar_line(&self, beat: Beat) -> Beat {
        let position = self.bar_at(beat);
        if position.is_downbeat() {
            position.bar_start
        } else {
            self.bar_start(position.bar + BarCount::new(1))
        }
    }

    /// This map with `signature` from the bar line `at`: the meter before `at`
    /// as it stands, then the change, and nothing after. `Ok(None)` when that
    /// changes nothing (`signature` is already in force at `at` and no change
    /// follows).
    ///
    /// # Errors
    ///
    /// A [`TryFromMeterMapError`] when `at` is not a beat a change can take: not
    /// finite, or before beat 0.
    pub fn with_change_at(
        &self,
        at: Beat,
        signature: TimeSignature,
    ) -> Result<Option<Self>, TryFromMeterMapError> {
        if self.at(at) == signature && self.changes.last().is_some_and(|c| c.beat <= at) {
            return Ok(None);
        }
        let kept = self.changes.iter().filter(|c| c.beat < at).copied();
        Self::new(kept.chain([MeterChange::new(at, signature)])).map(Some)
    }

    /// Returns the beat of the first change after `beat`, or `None` when the
    /// signature in force at `beat` stays for good.
    #[inline]
    #[must_use]
    pub fn change_after(&self, beat: Beat) -> Option<Beat> {
        self.changes
            .get(self.changes.partition_point(|c| c.beat <= beat))
            .map(|c| c.beat)
    }

    /// Returns the changes in force, in beat order. Never empty.
    #[inline]
    pub fn changes(&self) -> &[MeterChange] {
        &self.changes
    }

    /// Returns the bar number each change begins on, parallel to
    /// [`changes`](Self::changes).
    ///
    /// A short bar before a mid-bar change still counts, so no two changes
    /// share a bar number.
    #[inline]
    pub fn bar_numbers(&self) -> &[BarNumber] {
        &self.starts
    }
}

impl Default for MeterMap {
    /// Constant 4/4 — one change at beat 0.
    fn default() -> Self {
        Self {
            changes: vec![MeterChange::new(Beat::new(0.0), TimeSignature::default())],
            starts: vec![BarNumber::FIRST],
        }
    }
}

impl MeterMap {
    /// Returns the signature in force at `beat`.
    #[inline]
    #[must_use]
    pub fn at(&self, beat: Beat) -> TimeSignature {
        self.changes[self.segment_at(beat)].signature
    }

    /// Returns where `beat` falls in bar/beat terms.
    ///
    /// Total over every beat: a NaN beat reads as the first change's beat, and a beat whose bar
    /// leaves the `i64` range (an infinite one included) saturates at the last bar on its side,
    /// `bar_start` that bar's start.
    #[must_use]
    pub fn bar_at(&self, beat: Beat) -> BarPosition {
        let beat = if beat.get().is_nan() {
            self.changes[0].beat
        } else {
            beat
        };
        let i = self.segment_at(beat);
        let change = self.changes[i];
        let last_bar = self
            .starts
            .get(i + 1)
            .map(|next| (*next - self.starts[i]).get() - 1);
        bar_position_within(
            beat,
            change.beat,
            self.starts[i],
            change.signature,
            last_bar,
        )
    }

    /// Returns the beat position of a bar's downbeat: the inverse of
    /// [`bar_at`](Self::bar_at), for a ruler that iterates bar numbers and asks
    /// where each one goes.
    #[must_use]
    pub fn bar_start(&self, bar: BarNumber) -> Beat {
        let i = self.segment_of_bar(bar);
        let change = self.changes[i];
        change.beat + change.signature.bar_length() * (bar - self.starts[i]).get() as f64
    }
}

#[cfg(test)]
mod tests;
