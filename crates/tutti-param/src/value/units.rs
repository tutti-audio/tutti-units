//! The units a param can be in: each is a [`ParamValue`] by its [`ByUnit`] encoding.

use tutti_units::{
    Amplitude, Azimuth, Balance, Bipolar, BitDepth, Cents, CentsSpan, CompressionRatio, Db, Drive,
    Elevation, Feedback, Gain, HoldFactor, Hz, Metres, Mix, ModulationIndex, Normalized, Pan, Q,
    Resonance, SampleSpan, Seconds, Semitones, Spread, StereoWidth,
};

use super::{ByUnit, ParamValue};

impl ParamValue for Amplitude {
    type Encoding = ByUnit;
}
impl ParamValue for Azimuth {
    type Encoding = ByUnit;
}
impl ParamValue for Balance {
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
impl ParamValue for CentsSpan {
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
impl ParamValue for Spread {
    type Encoding = ByUnit;
}
impl ParamValue for StereoWidth {
    type Encoding = ByUnit;
}
