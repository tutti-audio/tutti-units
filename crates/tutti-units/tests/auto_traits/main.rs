//! Every public type of `tutti-units` is `Send + Sync`, so a unit crosses to the audio thread
//! and into a shared cell for any `U` the crate ships. A type that stops being one fails to
//! compile here.

use tutti_units::{
    Amplitude, ArcDegrees, At, Azimuth, Balance, Ballistics, Beat, BeatDuration, BeatsPerCycle,
    Bipolar, BitDepth, Blocks, Bpm, Calls, Cents, CentsSpan, Chunks, CompressionRatio, Db,
    Direction, Drive, Elevation, Feedback, Frame, FramesPerBeat, FrequencyRatio, Gain, HoldFactor,
    Hz, Latency, LineRange, Losses, Messages, Metres, Mix, ModulationIndex, Moment, Normalized,
    Pan, ParamId, Phase, PhaseIncrement, PhaseStep, PlaybackRate, Q, Radians, ReadPosition,
    Recoveries, Resonance, Resyncs, RunningPhase, SamplePosition, SampleRate, SampleSpan, Samples,
    Seconds, Semitones, Speed, Spread, StereoWidth, Tail, TimecodeFrames, TryFromBalanceError,
    TryFromBallisticsError, TryFromBeatsPerCycleError, TryFromBipolarError, TryFromBitDepthError,
    TryFromBpmError, TryFromCentsSpanError, TryFromElevationError, TryFromFeedbackError,
    TryFromFramesPerBeatError, TryFromFrequencyRatioError, TryFromHoldFactorError,
    TryFromMetresError, TryFromMixError, TryFromModulationIndexError, TryFromNormalizedError,
    TryFromPanError, TryFromPlaybackRateError, TryFromResonanceError, TryFromSampleRateError,
    TryFromSampleSpanError, TryFromSpeedError, TryFromSpreadError, TryFromStereoWidthError,
    Velocity,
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
    Amplitude, ArcDegrees, At, Azimuth, Balance, TryFromBalanceError, Ballistics, Beat,
    BeatDuration, BeatsPerCycle, TryFromBeatsPerCycleError, Bipolar, TryFromBipolarError, BitDepth,
    TryFromBitDepthError, Blocks, Bpm, TryFromBpmError, Calls, Cents, CentsSpan, TryFromCentsSpanError,
    Chunks, CompressionRatio, Db, Direction, Drive, Elevation, TryFromElevationError, Feedback,
    TryFromFeedbackError, Frame, FramesPerBeat, TryFromFramesPerBeatError, FrequencyRatio,
    TryFromFrequencyRatioError, Gain, HoldFactor, TryFromHoldFactorError, Hz, Latency, LineRange<Hz>,
    Losses, Messages, Metres, TryFromMetresError, Mix, TryFromMixError, ModulationIndex,
    TryFromModulationIndexError, Moment, Normalized, TryFromNormalizedError, Pan, TryFromPanError,
    ParamId, Phase, PhaseIncrement, PhaseStep, PlaybackRate, TryFromPlaybackRateError, Q, Radians,
    ReadPosition, Recoveries, Resonance, TryFromResonanceError, Resyncs, RunningPhase,
    SamplePosition, SampleRate, TryFromSampleRateError, SampleSpan, TryFromSampleSpanError, Samples,
    Seconds, Semitones, Speed, TryFromSpeedError, Spread, TryFromSpreadError, StereoWidth,
    TryFromStereoWidthError, Tail, TimecodeFrames, TryFromBallisticsError, Velocity,
}
