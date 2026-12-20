use tutti_units::{Seconds, TimecodeFrames};

/// A SMPTE frame rate: the speed of the frames and how the labels count them.
///
/// Every rate that VST3 or VST2 lists with a frames-per-second figure has a variant; the two
/// film rates (16 mm and 35 mm), which have no figure, do not. The variant names follow the
/// VST3 and VST2 names.
///
/// # Two rates are 29.97, and the difference is counting, not speed
///
/// [`Fps2997Df`](Self::Fps2997Df) and [`Fps2997Ndf`](Self::Fps2997Ndf) run at the identical
/// rate: [`ratio`](Self::ratio) returns the same fraction for both. They differ in whether the
/// *labels* skip: drop-frame omits two frame numbers a minute (except every tenth) so the
/// timecode stays aligned with the clock on the wall, while non-drop counts every frame and
/// drifts about 3.6 seconds an hour. Treating one as the other keeps playing at the right speed
/// and reports the wrong position.
///
/// # Two readings of a drop rate
///
/// [`Fps30Df`](Self::Fps30Df) is the two-labels-a-minute rule at an exact 30 frames a second
/// (VST3 "30 drop"); it differs from `Fps2997Df` only in the speed of its frames.
/// [`Fps2498`](Self::Fps2498) is 25000/1001 (about 24.975) frames a second; VST2 labels it
/// "24.976".
///
/// # Examples
///
/// ```
/// use tutti_music::SmpteFrameRate;
///
/// assert!(SmpteFrameRate::Fps2997Df.is_drop_frame());
/// assert!(!SmpteFrameRate::Fps2997Ndf.is_drop_frame());
/// assert_eq!(SmpteFrameRate::Fps2997Df.ratio(), SmpteFrameRate::Fps2997Ndf.ratio());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum SmpteFrameRate {
    /// 24 frames a second (film).
    Fps24,
    /// 23.976 frames a second: 24000/1001.
    Fps2398,
    /// 25 frames a second (PAL video).
    Fps25,
    /// About 24.975 frames a second: 25000/1001. VST2 labels it 24.976.
    Fps2498,
    /// 29.97 frames a second (30000/1001) with drop-frame labels (NTSC video).
    Fps2997Df,
    /// 29.97 frames a second (30000/1001) with every frame labelled.
    Fps2997Ndf,
    /// 30 frames a second (audio and music).
    Fps30,
    /// 30 frames a second with the drop-frame label rule.
    Fps30Df,
    /// 50 frames a second.
    Fps50,
    /// 59.94 frames a second: 60000/1001.
    Fps5994,
    /// 60 frames a second.
    Fps60,
}

impl SmpteFrameRate {
    /// Every rate, in discriminant order.
    pub const ALL: [Self; 11] = [
        Self::Fps24,
        Self::Fps2398,
        Self::Fps25,
        Self::Fps2498,
        Self::Fps2997Df,
        Self::Fps2997Ndf,
        Self::Fps30,
        Self::Fps30Df,
        Self::Fps50,
        Self::Fps5994,
        Self::Fps60,
    ];

    /// Returns the rate as an exact fraction of frames over seconds, `(num, den)`: `24/1`,
    /// `24000/1001`, `30000/1001` for both 29.97 rates, and so on. The 1001 rates cannot be
    /// written exactly as a binary float, so use this fraction for arithmetic over a long span
    /// of time.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::SmpteFrameRate;
    ///
    /// assert_eq!(SmpteFrameRate::Fps2997Df.ratio(), (30_000, 1001));
    /// assert_eq!(SmpteFrameRate::Fps25.ratio(), (25, 1));
    /// ```
    #[must_use]
    pub const fn ratio(self) -> (u64, u64) {
        match self {
            Self::Fps24 => (24, 1),
            Self::Fps2398 => (24_000, 1001),
            Self::Fps25 => (25, 1),
            Self::Fps2498 => (25_000, 1001),
            Self::Fps2997Df | Self::Fps2997Ndf => (30_000, 1001),
            Self::Fps30 | Self::Fps30Df => (30, 1),
            Self::Fps50 => (50, 1),
            Self::Fps5994 => (60_000, 1001),
            Self::Fps60 => (60, 1),
        }
    }

    /// Returns the frames elapsed at `seconds` at this rate: `seconds * num / den` over the
    /// exact [`ratio`](Self::ratio), not rounded, so the fraction of a frame is kept. Round it
    /// as you need: [`SmpteTimecode::from_seconds`] rounds to the nearest frame
    /// ([`TimecodeFrames::round`]); [`TimecodeFrames::floor`] rounds down and the fraction can
    /// be kept as subframes.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::SmpteFrameRate;
    /// use tutti_units::Seconds;
    ///
    /// let frames = SmpteFrameRate::Fps25.to_frames(Seconds::new(2.0));
    /// assert_eq!(frames.get(), 50.0);
    /// ```
    #[must_use]
    pub fn to_frames(self, seconds: Seconds) -> TimecodeFrames {
        let (num, den) = self.ratio();
        TimecodeFrames::new(seconds.get() * num as f64 / den as f64)
    }

    /// Returns the number of frames in a day, `24:00:00:00` itself excluded: where the hours
    /// field wraps around ([`SmpteTimecode::from_frame_count`]). A drop-frame day is 144
    /// ten-minute spans of 17 982 frames, so it is shorter than 24 hours at 30 labels a second.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::SmpteFrameRate;
    ///
    /// assert_eq!(SmpteFrameRate::Fps30.frames_per_day(), 2_592_000);
    /// assert_eq!(SmpteFrameRate::Fps30Df.frames_per_day(), 2_589_408);
    /// ```
    #[must_use]
    pub const fn frames_per_day(self) -> u64 {
        if self.is_drop_frame() {
            144 * DROP_FRAMES_PER_TEN_MINUTES
        } else {
            86_400 * self.labels_per_second()
        }
    }

    /// Returns the frame number within the day of the frame `frames` frames after `00:00:00:00`
    /// on a 24-hour clock, before it for a negative count. The result wraps around, so it is
    /// always below [`frames_per_day`](Self::frames_per_day) (the wrap at 24 hours is defined
    /// by SMPTE ST 12-1).
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::SmpteFrameRate;
    ///
    /// let rate = SmpteFrameRate::Fps25;
    /// assert_eq!(rate.frame_of_day(-1), rate.frames_per_day() - 1);
    /// assert_eq!(rate.frame_of_day(rate.frames_per_day() as i64), 0);
    /// ```
    #[must_use]
    pub const fn frame_of_day(self, frames: i64) -> u64 {
        let day = self.frames_per_day();
        let rem = frames.unsigned_abs() % day;
        if frames < 0 && rem != 0 {
            day - rem
        } else {
            rem
        }
    }

    /// Returns how long one frame lasts: `den / num` of the exact [`ratio`](Self::ratio).
    /// [`to_frames`](Self::to_frames) is its inverse.
    #[must_use]
    pub fn frame_period(self) -> Seconds {
        let (num, den) = self.ratio();
        Seconds::new(den as f64 / num as f64)
    }

    /// Returns the number of frame labels in a second: the count at which the `FF` field wraps
    /// around, the rate rounded up (30 for the 29.97 rates, 60 for 59.94).
    #[must_use]
    pub const fn labels_per_second(self) -> u64 {
        let (num, den) = self.ratio();
        num.div_ceil(den)
    }

    /// Returns whether frame numbers are skipped to keep the timecode in step with the clock on
    /// the wall.
    ///
    /// True for [`Fps2997Df`](Self::Fps2997Df) and [`Fps30Df`](Self::Fps30Df). Code that
    /// ignores this gives timecode that is correct frame by frame and wrong by seconds after an
    /// hour.
    #[must_use]
    pub const fn is_drop_frame(self) -> bool {
        matches!(self, Self::Fps2997Df | Self::Fps30Df)
    }
}

impl core::fmt::Display for SmpteFrameRate {
    /// Writes the rate as frames a second, with `DF` for a drop-frame count and `NDF` for the
    /// non-drop 29.97: `24`, `23.976`, `29.97 DF`, `30 DF`. [`Fps2498`](Self::Fps2498) is
    /// written `24.976`, as VST2 labels it.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::Fps24 => "24",
            Self::Fps2398 => "23.976",
            Self::Fps25 => "25",
            Self::Fps2498 => "24.976",
            Self::Fps2997Df => "29.97 DF",
            Self::Fps2997Ndf => "29.97 NDF",
            Self::Fps30 => "30",
            Self::Fps30Df => "30 DF",
            Self::Fps50 => "50",
            Self::Fps5994 => "59.94",
            Self::Fps60 => "60",
        })
    }
}

// The frames in ten minutes of drop-frame labels: the first minute keeps all 1800 labels and
// the other nine drop two.
const DROP_FRAMES_PER_TEN_MINUTES: u64 = 17_982;

/// A SMPTE timecode `HH:MM:SS:FF` at a [`SmpteFrameRate`].
///
/// The fields are labels, not a duration: with a drop-frame rate some labels never occur, so
/// arithmetic on the fields directly is wrong. Convert with [`to_seconds`](Self::to_seconds)
/// or [`frame_count`](Self::frame_count) before doing arithmetic.
///
/// # Examples
///
/// ```
/// use tutti_music::{SmpteFrameRate, SmpteTimecode};
/// use tutti_units::Seconds;
///
/// // Drop-frame skips the labels 00 and 01 of a minute not divisible by ten, so
/// // frame 1800 (60.06 s at 29.97 fps) is labelled 00:01:00:02, not 00:01:00:00.
/// let rate = SmpteFrameRate::Fps2997Df;
/// let one_minute = SmpteTimecode::from_seconds(Seconds::new(60.06), rate).unwrap();
/// assert_eq!(one_minute.to_string(), "00:01:00:02");
/// assert_eq!(one_minute.frame_count(), 1800);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(try_from = "SmpteTimecodeRaw", into = "SmpteTimecodeRaw")
)]
pub struct SmpteTimecode {
    hours: u8,
    minutes: u8,
    seconds: u8,
    frames: u8,
    frame_rate: SmpteFrameRate,
}

// The written form of a `SmpteTimecode`: its labels as they are, checked against the rate by
// `TryFrom` when read back.
#[cfg(feature = "serde")]
#[derive(serde::Serialize, serde::Deserialize)]
struct SmpteTimecodeRaw {
    hours: u8,
    minutes: u8,
    seconds: u8,
    frames: u8,
    frame_rate: SmpteFrameRate,
}

/// Returned when a timecode built from its labels has a frame number that is not below the
/// rate's labels per second, or another field out of range. Reading one with serde returns it
/// too.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, thiserror::Error)]
#[error("a timecode frame label is out of range for its frame rate")]
pub struct TryFromSmpteTimecodeError;

/// Builds a timecode from `(hours, minutes, seconds, frames, frame_rate)`, refusing labels the
/// rate does not have. It is [`SmpteTimecode::new`] with an error.
///
/// ```
/// use tutti_music::{SmpteFrameRate, SmpteTimecode, TryFromSmpteTimecodeError};
///
/// let rate = SmpteFrameRate::Fps25;
/// assert!(SmpteTimecode::try_from((1, 2, 3, 24, rate)).is_ok());
/// assert_eq!(SmpteTimecode::try_from((1, 0, 0, 25, rate)), Err(TryFromSmpteTimecodeError));
/// ```
impl TryFrom<(u8, u8, u8, u8, SmpteFrameRate)> for SmpteTimecode {
    type Error = TryFromSmpteTimecodeError;

    fn try_from(
        (hours, minutes, seconds, frames, rate): (u8, u8, u8, u8, SmpteFrameRate),
    ) -> Result<Self, Self::Error> {
        Self::new(hours, minutes, seconds, frames, rate).ok_or(TryFromSmpteTimecodeError)
    }
}

#[cfg(feature = "serde")]
impl From<SmpteTimecode> for SmpteTimecodeRaw {
    fn from(t: SmpteTimecode) -> Self {
        Self {
            hours: t.hours,
            minutes: t.minutes,
            seconds: t.seconds,
            frames: t.frames,
            frame_rate: t.frame_rate,
        }
    }
}

#[cfg(feature = "serde")]
impl TryFrom<SmpteTimecodeRaw> for SmpteTimecode {
    type Error = TryFromSmpteTimecodeError;

    fn try_from(raw: SmpteTimecodeRaw) -> Result<Self, Self::Error> {
        Self::new(
            raw.hours,
            raw.minutes,
            raw.seconds,
            raw.frames,
            raw.frame_rate,
        )
        .ok_or(TryFromSmpteTimecodeError)
    }
}

impl SmpteTimecode {
    /// Returns `00:00:00:00` at `frame_rate`.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::{SmpteFrameRate, SmpteTimecode};
    ///
    /// assert_eq!(SmpteTimecode::zero(SmpteFrameRate::Fps25).to_string(), "00:00:00:00");
    /// ```
    #[must_use]
    pub const fn zero(frame_rate: SmpteFrameRate) -> Self {
        Self {
            hours: 0,
            minutes: 0,
            seconds: 0,
            frames: 0,
            frame_rate,
        }
    }

    /// Returns the timecode `hours:minutes:seconds:frames` at `frame_rate`, or `None` unless
    /// `hours` is below 24, `minutes` and `seconds` are below 60 and `frames` is below
    /// [`labels_per_second`](SmpteFrameRate::labels_per_second). (MIDI Time Code carries hours
    /// in five bits; a clock uses 24 of the 32 values.)
    ///
    /// The labels that a drop-frame minute leaves out (`;00` and `;01`) are accepted, and
    /// [`frame_count`](Self::frame_count) reads each as the next label that does occur.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::{SmpteFrameRate, SmpteTimecode};
    ///
    /// let rate = SmpteFrameRate::Fps25;
    /// assert!(SmpteTimecode::new(1, 0, 0, 24, rate).is_some());
    /// // At 25 frames a second the frame number stops at 24.
    /// assert!(SmpteTimecode::new(1, 0, 0, 25, rate).is_none());
    /// ```
    #[must_use]
    pub const fn new(
        hours: u8,
        minutes: u8,
        seconds: u8,
        frames: u8,
        frame_rate: SmpteFrameRate,
    ) -> Option<Self> {
        if hours < 24
            && minutes < 60
            && seconds < 60
            && (frames as u64) < frame_rate.labels_per_second()
        {
            Some(Self {
                hours,
                minutes,
                seconds,
                frames,
                frame_rate,
            })
        } else {
            None
        }
    }

    /// Returns the hours, from 0 to 23.
    #[must_use]
    pub const fn hours(self) -> u8 {
        self.hours
    }

    /// Returns the minutes, from 0 to 59.
    #[must_use]
    pub const fn minutes(self) -> u8 {
        self.minutes
    }

    /// Returns the seconds, from 0 to 59.
    #[must_use]
    pub const fn seconds(self) -> u8 {
        self.seconds
    }

    /// Returns the frame number within the second, below the frame rate's
    /// [`labels_per_second`](SmpteFrameRate::labels_per_second).
    #[must_use]
    pub const fn frames(self) -> u8 {
        self.frames
    }

    /// Returns the frame rate the timecode is counted at.
    #[must_use]
    pub const fn frame_rate(self) -> SmpteFrameRate {
        self.frame_rate
    }
}

impl core::fmt::Display for SmpteTimecode {
    /// Writes the usual `HH:MM:SS:FF` form: colon-separated and padded with zeros.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "{:02}:{:02}:{:02}:{:02}",
            self.hours, self.minutes, self.seconds, self.frames
        )
    }
}

impl SmpteTimecode {
    /// Returns the time elapsed since `00:00:00:00`.
    ///
    /// It counts through [`frame_count`](Self::frame_count), so drop-frame labels are turned
    /// into the frames that actually elapsed. Non-drop 29.97 labels are counted at face value,
    /// at 30000/1001 frames a second.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::{SmpteFrameRate, SmpteTimecode};
    /// use tutti_units::Seconds;
    ///
    /// let one_hour = SmpteTimecode::new(1, 0, 0, 0, SmpteFrameRate::Fps25).unwrap();
    /// assert_eq!(one_hour.to_seconds(), Seconds::new(3600.0));
    /// ```
    #[must_use]
    pub fn to_seconds(self) -> Seconds {
        let (num, den) = self.frame_rate.ratio();
        Seconds::new(self.frame_count() as f64 * den as f64 / num as f64)
    }

    /// Returns the number of frames elapsed since `00:00:00:00`.
    ///
    /// With a drop-frame rate this leaves out the labels `;00` and `;01` that every minute not
    /// divisible by ten omits (SMPTE 12M). A label that cannot occur in drop-frame is counted
    /// as the next label that does.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::{SmpteFrameRate, SmpteTimecode};
    ///
    /// let rate = SmpteFrameRate::Fps2997Df;
    /// // The label 00:01:00:00 never occurs; it is counted as 00:01:00:02, frame 1800.
    /// let label = SmpteTimecode::new(0, 1, 0, 0, rate).unwrap();
    /// assert_eq!(label.frame_count(), 1800);
    /// ```
    pub fn frame_count(self) -> u64 {
        let per_sec = self.frame_rate.labels_per_second();
        let minutes = u64::from(self.hours) * 60 + u64::from(self.minutes);
        let mut frames = u64::from(self.frames);
        // `;00` and `;01` do not exist in a minute not divisible by ten: they
        // count as `;02`, the next label that does.
        let dropped_label =
            self.frame_rate.is_drop_frame() && self.seconds == 0 && minutes % 10 != 0;
        if dropped_label {
            frames = frames.max(2);
        }
        let labelled = (minutes * 60 + u64::from(self.seconds)) * per_sec + frames;
        if self.frame_rate.is_drop_frame() {
            labelled.saturating_sub(2 * (minutes - minutes / 10))
        } else {
            labelled
        }
    }

    /// Returns the label of the frame nearest `seconds` at `frame_rate`. It rounds rather than
    /// rounding down, so a time a hair short of a frame boundary reads as that frame.
    ///
    /// Returns `None` for a time no label names: before zero, NaN or infinite, or past the
    /// last label of the day, whose hours field ends at 23 (a time that rounds up to the 24th
    /// hour included). Non-drop 29.97 counts its labels at face value, 30 a second, so its
    /// labels run on to 86 486.4 s.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::{SmpteFrameRate, SmpteTimecode};
    /// use tutti_units::Seconds;
    ///
    /// let rate = SmpteFrameRate::Fps30;
    /// let at = |s| SmpteTimecode::from_seconds(Seconds::new(s), rate);
    /// assert_eq!(at(3661.5).unwrap().to_string(), "01:01:01:15");
    /// assert_eq!(at(-1.0), None);
    /// assert_eq!(at(86_400.0), None);
    /// ```
    #[must_use]
    pub fn from_seconds(seconds: Seconds, frame_rate: SmpteFrameRate) -> Option<Self> {
        let count = nearest_frame(seconds, frame_rate)?;
        let label = Self::from_frame_count(count, frame_rate);
        // A time that rounds up to the 24th hour wrapped its hours: its label
        // does not count back to it.
        (label.frame_count() == count).then_some(label)
    }

    /// Returns the label of frame number `count` since `00:00:00:00` at `frame_rate`: the
    /// inverse of [`frame_count`](Self::frame_count). Hours wrap around at 24.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::{SmpteFrameRate, SmpteTimecode};
    ///
    /// let label = SmpteTimecode::from_frame_count(1800, SmpteFrameRate::Fps2997Df);
    /// assert_eq!(label.to_string(), "00:01:00:02");
    /// ```
    #[must_use]
    pub fn from_frame_count(count: u64, frame_rate: SmpteFrameRate) -> Self {
        let per_sec = frame_rate.labels_per_second();
        let labelled = if frame_rate.is_drop_frame() {
            let (tens, rem) = (
                count / DROP_FRAMES_PER_TEN_MINUTES,
                count % DROP_FRAMES_PER_TEN_MINUTES,
            );
            let dropped = if rem < 2 { 0 } else { 2 * ((rem - 2) / 1798) };
            count + 18 * tens + dropped
        } else {
            count
        };
        let secs = labelled / per_sec;
        Self {
            hours: (secs / 3600 % 24) as u8,
            minutes: (secs / 60 % 60) as u8,
            seconds: (secs % 60) as u8,
            frames: (labelled % per_sec) as u8,
            frame_rate,
        }
    }
}

const HOURS_BITS: u32 = 5;
const MINUTES_BITS: u32 = 6;
const SECONDS_BITS: u32 = 6;
const FRAMES_BITS: u32 = 8;

impl SmpteTimecode {
    /// Packs the timecode into a `u32`: hours in bits 0 to 4, minutes in 5 to 10, seconds in 11
    /// to 16, frames in 17 to 24 and the frame rate in the bits above that.
    /// [`from_bits`](Self::from_bits) is the inverse. Useful for storing a timecode in a single
    /// atomic.
    ///
    /// # Examples
    ///
    /// ```
    /// use tutti_music::{SmpteFrameRate, SmpteTimecode};
    ///
    /// let t = SmpteTimecode::new(1, 2, 3, 4, SmpteFrameRate::Fps30).unwrap();
    /// assert_eq!(SmpteTimecode::from_bits(t.to_bits()), Some(t));
    /// ```
    #[must_use]
    pub const fn to_bits(self) -> u32 {
        let minutes = (self.minutes as u32) << HOURS_BITS;
        let seconds = (self.seconds as u32) << (HOURS_BITS + MINUTES_BITS);
        let frames = (self.frames as u32) << (HOURS_BITS + MINUTES_BITS + SECONDS_BITS);
        let rate =
            (self.frame_rate as u32) << (HOURS_BITS + MINUTES_BITS + SECONDS_BITS + FRAMES_BITS);
        self.hours as u32 | minutes | seconds | frames | rate
    }

    /// Returns the timecode that `bits` holds, or `None` for a word that
    /// [`to_bits`](Self::to_bits) never gives: a field out of range, a frame number past the
    /// rate's, or an unknown frame rate.
    #[must_use]
    pub const fn from_bits(bits: u32) -> Option<Self> {
        const fn field(bits: u32, shift: u32, width: u32) -> u8 {
            ((bits >> shift) & ((1 << width) - 1)) as u8
        }
        let rate = bits >> (HOURS_BITS + MINUTES_BITS + SECONDS_BITS + FRAMES_BITS);
        if rate as usize >= SmpteFrameRate::ALL.len() {
            return None;
        }
        let hours = field(bits, 0, HOURS_BITS);
        let minutes = field(bits, HOURS_BITS, MINUTES_BITS);
        let seconds = field(bits, HOURS_BITS + MINUTES_BITS, SECONDS_BITS);
        let frames = field(bits, HOURS_BITS + MINUTES_BITS + SECONDS_BITS, FRAMES_BITS);
        Self::new(
            hours,
            minutes,
            seconds,
            frames,
            SmpteFrameRate::ALL[rate as usize],
        )
    }
}

/// The frame count of the frame nearest `seconds`: `None` before zero, for NaN
/// and the infinities, and past 2^53 frames (where a count is no longer exact).
fn nearest_frame(seconds: Seconds, frame_rate: SmpteFrameRate) -> Option<u64> {
    if !seconds.get().is_finite() || seconds.get() < 0.0 {
        return None;
    }
    let frames = frame_rate.to_frames(seconds).round();
    (frames < 1 << 53).then_some(frames)
}

#[cfg(test)]
mod tests;
