use super::*;
use PitchClass::*;

fn set(bits: u16) -> PitchClassSet {
    PitchClassSet::new(bits).unwrap()
}

/// A major triad is `{0, 4, 7}` above its root (0x91) and a minor triad `{0, 3, 7}` (0x89), in
/// root position.
#[test]
fn the_triads_are_the_spec_sets() {
    let major = Chord::major(C);
    assert_eq!(major.intervals, set(0x91));
    assert_eq!((major.root, major.bass), (C, C));
    assert_eq!(Chord::minor(C).intervals, set(0x89));
}

/// The same quality over another root is the same `intervals`, and `tones` places it: D minor
/// sounds D, F and A.
#[test]
fn tones_place_the_intervals_over_the_root() {
    assert_eq!(Chord::minor(D).intervals, Chord::minor(C).intervals);
    assert_eq!(
        Chord::minor(D).tones().iter().collect::<Vec<_>>(),
        [D, F, A]
    );
    assert_eq!(Chord::major(C).tones(), set(0x91));
    assert_eq!(
        Chord::major(B).tones().iter().collect::<Vec<_>>(),
        [DSharp, FSharp, B]
    );
}

/// A slash chord keeps its root, intervals and tones, and changes only its bass.
#[test]
fn over_changes_only_the_bass() {
    let slash = Chord::major(C).over(E);
    assert_eq!((slash.root, slash.bass), (C, E));
    assert_eq!(slash.intervals, Chord::major(C).intervals);
    assert_eq!(slash.tones(), Chord::major(C).tones());
    assert_ne!(slash, Chord::major(C));
}

/// Any set over any root is a chord: a rootless voicing (bit 0 clear) is one.
#[test]
fn a_rootless_voicing_is_a_chord() {
    let rootless = Chord::new(C, set(0x90));
    assert!(!rootless.tones().contains(C));
    assert_eq!(rootless.bass, C);
}

/// A scale holds its set relative to the tonic: the major scale is 0xAB5 over any tonic, and
/// over D it sounds D major's seven classes.
#[test]
fn a_scale_is_relative_to_its_tonic() {
    let c_major = Scale::new(C, set(0xAB5));
    assert_eq!(c_major.tones(), set(0xAB5));
    let d_major = Scale::new(D, set(0xAB5));
    assert_eq!(d_major.intervals, c_major.intervals);
    assert_eq!(
        d_major.tones().iter().collect::<Vec<_>>(),
        [CSharp, D, E, FSharp, G, A, B]
    );
}

/// A key prints its tonic by its sharp name and its mode in lower case.
#[test]
fn a_key_displays_its_tonic_and_mode() {
    let key = |tonic, mode| Key { tonic, mode };
    assert_eq!(key(C, Mode::Major).to_string(), "C major");
    assert_eq!(key(CSharp, Mode::Minor).to_string(), "C# minor");
    assert_eq!(key(F, Mode::Minor).to_string(), "F minor");
    assert_eq!(key(ASharp, Mode::Major).to_string(), "A# major");
}

#[cfg(feature = "serde")]
mod persisted {
    use super::*;

    /// The harmony types read back as written, and a chord's set past twelve bits is refused.
    #[test]
    fn harmony_round_trips_and_refuses_a_set_past_twelve_bits() {
        let chord = Chord::minor(D).over(F);
        let json = serde_json::to_value(chord).unwrap();
        assert_eq!(json["intervals"], 0x89);
        assert_eq!(
            serde_json::from_value::<Chord>(json.clone()).unwrap(),
            chord
        );
        let mut bad = json;
        bad["intervals"] = 0x1000.into();
        assert!(serde_json::from_value::<Chord>(bad).is_err());

        let scale = Scale::new(D, set(0xAB5));
        let json = serde_json::to_value(scale).unwrap();
        assert_eq!(serde_json::from_value::<Scale>(json).unwrap(), scale);

        let key = Key {
            tonic: FSharp,
            mode: Mode::Minor,
        };
        let json = serde_json::to_value(key).unwrap();
        assert_eq!(serde_json::from_value::<Key>(json).unwrap(), key);
    }
}
