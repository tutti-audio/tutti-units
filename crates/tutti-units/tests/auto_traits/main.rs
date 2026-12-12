//! Every public type of `tutti-units` is `Send + Sync`, so a unit crosses to the audio thread
//! and into a shared cell for any `U` the crate ships. A type that stops being one fails to
//! compile here.

use tutti_units::{
    AllPassCoefficient, Amplitude, ArcDegrees, At, Azimuth, Balance, Ballistics, Beat,
    BeatDuration, BeatsPerCycle, Bipolar, BitDepth, Blocks, Bpm, Calls, Cents, CentsSpan, Chunks,
    ClippedSamples, CompressionRatio, Db, Direction, Drive, Elevation, Feedback, Frame,
    FramesPerBeat, FrequencyRatio, Gain, HoldFactor, Hz, Latency, LineRange, LoopRange, Losses,
    Messages, Metres, Mix, ModulationIndex, Moment, Normalized, Pan, ParamId, PerTripDecay, Phase,
    PhaseIncrement, PhaseStep, PlaybackRate, Q, Radians, ReadPosition, Recoveries, Resonance,
    Resyncs, RunningPhase, SamplePosition, SampleRate, SampleSpan, Samples, Seconds, Semitones,
    Speed, Spread, StereoWidth, Tail, TimecodeFrames, TryFromAllPassCoefficientError,
    TryFromBalanceError, TryFromBallisticsError, TryFromBeatsPerCycleError, TryFromBipolarError,
    TryFromBitDepthError, TryFromBpmError, TryFromCentsSpanError, TryFromElevationError,
    TryFromFeedbackError, TryFromFramesPerBeatError, TryFromFrequencyRatioError,
    TryFromHoldFactorError, TryFromLoopRangeError, TryFromMetresError, TryFromMixError,
    TryFromModulationIndexError, TryFromNormalizedError, TryFromPanError, TryFromPerTripDecayError,
    TryFromPlaybackRateError, TryFromResonanceError, TryFromSampleRateError,
    TryFromSampleSpanError, TryFromSpeedError, TryFromSpreadError, TryFromStereoWidthError,
    Velocity,
};

fn assert_send_sync<T: Send + Sync + 'static>() {}

#[test]
fn every_public_type_is_send_and_sync() {
    assert_send_sync::<Amplitude>();
    assert_send_sync::<ArcDegrees>();
    assert_send_sync::<At>();
    assert_send_sync::<Azimuth>();
    assert_send_sync::<Balance>();
    assert_send_sync::<TryFromBalanceError>();
    assert_send_sync::<Ballistics>();
    assert_send_sync::<Beat>();
    assert_send_sync::<BeatDuration>();
    assert_send_sync::<BeatsPerCycle>();
    assert_send_sync::<TryFromBeatsPerCycleError>();
    assert_send_sync::<Bipolar>();
    assert_send_sync::<TryFromBipolarError>();
    assert_send_sync::<BitDepth>();
    assert_send_sync::<TryFromBitDepthError>();
    assert_send_sync::<Blocks>();
    assert_send_sync::<Bpm>();
    assert_send_sync::<TryFromBpmError>();
    assert_send_sync::<Calls>();
    assert_send_sync::<Cents>();
    assert_send_sync::<CentsSpan>();
    assert_send_sync::<TryFromCentsSpanError>();
    assert_send_sync::<Chunks>();
    assert_send_sync::<CompressionRatio>();
    assert_send_sync::<Db>();
    assert_send_sync::<Direction>();
    assert_send_sync::<Drive>();
    assert_send_sync::<Elevation>();
    assert_send_sync::<TryFromElevationError>();
    assert_send_sync::<Feedback>();
    assert_send_sync::<TryFromFeedbackError>();
    assert_send_sync::<Frame>();
    assert_send_sync::<FramesPerBeat>();
    assert_send_sync::<TryFromFramesPerBeatError>();
    assert_send_sync::<FrequencyRatio>();
    assert_send_sync::<TryFromFrequencyRatioError>();
    assert_send_sync::<Gain>();
    assert_send_sync::<HoldFactor>();
    assert_send_sync::<TryFromHoldFactorError>();
    assert_send_sync::<Hz>();
    assert_send_sync::<Latency>();
    assert_send_sync::<LoopRange>();
    assert_send_sync::<TryFromLoopRangeError>();
    assert_send_sync::<LineRange<Hz>>();
    assert_send_sync::<Losses>();
    assert_send_sync::<Messages>();
    assert_send_sync::<Metres>();
    assert_send_sync::<TryFromMetresError>();
    assert_send_sync::<Mix>();
    assert_send_sync::<TryFromMixError>();
    assert_send_sync::<ModulationIndex>();
    assert_send_sync::<TryFromModulationIndexError>();
    assert_send_sync::<Moment>();
    assert_send_sync::<Normalized>();
    assert_send_sync::<TryFromNormalizedError>();
    assert_send_sync::<Pan>();
    assert_send_sync::<TryFromPanError>();
    assert_send_sync::<ParamId>();
    assert_send_sync::<Phase>();
    assert_send_sync::<PhaseIncrement>();
    assert_send_sync::<PhaseStep>();
    assert_send_sync::<PlaybackRate>();
    assert_send_sync::<TryFromPlaybackRateError>();
    assert_send_sync::<Q>();
    assert_send_sync::<Radians>();
    assert_send_sync::<ReadPosition>();
    assert_send_sync::<ClippedSamples>();
    assert_send_sync::<Recoveries>();
    assert_send_sync::<AllPassCoefficient>();
    assert_send_sync::<TryFromAllPassCoefficientError>();
    assert_send_sync::<PerTripDecay>();
    assert_send_sync::<TryFromPerTripDecayError>();
    assert_send_sync::<Resonance>();
    assert_send_sync::<TryFromResonanceError>();
    assert_send_sync::<Resyncs>();
    assert_send_sync::<RunningPhase>();
    assert_send_sync::<SamplePosition>();
    assert_send_sync::<SampleRate>();
    assert_send_sync::<TryFromSampleRateError>();
    assert_send_sync::<SampleSpan>();
    assert_send_sync::<TryFromSampleSpanError>();
    assert_send_sync::<Samples>();
    assert_send_sync::<Seconds>();
    assert_send_sync::<Semitones>();
    assert_send_sync::<Speed>();
    assert_send_sync::<TryFromSpeedError>();
    assert_send_sync::<Spread>();
    assert_send_sync::<TryFromSpreadError>();
    assert_send_sync::<StereoWidth>();
    assert_send_sync::<TryFromStereoWidthError>();
    assert_send_sync::<Tail>();
    assert_send_sync::<TimecodeFrames>();
    assert_send_sync::<TryFromBallisticsError>();
    assert_send_sync::<Velocity>();
}
