use tutti_units::{Beat, Bpm};

/// The way the tempo gets from one [`TempoPoint`] to the next.
///
/// # Examples
///
/// The two ramps from 120 to 180 over four beats take slightly different times:
///
/// ```
/// use tutti_tempo::{TempoMap, TempoPoint};
/// use tutti_units::{Beat, Bpm};
///
/// let (slow, fast) = (Bpm::new(120.0).unwrap(), Bpm::new(180.0).unwrap());
/// let end = TempoPoint::step(Beat::new(4.0), fast);
/// let by_time = TempoMap::new([TempoPoint::ramp_time(Beat::ZERO, slow), end])?;
/// let by_beats = TempoMap::new([TempoPoint::ramp_beats(Beat::ZERO, slow), end])?;
///
/// assert!((by_time.seconds_at(Beat::new(4.0)).get() - 1.6).abs() < 1e-9);
/// // 4 beats / (3 - 2 beats per second) * ln(3 / 2).
/// assert!((by_beats.seconds_at(Beat::new(4.0)).get() - 4.0 * 1.5_f64.ln()).abs() < 1e-9);
/// # Ok::<(), tutti_tempo::TempoError>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Transition {
    /// The tempo stays the same and changes at once at the next point.
    Step,
    /// The tempo changes by the same amount every second until the next point.
    ///
    /// CLAP's `tempo_inc`, a fixed increase at every sample, is this kind of change.
    RampTime {
        /// The tempo reached at the next point's beat.
        ///
        /// `None` means the next point's tempo, so there is no jump. `Some(t)` glides to `t` and then
        /// jumps to the next point's tempo. [`TempoMap::new`](crate::TempoMap::new) turns an end equal
        /// to that tempo into `None`.
        end: Option<Bpm>,
    },
    /// The tempo changes by the same amount every beat until the next point.
    ///
    /// The time passed is then a logarithm of the beats. The Ardour recording program offers this
    /// kind of ramp.
    RampBeats {
        /// The tempo reached at the next point's beat, as for [`RampTime`](Self::RampTime).
        end: Option<Bpm>,
    },
}

/// A change of tempo: a beat, the tempo there, and how it moves on.
///
/// Build one with [`step`](Self::step), [`ramp_time`](Self::ramp_time) or
/// [`ramp_beats`](Self::ramp_beats). Nothing is checked until the points go into
/// [`TempoMap::new`](crate::TempoMap::new).
///
/// The last point cannot be a ramp, since it has no tempo to glide to.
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
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TempoPoint {
    /// The beat where this tempo starts.
    pub beat: Beat,
    /// The tempo at `beat`.
    pub tempo: Bpm,
    /// How the tempo gets from this point to the next.
    pub transition: Transition,
}

impl TempoPoint {
    /// Creates a point where the tempo jumps to `tempo` and stays.
    ///
    /// [`TempoPoint`] has an example.
    #[must_use]
    pub const fn step(beat: Beat, tempo: Bpm) -> Self {
        Self {
            beat,
            tempo,
            transition: Transition::Step,
        }
    }

    /// Creates a point whose tempo glides to the next one, evenly in time.
    ///
    /// This is [`Transition::RampTime`]. The map needs a point after it.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_tempo::{TempoMap, TempoPoint, TempoError};
    /// use tutti_units::{Beat, Bpm};
    ///
    /// let ramp = TempoPoint::ramp_time(Beat::ZERO, Bpm::new(100.0).unwrap());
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

    /// Creates a point whose tempo glides to the next one, evenly over the beats.
    ///
    /// This is [`Transition::RampBeats`]. The map needs a point after it.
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
