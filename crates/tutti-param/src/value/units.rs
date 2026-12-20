//! The units a param can be in: each is a [`ParamValue`] by its [`ByUnit`] encoding.

use tutti_units::{
    AllPassCoefficient, Amplitude, ArcDegrees, Azimuth, Beat, BeatDuration, Bipolar, BitDepth, Bpm,
    Cents, CompressionRatio, Db, Drive, Elevation, Feedback, FiniteDb, FramesPerBeat,
    FrequencyRatio, Gain, HoldFactor, Hz, Metres, Mix, ModulationIndex, NonNegativeHz, Normalized,
    Pan, PerTripDecay, Phase, PhaseIncrement, PlaybackRate, PositiveHz, Q, Radians, Resonance,
    SampleRate, SampleSpan, Seconds, Semitones, Speed, StereoWidth, StretchFactor, TimecodeFrames,
    Velocity,
};

use super::{ByUnit, ParamValue};

impl ParamValue for Amplitude {
    type Encoding = ByUnit;
}
impl ParamValue for Azimuth {
    type Encoding = ByUnit;
}
impl ParamValue for Bipolar {
    type Encoding = ByUnit;
}
impl ParamValue for BitDepth {
    type Encoding = ByUnit;
}
impl ParamValue for Cents {
    type Encoding = ByUnit;
}
impl ParamValue for CompressionRatio {
    type Encoding = ByUnit;
}
impl ParamValue for Db {
    type Encoding = ByUnit;
}
impl ParamValue for Drive {
    type Encoding = ByUnit;
}
impl ParamValue for Elevation {
    type Encoding = ByUnit;
}
impl ParamValue for Feedback {
    type Encoding = ByUnit;
}
impl ParamValue for Gain {
    type Encoding = ByUnit;
}
impl ParamValue for HoldFactor {
    type Encoding = ByUnit;
}
impl ParamValue for Hz {
    type Encoding = ByUnit;
}
impl ParamValue for Metres {
    type Encoding = ByUnit;
}
impl ParamValue for Mix {
    type Encoding = ByUnit;
}
impl ParamValue for ModulationIndex {
    type Encoding = ByUnit;
}
impl ParamValue for Normalized {
    type Encoding = ByUnit;
}
impl ParamValue for Pan {
    type Encoding = ByUnit;
}
impl ParamValue for Q {
    type Encoding = ByUnit;
}
impl ParamValue for Resonance {
    type Encoding = ByUnit;
}
impl ParamValue for SampleSpan {
    type Encoding = ByUnit;
}
impl ParamValue for Seconds {
    type Encoding = ByUnit;
}
impl ParamValue for Semitones {
    type Encoding = ByUnit;
}
impl ParamValue for StereoWidth {
    type Encoding = ByUnit;
}
impl ParamValue for AllPassCoefficient {
    type Encoding = ByUnit;
}
impl ParamValue for ArcDegrees {
    type Encoding = ByUnit;
}
impl ParamValue for Beat {
    type Encoding = ByUnit;
}
impl ParamValue for BeatDuration {
    type Encoding = ByUnit;
}
impl ParamValue for Bpm {
    type Encoding = ByUnit;
}
impl ParamValue for FiniteDb {
    type Encoding = ByUnit;
}
impl ParamValue for FramesPerBeat {
    type Encoding = ByUnit;
}
impl ParamValue for FrequencyRatio {
    type Encoding = ByUnit;
}
impl ParamValue for NonNegativeHz {
    type Encoding = ByUnit;
}
impl ParamValue for PerTripDecay {
    type Encoding = ByUnit;
}
impl ParamValue for Phase {
    type Encoding = ByUnit;
}
impl ParamValue for PhaseIncrement {
    type Encoding = ByUnit;
}
impl ParamValue for PlaybackRate {
    type Encoding = ByUnit;
}
impl ParamValue for PositiveHz {
    type Encoding = ByUnit;
}
impl ParamValue for Radians {
    type Encoding = ByUnit;
}
impl ParamValue for SampleRate {
    type Encoding = ByUnit;
}
impl ParamValue for Speed {
    type Encoding = ByUnit;
}
impl ParamValue for StretchFactor {
    type Encoding = ByUnit;
}
impl ParamValue for TimecodeFrames {
    type Encoding = ByUnit;
}
impl ParamValue for Velocity {
    type Encoding = ByUnit;
}
