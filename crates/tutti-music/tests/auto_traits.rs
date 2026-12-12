//! Every public type of `tutti-music` is `Send + Sync`, so a note, a meter map or a timecode
//! crosses to the audio thread and into a shared cell. A type that stops being one fails to
//! compile here.

use tutti_music::{
    BarCount, BarNumber, BarPosition, BeatsPerBar, Chord, Key, MeterChange, MeterMap, Mode, Note,
    NoteDuration, NoteModifier, NoteValue, PitchClass, PitchClassSet, PitchClassSetIter, Scale,
    SmpteFrameRate, SmpteTimecode, TimeSignature, TimecodeHours, TimecodeMinutes, TimecodeSeconds,
    TryFromBeatsPerBarError, TryFromNoteValueError, TryFromPitchClassSetError,
    TryFromTimecodeHoursError, TryFromTimecodeMinutesError, TryFromTimecodeSecondsError,
};

fn assert_send_sync<T: Send + Sync + 'static>() {}

#[test]
fn every_public_type_is_send_and_sync() {
    assert_send_sync::<BarCount>();
    assert_send_sync::<BarNumber>();
    assert_send_sync::<BarPosition>();
    assert_send_sync::<BeatsPerBar>();
    assert_send_sync::<Chord>();
    assert_send_sync::<Key>();
    assert_send_sync::<MeterChange>();
    assert_send_sync::<MeterMap>();
    assert_send_sync::<Mode>();
    assert_send_sync::<Note>();
    assert_send_sync::<NoteDuration>();
    assert_send_sync::<NoteModifier>();
    assert_send_sync::<NoteValue>();
    assert_send_sync::<PitchClass>();
    assert_send_sync::<PitchClassSet>();
    assert_send_sync::<PitchClassSetIter>();
    assert_send_sync::<Scale>();
    assert_send_sync::<SmpteFrameRate>();
    assert_send_sync::<SmpteTimecode>();
    assert_send_sync::<TimeSignature>();
    assert_send_sync::<TimecodeHours>();
    assert_send_sync::<TimecodeMinutes>();
    assert_send_sync::<TimecodeSeconds>();
    assert_send_sync::<TryFromBeatsPerBarError>();
    assert_send_sync::<TryFromNoteValueError>();
    assert_send_sync::<TryFromPitchClassSetError>();
    assert_send_sync::<TryFromTimecodeHoursError>();
    assert_send_sync::<TryFromTimecodeMinutesError>();
    assert_send_sync::<TryFromTimecodeSecondsError>();
}

fn assert_copy<T: Copy>() {}

#[test]
fn the_harmony_values_are_copy() {
    assert_copy::<Chord>();
    assert_copy::<Key>();
    assert_copy::<Mode>();
    assert_copy::<PitchClassSet>();
    assert_copy::<Scale>();
}
