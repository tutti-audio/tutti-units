//! Every public type of `tutti-units` is `Send + Sync`, so a unit crosses to the audio thread
//! and into a shared cell for any `U` the crate ships. A type that stops being one fails to
//! compile here.

use tutti_units::{
    Amplitude, ArcDegrees, At, Azimuth, Balance, BalanceOutOfRange, Ballistics, Beat, BeatDuration,
    BeatsPerCycle, BeatsPerCycleOutOfRange, Bipolar, BipolarOutOfRange, BitDepth,
    BitDepthOutOfRange, Blocks, Bpm, BpmOutOfRange, Calls, Cents, CentsSpan, CentsSpanOutOfRange,
    Chunks, CompressionRatio, Db, Direction, Drive, Elevation, ElevationOutOfRange, Feedback,
    FeedbackOutOfRange, Frame, FramesPerBeat, FramesPerBeatOutOfRange, FrequencyRatio,
    FrequencyRatioOutOfRange, Gain, HoldFactor, HoldFactorOutOfRange, Hz, Latency, LineRange,
    Losses, Messages, Metres, MetresOutOfRange, Mix, MixOutOfRange, ModulationIndex,
    ModulationIndexOutOfRange, Moment, Normalized, NormalizedOutOfRange, Pan, PanOutOfRange,
    ParamId, Phase, PhaseIncrement, PhaseStep, PlaybackRate, PlaybackRateOutOfRange, Q, Radians,
    ReadPosition, Recoveries, Resonance, ResonanceOutOfRange, Resyncs, RunningPhase,
    SamplePosition, SampleRate, SampleRateOutOfRange, SampleSpan, SampleSpanOutOfRange, Samples,
    Seconds, Semitones, Speed, SpeedOutOfRange, Spread, SpreadOutOfRange, StereoWidth,
    StereoWidthOutOfRange, Tail, TimecodeFrames, TryFromBallisticsError, Velocity,
};

fn send_sync<T: Send + Sync + 'static>() {}

macro_rules! all_send_sync {
    ($($ty:ty),+ $(,)?) => {
        #[test]
        fn every_public_type_is_send_and_sync() {
            $(send_sync::<$ty>();)+
        }
    };
}

all_send_sync! {
    Amplitude, ArcDegrees, At, Azimuth, Balance, BalanceOutOfRange, Ballistics, Beat,
    BeatDuration, BeatsPerCycle, BeatsPerCycleOutOfRange, Bipolar, BipolarOutOfRange, BitDepth,
    BitDepthOutOfRange, Blocks, Bpm, BpmOutOfRange, Calls, Cents, CentsSpan, CentsSpanOutOfRange,
    Chunks, CompressionRatio, Db, Direction, Drive, Elevation, ElevationOutOfRange, Feedback,
    FeedbackOutOfRange, Frame, FramesPerBeat, FramesPerBeatOutOfRange, FrequencyRatio,
    FrequencyRatioOutOfRange, Gain, HoldFactor, HoldFactorOutOfRange, Hz, Latency, LineRange<Hz>,
    Losses, Messages, Metres, MetresOutOfRange, Mix, MixOutOfRange, ModulationIndex,
    ModulationIndexOutOfRange, Moment, Normalized, NormalizedOutOfRange, Pan, PanOutOfRange,
    ParamId, Phase, PhaseIncrement, PhaseStep, PlaybackRate, PlaybackRateOutOfRange, Q, Radians,
    ReadPosition, Recoveries, Resonance, ResonanceOutOfRange, Resyncs, RunningPhase,
    SamplePosition, SampleRate, SampleRateOutOfRange, SampleSpan, SampleSpanOutOfRange, Samples,
    Seconds, Semitones, Speed, SpeedOutOfRange, Spread, SpreadOutOfRange, StereoWidth,
    StereoWidthOutOfRange, Tail, TimecodeFrames, TryFromBallisticsError, Velocity,
}
