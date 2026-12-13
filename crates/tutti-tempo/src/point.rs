use tutti_units::{Beat, Bpm};

/// How the tempo goes from one [`TempoPoint`] to the next.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Transition {
    /// The tempo stays the same until the next point, where it changes at once.
    Step,
    /// The tempo changes by the same amount every second until the next point, up to `end`.
    ///
    /// CLAP's `tempo_inc` (a constant increment per sample) is this kind of change.
    RampTime {
        /// The tempo reached at the next point's beat. `None` means the next point's tempo, so
        /// the tempo is continuous. `Some(t)` ramps to `t` and then jumps to the next point's
        /// tempo at that same beat. [`TempoMap::new`](crate::TempoMap::new) turns an end equal
        /// to the next point's tempo into `None`.
        end: Option<Bpm>,
    },
    /// The tempo changes in proportion to the beats travelled until the next point, up to
    /// `end`, so time is a logarithm of beats. Ardour offers this kind of ramp.
    RampBeats {
        /// The tempo reached at the next point's beat, as for [`RampTime`](Self::RampTime).
        end: Option<Bpm>,
    },
}

/// A tempo change: from `beat` the tempo is `tempo`, and `transition` says how it gets to the
/// next point's tempo.
///
/// Build one with [`step`](Self::step), [`ramp_time`](Self::ramp_time) or
/// [`ramp_beats`](Self::ramp_beats). A point is not checked until it goes into
/// [`TempoMap::new`](crate::TempoMap::new); a list whose last point ramps is refused
/// ([`TempoError::RampWithoutEnd`](crate::TempoError::RampWithoutEnd)), since a ramp needs a
/// next point to reach.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TempoPoint {
    /// The beat at which this tempo starts.
    pub beat: Beat,
    /// The tempo at `beat`.
    pub tempo: Bpm,
    /// How the tempo gets from this point to the next.
    pub transition: Transition,
}

impl TempoPoint {
    /// Creates a point where the tempo changes at once to `tempo` at `beat` and stays there
    /// until the next point.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_tempo::{TempoPoint, Transition};
    /// use tutti_units::{Beat, Bpm};
    ///
    /// let point = TempoPoint::step(Beat::new(8.0), Bpm::new(140.0).unwrap());
    /// assert_eq!(point.transition, Transition::Step);
    /// ```
    #[must_use]
    pub const fn step(beat: Beat, tempo: Bpm) -> Self {
        Self {
            beat,
            tempo,
            transition: Transition::Step,
        }
    }

    /// Creates a point with `tempo` at `beat` that ramps to the next point's tempo, with the
    /// tempo changing in proportion to time ([`Transition::RampTime`]). There must be a next
    /// point.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_tempo::{TempoMap, TempoPoint, TempoError};
    /// use tutti_units::{Beat, Bpm};
    ///
    /// let ramp = TempoPoint::ramp_time(Beat::ZERO, Bpm::new(100.0).unwrap());
    /// // A ramp cannot be the last point.
    /// assert_eq!(TempoMap::new([ramp]), Err(TempoError::RampWithoutEnd));
    /// ```
    #[must_use]
    pub const fn ramp_time(beat: Beat, tempo: Bpm) -> Self {
        Self {
            beat,
            tempo,
            transition: Transition::RampTime { end: None },
        }
    }

    /// Creates a point with `tempo` at `beat` that ramps to the next point's tempo, with the
    /// tempo changing in proportion to beats ([`Transition::RampBeats`]). There must be a next
    /// point.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_tempo::{TempoMap, TempoPoint};
    /// use tutti_units::{Beat, Bpm};
    ///
    /// let map = TempoMap::new([
    ///     TempoPoint::ramp_beats(Beat::ZERO, Bpm::new(100.0).unwrap()),
    ///     TempoPoint::step(Beat::new(4.0), Bpm::new(200.0).unwrap()),
    /// ])?;
    /// assert_eq!(map.tempo_at(Beat::ZERO), Bpm::new(100.0).unwrap());
    /// # Ok::<(), tutti_tempo::TempoError>(())
    /// ```
    #[must_use]
    pub const fn ramp_beats(beat: Beat, tempo: Bpm) -> Self {
        Self {
            beat,
            tempo,
            transition: Transition::RampBeats { end: None },
        }
    }
}
