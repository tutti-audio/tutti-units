use crate::{BarCount, BarNumber, BeatsPerBar, NoteValue};
use alloc::vec;
use alloc::vec::Vec;
use tutti_units::{Beat, BeatDuration};

/// How beats are grouped into bars, such as 4/4 or 7/8.
///
/// The top number is how many beats a bar has. The bottom number is which note gets one beat: 4
/// for a quarter note, 8 for an eighth.
///
/// A `TimeSignature` answers questions about bars for a piece that keeps one signature, with bar 1
/// at beat 0. When the signature changes, use a [`MeterMap`].
///
/// # Examples
///
/// In 7/8 a bar is seven eighth notes, which is three and a half quarter notes:
///
/// ```
/// use tutti_music::{BarNumber, TimeSignature};
/// use tutti_units::{Beat, BeatDuration};
///
/// let sig = TimeSignature::from_numbers(7, 8).unwrap();
/// assert_eq!(sig.bar_length(), BeatDuration::new(3.5));
/// assert_eq!(sig.bar_at(Beat::new(4.0)).bar, BarNumber::new(2));
/// ```
///
/// # Beats are quarter notes
///
/// Positions are a [`Beat`] in quarter notes whatever the signature, so tempo and time signature
/// stay independent. The *notated* beat is the one in the signature: an eighth in 7/8, half a
/// quarter note.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TimeSignature {
    beats_per_bar: BeatsPerBar,
    note_value: NoteValue,
}

impl TimeSignature {
    /// Creates a signature from its top and bottom numbers.
    ///
    /// Returns `None` unless `beats_per_bar` is from 1 to 64 and `note_value` is a power of two
    /// from 1 to 64.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::{BeatsPerBar, NoteValue, TimeSignature};
    ///
    /// let seven_eight = TimeSignature::from_numbers(7, 8).unwrap();
    /// assert_eq!(seven_eight.beats_per_bar(), BeatsPerBar::new(7).unwrap()); // the top
    /// assert_eq!(seven_eight.note_value(), NoteValue::EIGHTH); // the bottom
    /// assert!(TimeSignature::from_numbers(4, 5).is_none());
    /// ```
    #[inline]
    #[must_use]
    pub const fn from_numbers(beats_per_bar: u32, note_value: u32) -> Option<Self> {
        match (BeatsPerBar::new(beats_per_bar), NoteValue::new(note_value)) {
            (Some(beats_per_bar), Some(note_value)) => Some(Self {
                beats_per_bar,
                note_value,
            }),
            _ => None,
        }
    }

    /// Returns the top number: how many notated beats are in a bar. This is not the bar's
    /// length in quarter notes; see [`bar_length`](Self::bar_length).
    ///
    /// See [`from_numbers`](Self::from_numbers#examples) for an example.
    #[inline]
    #[must_use]
    pub const fn beats_per_bar(self) -> BeatsPerBar {
        self.beats_per_bar
    }

    /// Returns the bottom number: the note value that is one notated beat.
    ///
    /// See [`from_numbers`](Self::from_numbers#examples) for an example.
    #[inline]
    #[must_use]
    pub const fn note_value(self) -> NoteValue {
        self.note_value
    }

    /// Returns one bar's length in quarter-note beats. 7/8 is 3.5, not 7.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::TimeSignature;
    /// use tutti_units::BeatDuration;
    ///
    /// let sig = TimeSignature::from_numbers(7, 8).unwrap();
    /// assert_eq!(sig.bar_length(), BeatDuration::new(3.5));
    /// ```
    #[inline]
    #[must_use]
    pub fn bar_length(self) -> BeatDuration {
        BeatDuration::new(
            f64::from(self.beats_per_bar.get()) * 4.0 / f64::from(self.note_value.get()),
        )
    }

    /// Returns one notated beat's length in quarter-note beats: 0.5 in 7/8. A metronome clicks
    /// at this interval.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::TimeSignature;
    /// use tutti_units::BeatDuration;
    ///
    /// let sig = TimeSignature::from_numbers(7, 8).unwrap();
    /// assert_eq!(sig.beat_length(), BeatDuration::new(0.5));
    /// ```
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

/// Where a position in beats falls in bars: the bar, the beat within it and how far past that
/// beat.
///
/// [`TimeSignature::bar_at`] and [`MeterMap::bar_at`] return it.
#[derive(Copy, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct BarPosition {
    /// The bar, counted from 1.
    pub bar: BarNumber,
    /// The notated beat within the bar, counted from 1, up to `signature.beats_per_bar()`.
    pub beat_in_bar: BeatsPerBar,
    /// The position of this bar's first beat.
    pub bar_start: Beat,
    /// How far this position is past the start of the current notated beat, in quarter notes.
    ///
    /// Divide by [`beat_length`](Self::beat_length) for the fraction of the beat, from 0 up to
    /// but not including 1.
    pub fraction: BeatDuration,
    /// The signature in force here.
    pub signature: TimeSignature,
}

impl BarPosition {
    /// Returns whether this position is a bar line: the first notated beat, exactly at its
    /// start. A position any distance past the line, a rounding step included, is not one; for
    /// "in the first beat of a bar" compare [`beat_in_bar`](Self::beat_in_bar) with 1.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::TimeSignature;
    /// use tutti_units::Beat;
    ///
    /// let sig = TimeSignature::from_numbers(4, 4).unwrap();
    /// assert!(sig.bar_at(Beat::new(8.0)).is_downbeat());
    /// assert!(!sig.bar_at(Beat::new(8.0_f64.next_up())).is_downbeat());
    /// assert!(!sig.bar_at(Beat::new(9.0)).is_downbeat());
    /// ```
    #[inline]
    #[must_use]
    pub fn is_downbeat(&self) -> bool {
        self.beat_in_bar.get() == 1 && self.fraction == BeatDuration::ZERO
    }

    /// Returns the position where the current notated beat starts.
    ///
    /// # Examples
    ///
    /// In 4/4, position 9.5 is half way through the beat that starts at 9:
    ///
    /// ```
    /// use tutti_music::TimeSignature;
    /// use tutti_units::{Beat, BeatDuration};
    ///
    /// let pos = TimeSignature::from_numbers(4, 4).unwrap().bar_at(Beat::new(9.5));
    /// assert_eq!(pos.beat_onset(), Beat::new(9.0));
    /// assert_eq!(pos.fraction, BeatDuration::new(0.5));
    /// assert_eq!(pos.beat_length(), BeatDuration::new(1.0));
    /// ```
    #[inline]
    #[must_use]
    pub fn beat_onset(&self) -> Beat {
        self.bar_start + self.signature.beat_length() * (self.beat_in_bar.get() - 1) as f64
    }

    /// Returns the length of a notated beat here, in quarter notes.
    ///
    /// [`beat_onset`](Self::beat_onset) shows it.
    #[inline]
    #[must_use]
    pub fn beat_length(&self) -> BeatDuration {
        self.signature.beat_length()
    }
}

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
/// Shared by [`TimeSignature::bar_at`] and [`MeterMap::bar_at`]: the constant case passes beat 0,
/// bar 1 and no last bar, and [`MeterMap`] passes the start of whichever segment `beat` lands in
/// and, before the last change, the index of that segment's last bar, so a position just under the
/// next change stays in this segment.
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
    // so the bar is resolved against the start itself: the last bar whose start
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
    /// Returns the bar and beat that `beat` falls in, with bar 1 starting at beat 0.
    ///
    /// Every beat has an answer: a NaN beat reads as beat 0, and a beat whose bar number is
    /// beyond the `i64` range (an infinite one included) gives the last bar on its side, with
    /// `bar_start` that bar's start. A negative beat (a pre-roll) is in bar 0 or below.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::{BarNumber, BeatsPerBar, TimeSignature};
    /// use tutti_units::Beat;
    ///
    /// let sig = TimeSignature::from_numbers(4, 4).unwrap();
    /// let pos = sig.bar_at(Beat::new(9.0));
    /// assert_eq!(pos.bar, BarNumber::new(3));
    /// assert_eq!(pos.beat_in_bar, BeatsPerBar::new(2).unwrap());
    /// ```
    #[inline]
    #[must_use]
    pub fn bar_at(&self, beat: Beat) -> BarPosition {
        let beat = if beat.get().is_nan() {
            Beat::ZERO
        } else {
            beat
        };
        bar_position_within(beat, Beat::ZERO, BarNumber::FIRST, *self, None)
    }

    /// Returns the position of a bar's first beat: the inverse of [`bar_at`](Self::bar_at).
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::{BarNumber, TimeSignature};
    /// use tutti_units::Beat;
    ///
    /// let sig = TimeSignature::from_numbers(7, 8).unwrap();
    /// assert_eq!(sig.bar_start(BarNumber::new(3)), Beat::new(7.0));
    /// ```
    #[inline]
    #[must_use]
    pub fn bar_start(&self, bar: BarNumber) -> Beat {
        Beat::ZERO + self.bar_length() * bar.index() as f64
    }
}

/// A change of time signature: from `beat` on, `signature` applies.
#[derive(Copy, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct MeterChange {
    /// The position at which the new signature takes effect. It starts a bar; see
    /// [`MeterMap`].
    pub beat: Beat,
    /// The signature that applies from `beat` until the next change, or for good.
    pub signature: TimeSignature,
}

impl MeterChange {
    /// Creates a change to `signature` at `beat`, as used on [`MeterMap`](MeterMap#examples).
    ///
    /// The beat is checked by [`MeterMap::new`], not here.
    #[inline]
    #[must_use]
    pub const fn new(beat: Beat, signature: TimeSignature) -> Self {
        Self { beat, signature }
    }
}

/// Why [`MeterMap::new`] refused a list of changes: the first fault found in it.
#[derive(Clone, Copy, Debug, PartialEq, thiserror::Error)]
pub enum MeterMapError {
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

/// The first change's beat as text, for [`MeterMapError::NoChangeAtOrigin`].
fn display_first(first: Option<Beat>) -> alloc::string::String {
    match first {
        Some(beat) => alloc::format!("beat {}", beat.get()),
        None => alloc::string::String::from("an empty list"),
    }
}

/// The time signature changes of a piece, in beat order.
///
/// A map always has a change at beat 0, so every beat (a negative pre-roll included) has a
/// signature. Changes are at distinct finite beats, in increasing order; [`MeterMap::new`]
/// refuses a list that is not. Use it where a [`TimeSignature`] is not enough because the
/// signature changes during the piece.
///
/// # A change always begins a bar
///
/// A change's beat is the start of a bar, whatever bar the previous signature was in. If it
/// falls mid-bar, the bar before it is cut short there and the new bar starts at the change, as
/// notation software does. [`MeterMap::new`] therefore has no bar-line check: any distinct
/// increasing beats are accepted. Bar numbering stays whole however many changes precede a
/// position: no fractional bar accumulates.
///
/// ```
/// use tutti_music::{BarNumber, MeterChange, MeterMap, TimeSignature};
/// use tutti_units::Beat;
///
/// // 4/4, then 3/4 from beat 6, two beats into the second bar.
/// let map = MeterMap::new([
///     MeterChange::new(Beat::ZERO, TimeSignature::from_numbers(4, 4).unwrap()),
///     MeterChange::new(Beat::new(6.0), TimeSignature::from_numbers(3, 4).unwrap()),
/// ])
/// .unwrap();
///
/// // Bar 2 ran from beat 4 to beat 6 (two beats), and bar 3 starts at the change.
/// assert_eq!(map.bar_at(Beat::new(5.0)).bar, BarNumber::new(2));
/// assert_eq!(map.bar_start(BarNumber::new(3)), Beat::new(6.0));
/// assert_eq!(map.bar_at(Beat::new(6.0)).bar, BarNumber::new(3));
/// ```
///
/// # Examples
///
/// ```
/// use tutti_music::{BarNumber, BeatsPerBar, MeterChange, MeterMap, TimeSignature};
/// use tutti_units::{Beat, BeatDuration};
///
/// // 4/4 for two bars, then 7/8.
/// let map = MeterMap::new([
///     MeterChange::new(Beat::ZERO, TimeSignature::from_numbers(4, 4).unwrap()),
///     MeterChange::new(Beat::new(8.0), TimeSignature::from_numbers(7, 8).unwrap()),
/// ])
/// .unwrap();
///
/// let pos = map.bar_at(Beat::new(9.0));
/// assert_eq!(pos.bar, BarNumber::new(3));
/// assert_eq!(pos.beat_in_bar, BeatsPerBar::new(3).unwrap()); // third eighth note of the bar
/// assert_eq!(map.signature_at(Beat::new(9.0)).bar_length(), BeatDuration::new(3.5));
/// assert_eq!(map.bar_start(BarNumber::new(4)), Beat::new(11.5));
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct MeterMap {
    changes: Vec<MeterChange>,
    starts: Vec<BarNumber>,
}

// A map is written as its change list alone and read back through `MeterMap::new`, so a list
// that is unsorted, repeats a beat, has no change at beat 0 or holds a non-finite beat fails to
// read with the text of the `MeterMapError`. The bar numbers are worked out again on
// reading, so a file cannot contradict itself.
#[cfg(feature = "serde")]
mod meter_map_serde {
    use super::{MeterChange, MeterMap};
    use alloc::vec::Vec;
    use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};

    #[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
    impl Serialize for MeterMap {
        fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
            self.changes.serialize(s)
        }
    }

    #[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
    impl<'de> Deserialize<'de> for MeterMap {
        fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
            Self::new(Vec::<MeterChange>::deserialize(d)?).map_err(D::Error::custom)
        }
    }
}

impl MeterMap {
    /// Creates a map from `changes`, which must be in increasing beat order, at finite beats,
    /// the first at beat 0. A list that is unsorted, repeats a beat, holds a non-finite beat or
    /// has no change at beat 0 is refused, not repaired.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::{MeterChange, MeterMap, TimeSignature, MeterMapError};
    /// use tutti_units::Beat;
    ///
    /// let four_four = TimeSignature::from_numbers(4, 4).unwrap();
    /// assert!(MeterMap::new([MeterChange::new(Beat::ZERO, four_four)]).is_ok());
    /// assert!(matches!(
    ///     MeterMap::new([MeterChange::new(Beat::new(8.0), four_four)]),
    ///     Err(MeterMapError::NoChangeAtOrigin { first: Some(_) })
    /// ));
    /// ```
    ///
    /// # Errors
    ///
    /// A [`MeterMapError`] for the first fault found: a non-finite beat is reported
    /// before an ordering fault, and a missing change at beat 0 is reported last.
    pub fn new(changes: impl IntoIterator<Item = MeterChange>) -> Result<Self, MeterMapError> {
        let changes: Vec<MeterChange> = changes.into_iter().collect();
        // A NaN compares false against everything, so it is refused before any comparison.
        if let Some((index, change)) = changes
            .iter()
            .enumerate()
            .find(|(_, c)| !c.beat.get().is_finite())
        {
            return Err(MeterMapError::NotFinite {
                index,
                beat: change.beat,
            });
        }
        for (index, pair) in changes.windows(2).enumerate() {
            let (previous, beat) = (pair[0].beat, pair[1].beat);
            if beat == previous {
                return Err(MeterMapError::Duplicate {
                    index: index + 1,
                    beat,
                });
            }
            if beat < previous {
                return Err(MeterMapError::Unsorted {
                    index: index + 1,
                    previous,
                    beat,
                });
            }
        }
        let first = changes.first().map(|c| c.beat);
        if first != Some(Beat::ZERO) {
            return Err(MeterMapError::NoChangeAtOrigin { first });
        }
        let starts = Self::bar_starts(&changes);
        Ok(Self { changes, starts })
    }

    /// Replaces every change by the one signature `signature`, with its bar lines where one of them
    /// is on `bar_line`.
    ///
    /// When beat 0 is not on a bar line of that signature, the map begins with a short bar from
    /// beat 0 up to the first line. The map is the same whichever of its bar lines is given.
    ///
    /// The first call may allocate room for the two changes that takes. The calls after it on the
    /// same map do not, so an audio callback that is told the signature and the bar of each block
    /// can call it.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::{MeterMap, TimeSignature};
    /// use tutti_units::Beat;
    ///
    /// // 3/4 with a bar line on beat 13, so also on beats 1, 4, 7 and 10.
    /// let mut map = MeterMap::default();
    /// map.set_signature(TimeSignature::from_numbers(3, 4).unwrap(), Beat::new(13.0))?;
    /// assert_eq!(map.next_bar_line(Beat::new(2.0)), Beat::new(4.0));
    /// assert_eq!(map.bar_at(Beat::new(14.0)).bar_start, Beat::new(13.0));
    /// # Ok::<(), tutti_music::MeterMapError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`MeterMapError::NotFinite`] if `bar_line` is NaN or infinite; the map is unchanged.
    pub fn set_signature(
        &mut self,
        signature: TimeSignature,
        bar_line: Beat,
    ) -> Result<(), MeterMapError> {
        if !bar_line.get().is_finite() {
            return Err(MeterMapError::NotFinite {
                index: 0,
                beat: bar_line,
            });
        }
        let length = signature.bar_length().get();
        // The first line from beat 0 on. A remainder within rounding of a whole bar is on beat 0.
        let floor = libm::floor(bar_line.get() / length);
        let first = bar_line.get() - floor * length;
        let short = (first / length).min(1.0 - first / length) > BAR_COUNT_EPSILON;

        self.changes.clear();
        self.starts.clear();
        self.changes.reserve(2);
        self.starts.reserve(2);
        self.changes.push(MeterChange::new(Beat::ZERO, signature));
        self.starts.push(BarNumber::FIRST);
        if short {
            self.changes
                .push(MeterChange::new(Beat::new(first), signature));
            self.starts.push(BarNumber::FIRST + BarCount::new(1));
        }
        Ok(())
    }

    /// The bar number each change starts on.
    ///
    /// A change always begins a bar, so a stretch that does not divide evenly ends in a short
    /// bar, and that bar still counts: the count rounds up, with at least one bar per stretch,
    /// so no two changes share a bar number. The epsilon absorbs float error on a stretch that
    /// is an exact multiple of its bar length, which must not be rounded up to one bar too many.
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

    /// Returns the first bar line at or after `beat`.
    ///
    /// The bar lines are the beats [`bar_start`](Self::bar_start) gives, and the comparison is
    /// exact: a beat on a line gives that line, and any beat past it gives the next one. So the
    /// first line strictly after `beat` is the line at or after the next `f64`:
    /// `next_bar_line(Beat::new(beat.get().next_up()))`. A beat that was computed, and may be a
    /// rounding step past the line it means, is past it; a caller that has such a beat asks from
    /// as far before it as its own arithmetic can err.
    ///
    /// A NaN beat reads as beat 0. A beat past the last bar number in the `i64` range gives a
    /// line that is not after it.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::{MeterChange, MeterMap, TimeSignature};
    /// use tutti_units::Beat;
    ///
    /// // 4/4 for two bars, then 7/8.
    /// let map = MeterMap::new([
    ///     MeterChange::new(Beat::ZERO, TimeSignature::from_numbers(4, 4).unwrap()),
    ///     MeterChange::new(Beat::new(8.0), TimeSignature::from_numbers(7, 8).unwrap()),
    /// ])
    /// .unwrap();
    /// assert_eq!(map.next_bar_line(Beat::new(9.0)), Beat::new(11.5));
    /// assert_eq!(map.next_bar_line(Beat::new(8.0)), Beat::new(8.0));
    /// // Strictly after the line at beat 8.
    /// assert_eq!(map.next_bar_line(Beat::new(8.0_f64.next_up())), Beat::new(11.5));
    /// ```
    #[must_use]
    pub fn next_bar_line(&self, beat: Beat) -> Beat {
        let position = self.bar_at(beat);
        if position.bar_start < beat {
            self.bar_start(position.bar + BarCount::new(1))
        } else {
            position.bar_start
        }
    }

    /// Returns a copy of this map in which `signature` applies from `at` on, replacing every
    /// change from `at` onwards. Returns `Ok(None)` if the result would equal this map
    /// (`signature` is already in force at `at` and no change follows).
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::{MeterMap, TimeSignature};
    /// use tutti_units::Beat;
    ///
    /// let map = MeterMap::default(); // 4/4
    /// let three_four = TimeSignature::from_numbers(3, 4).unwrap();
    /// let changed = map.with_change_at(Beat::new(8.0), three_four).unwrap().unwrap();
    /// assert_eq!(changed.signature_at(Beat::new(9.0)), three_four);
    /// // 4/4 is already in force at beat 8: nothing changes.
    /// assert_eq!(map.with_change_at(Beat::new(8.0), TimeSignature::default()), Ok(None));
    /// ```
    ///
    /// # Errors
    ///
    /// A [`MeterMapError`] when `at` is not a beat a change can take: not
    /// finite, or before beat 0.
    pub fn with_change_at(
        &self,
        at: Beat,
        signature: TimeSignature,
    ) -> Result<Option<Self>, MeterMapError> {
        if self.signature_at(at) == signature && self.changes.last().is_some_and(|c| c.beat <= at) {
            return Ok(None);
        }
        let kept = self.changes.iter().filter(|c| c.beat < at).copied();
        Self::new(kept.chain([MeterChange::new(at, signature)])).map(Some)
    }

    /// Returns the beat of the first change after `beat`, or `None` if the signature in force
    /// at `beat` stays for good.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::{MeterChange, MeterMap, TimeSignature};
    /// use tutti_units::Beat;
    ///
    /// let map = MeterMap::new([
    ///     MeterChange::new(Beat::ZERO, TimeSignature::from_numbers(4, 4).unwrap()),
    ///     MeterChange::new(Beat::new(8.0), TimeSignature::from_numbers(7, 8).unwrap()),
    /// ])
    /// .unwrap();
    /// assert_eq!(map.change_after(Beat::ZERO), Some(Beat::new(8.0)));
    /// assert_eq!(map.change_after(Beat::new(8.0)), None);
    /// ```
    #[inline]
    #[must_use]
    pub fn change_after(&self, beat: Beat) -> Option<Beat> {
        self.changes
            .get(self.changes.partition_point(|c| c.beat <= beat))
            .map(|c| c.beat)
    }

    /// Returns the changes, in beat order. There is always at least one.
    #[inline]
    pub fn changes(&self) -> &[MeterChange] {
        &self.changes
    }

    /// Returns the bar number each change starts on, in the same order as
    /// [`changes`](Self::changes).
    ///
    /// A short bar before a change that falls mid-bar still counts, so no two changes share a
    /// bar number.
    #[inline]
    pub fn bar_numbers(&self) -> &[BarNumber] {
        &self.starts
    }
}

impl Default for MeterMap {
    /// A map with one change: 4/4 from beat 0.
    fn default() -> Self {
        Self {
            changes: vec![MeterChange::new(Beat::ZERO, TimeSignature::default())],
            starts: vec![BarNumber::FIRST],
        }
    }
}

impl MeterMap {
    /// Returns the signature in force at `beat`; before beat 0 it is the first change's.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::{MeterChange, MeterMap, TimeSignature};
    /// use tutti_units::Beat;
    ///
    /// let seven_eight = TimeSignature::from_numbers(7, 8).unwrap();
    /// let map = MeterMap::new([
    ///     MeterChange::new(Beat::ZERO, TimeSignature::from_numbers(4, 4).unwrap()),
    ///     MeterChange::new(Beat::new(8.0), seven_eight),
    /// ])
    /// .unwrap();
    /// assert_eq!(map.signature_at(Beat::new(8.0)), seven_eight);
    /// ```
    #[inline]
    #[must_use]
    pub fn signature_at(&self, beat: Beat) -> TimeSignature {
        self.changes[self.segment_at(beat)].signature
    }

    /// Returns the bar and beat that `beat` falls in, across the map's changes.
    ///
    /// Every beat has an answer: a NaN beat reads as beat 0, and a beat whose bar number is
    /// beyond the `i64` range (an infinite one included) gives the last bar on its side, with
    /// `bar_start` that bar's start.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::{BarNumber, MeterMap};
    /// use tutti_units::Beat;
    ///
    /// let map = MeterMap::default(); // 4/4
    /// assert_eq!(map.bar_at(Beat::new(5.0)).bar, BarNumber::new(2));
    /// ```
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

    /// Returns the position of a bar's first beat: the inverse of [`bar_at`](Self::bar_at).
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::{BarNumber, MeterChange, MeterMap, TimeSignature};
    /// use tutti_units::Beat;
    ///
    /// let map = MeterMap::new([
    ///     MeterChange::new(Beat::ZERO, TimeSignature::from_numbers(4, 4).unwrap()),
    ///     MeterChange::new(Beat::new(8.0), TimeSignature::from_numbers(7, 8).unwrap()),
    /// ])
    /// .unwrap();
    /// assert_eq!(map.bar_start(BarNumber::new(4)), Beat::new(11.5));
    /// ```
    #[must_use]
    pub fn bar_start(&self, bar: BarNumber) -> Beat {
        let i = self.segment_of_bar(bar);
        let change = self.changes[i];
        change.beat + change.signature.bar_length() * (bar - self.starts[i]).get() as f64
    }
}

#[cfg(test)]
mod tests;
