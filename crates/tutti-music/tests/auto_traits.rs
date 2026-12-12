//! Every public type of `tutti-music` is `Send + Sync`, so a note, a meter map or a timecode
//! crosses to the audio thread and into a shared cell. A type that stops being one fails to
//! compile here.

use tutti_music::{
    Adsr, BarCount, BarNumber, BarPosition, BeatsPerBar, MeterChange, MeterMap, Note, NoteDuration,
    NoteModifier, NoteValue, PitchClass, SmpteFrameRate, SmpteTimecode, TimeSignature,
    TimecodeHours, TimecodeMinutes, TimecodeSeconds, TryFromBeatsPerBarError,
    TryFromNoteValueError, TryFromTimecodeHoursError, TryFromTimecodeMinutesError,
    TryFromTimecodeSecondsError,
};

fn assert_send_sync<T: Send + Sync + 'static>() {}

#[test]
fn every_public_type_is_send_and_sync() {
    assert_send_sync::<Adsr>();
    assert_send_sync::<BarCount>();
    assert_send_sync::<BarNumber>();
    assert_send_sync::<BarPosition>();
    assert_send_sync::<BeatsPerBar>();
    assert_send_sync::<MeterChange>();
    assert_send_sync::<MeterMap>();
    assert_send_sync::<Note>();
    assert_send_sync::<NoteDuration>();
    assert_send_sync::<NoteModifier>();
    assert_send_sync::<NoteValue>();
    assert_send_sync::<PitchClass>();
    assert_send_sync::<SmpteFrameRate>();
    assert_send_sync::<SmpteTimecode>();
    assert_send_sync::<TimeSignature>();
    assert_send_sync::<TimecodeHours>();
    assert_send_sync::<TimecodeMinutes>();
    assert_send_sync::<TimecodeSeconds>();
    assert_send_sync::<TryFromBeatsPerBarError>();
    assert_send_sync::<TryFromNoteValueError>();
    assert_send_sync::<TryFromTimecodeHoursError>();
    assert_send_sync::<TryFromTimecodeMinutesError>();
    assert_send_sync::<TryFromTimecodeSecondsError>();
}
