//! Every public type of `tutti-units` is `Send + Sync`, so a unit crosses to the audio thread
//! and into a shared cell for any `U` the crate ships. A type that stops being one fails to
//! compile here.

use tutti_units::{
    AllPassCoefficient, Amplitude, ArcDegrees, Azimuth, Ballistics, Beat, BeatDuration, Bipolar,
    BitDepth, Bpm, Cents, CompressionRatio, Db, Direction, Drive, Elevation, Feedback, Frame,
    FramesPerBeat, FrequencyRatio, Gain, HoldFactor, Hz, Latency, LineRange, LoopRange, Losses,
    Metres, Mix, ModulationIndex, Normalized, OutOfRange, Pan, ParamId, PerTripDecay, Phase,
    PhaseIncrement, PhaseStep, PlaybackRate, Q, Radians, ReadPosition, Resonance, RunningPhase,
    SampleRate, SampleSpan, Samples, Seconds, Semitones, Speed, StereoWidth, StretchFactor, Tail,
    TimecodeFrames, TryFromBallisticsError, TryFromLoopRangeError, Velocity,
};

fn assert_send_sync<T: Send + Sync + 'static>() {}

#[test]
fn every_public_type_is_send_and_sync() {
    assert_send_sync::<Amplitude>();
    assert_send_sync::<ArcDegrees>();
    assert_send_sync::<Azimuth>();
    assert_send_sync::<Ballistics>();
    assert_send_sync::<Beat>();
    assert_send_sync::<BeatDuration>();
    assert_send_sync::<Bipolar>();
    assert_send_sync::<OutOfRange<Bipolar>>();
    assert_send_sync::<BitDepth>();
    assert_send_sync::<OutOfRange<BitDepth>>();
    assert_send_sync::<Bpm>();
    assert_send_sync::<OutOfRange<Bpm>>();
    assert_send_sync::<Cents>();
    assert_send_sync::<CompressionRatio>();
    assert_send_sync::<Db>();
    assert_send_sync::<Direction>();
    assert_send_sync::<Drive>();
    assert_send_sync::<Elevation>();
    assert_send_sync::<OutOfRange<Elevation>>();
    assert_send_sync::<Feedback>();
    assert_send_sync::<OutOfRange<Feedback>>();
    assert_send_sync::<Frame>();
    assert_send_sync::<FramesPerBeat>();
    assert_send_sync::<OutOfRange<FramesPerBeat>>();
    assert_send_sync::<FrequencyRatio>();
    assert_send_sync::<OutOfRange<FrequencyRatio>>();
    assert_send_sync::<Gain>();
    assert_send_sync::<HoldFactor>();
    assert_send_sync::<OutOfRange<HoldFactor>>();
    assert_send_sync::<Hz>();
    assert_send_sync::<Latency>();
    assert_send_sync::<LoopRange>();
    assert_send_sync::<TryFromLoopRangeError>();
    assert_send_sync::<LineRange<Hz>>();
    assert_send_sync::<Losses>();
    assert_send_sync::<Metres>();
    assert_send_sync::<OutOfRange<Metres>>();
    assert_send_sync::<Mix>();
    assert_send_sync::<OutOfRange<Mix>>();
    assert_send_sync::<ModulationIndex>();
    assert_send_sync::<OutOfRange<ModulationIndex>>();
    assert_send_sync::<Normalized>();
    assert_send_sync::<OutOfRange<Normalized>>();
    assert_send_sync::<Pan>();
    assert_send_sync::<OutOfRange<Pan>>();
    assert_send_sync::<ParamId>();
    assert_send_sync::<Phase>();
    assert_send_sync::<PhaseIncrement>();
    assert_send_sync::<PhaseStep>();
    assert_send_sync::<PlaybackRate>();
    assert_send_sync::<OutOfRange<PlaybackRate>>();
    assert_send_sync::<StretchFactor>();
    assert_send_sync::<OutOfRange<StretchFactor>>();
    assert_send_sync::<Q>();
    assert_send_sync::<Radians>();
    assert_send_sync::<ReadPosition>();
    assert_send_sync::<AllPassCoefficient>();
    assert_send_sync::<OutOfRange<AllPassCoefficient>>();
    assert_send_sync::<PerTripDecay>();
    assert_send_sync::<OutOfRange<PerTripDecay>>();
    assert_send_sync::<Resonance>();
    assert_send_sync::<OutOfRange<Resonance>>();
    assert_send_sync::<RunningPhase>();
    assert_send_sync::<SampleRate>();
    assert_send_sync::<OutOfRange<SampleRate>>();
    assert_send_sync::<SampleSpan>();
    assert_send_sync::<OutOfRange<SampleSpan>>();
    assert_send_sync::<Samples>();
    assert_send_sync::<Seconds>();
    assert_send_sync::<Semitones>();
    assert_send_sync::<Speed>();
    assert_send_sync::<OutOfRange<Speed>>();
    assert_send_sync::<StereoWidth>();
    assert_send_sync::<OutOfRange<StereoWidth>>();
    assert_send_sync::<Tail>();
    assert_send_sync::<TimecodeFrames>();
    assert_send_sync::<TryFromBallisticsError>();
    assert_send_sync::<Velocity>();
}
