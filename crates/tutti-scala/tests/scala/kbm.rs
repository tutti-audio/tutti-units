use tutti_scala::tutti_music::{KeyMapping, KeyMappingError, Temperament};
use tutti_scala::{KbmError, KbmField, parse_kbm};
use tutti_units::{Cents, PositiveHz};

/// The "example mapping" of the Scala help's "Mappings".
const TEMPLATE: &[u8] = b"! Template for a keyboard mapping
!
! Size of map. The pattern repeats every so many keys:
12
! First MIDI note number to retune:
0
! Last MIDI note number to retune:
127
! Middle note where the first entry of the mapping is mapped to:
60
! Reference note for which frequency is given:
69
! Frequency to tune the above note to (floating point e.g. 440.0):
440.0
! Scale degree to consider as formal octave (determines difference in pitch
! between adjacent mapping patterns):
12
! Mapping.
! The numbers represent scale degrees mapped to keys. The first entry is for
! the given middle note, the next for subsequent higher keys.
! For an unmapped key, put in an \"x\". At the end, unmapped keys may be left out.
0
1
2
3
4
5
6
7
8
9
10
11
";

fn hz(raw: f64) -> PositiveHz {
    PositiveHz::new(raw).unwrap()
}

/// A file of these header values and entries.
fn file(header: [&str; 7], entries: &[&str]) -> Vec<u8> {
    header
        .iter()
        .chain(entries)
        .flat_map(|line| [line.as_bytes(), b"\n"])
        .flatten()
        .copied()
        .collect()
}

const HEADER: [&str; 7] = ["12", "0", "127", "60", "60", "264.0", "12"];

fn with(index: usize, value: &str) -> Vec<u8> {
    let mut header = HEADER;
    header[index] = value;
    file(header, &["0"])
}

#[test]
fn the_helps_template_is_equal_temperaments_own_numbers() {
    let mapping = parse_kbm(TEMPLATE).unwrap();
    let equal = Temperament::equal(12, Cents::new(1200.0)).unwrap();
    for key in 0..=127 {
        let pitch = mapping.pitch(&equal, key).unwrap();
        assert!((pitch.get() - f64::from(key)).abs() < 1e-9, "key {key}");
    }
    let linear = KeyMapping::default()
        .with_pattern(12, (0..12).map(Some), 12)
        .unwrap();
    assert_eq!(mapping, linear);
}

#[test]
fn each_header_line_goes_to_its_value() {
    let input = file(
        ["3", "10", "100", "62", "64", "300.5", "-7"],
        &["0", "x", "-2"],
    );
    // Key 64 is two keys above the middle one: the third entry.
    let expected = KeyMapping::linear(62, 64, hz(300.5))
        .unwrap()
        .with_range(10, 100)
        .unwrap()
        .with_pattern(3, [Some(0), None, Some(-2)], -7)
        .unwrap();
    assert_eq!(parse_kbm(&input), Ok(expected));
}

#[test]
fn a_size_of_zero_is_a_linear_mapping() {
    let input = file(["0", "0", "127", "60", "60", "264.0", "12"], &[]);
    let linear = KeyMapping::linear(60, 60, hz(264.0)).unwrap();
    assert_eq!(parse_kbm(&input), Ok(linear));
}

#[test]
fn a_short_map_leaves_the_rest_unmapped() {
    let mapping = parse_kbm(&file(HEADER, &["0", "x", "2", "", " "])).unwrap();
    let just = Temperament::just();
    assert!(mapping.pitch(&just, 60).is_some());
    assert_eq!(mapping.pitch(&just, 61), None);
    assert!(mapping.pitch(&just, 62).is_some());
    assert_eq!(mapping.pitch(&just, 63), None);
    assert_eq!(mapping.pitch(&just, 71), None);
    assert!(mapping.pitch(&just, 72).is_some());
}

#[test]
fn a_header_that_is_not_its_value_is_refused_with_line_and_field() {
    use KbmField::*;
    let fields = [
        (Size, &["", "-1", "12 keys", "x", "4294967296"][..]),
        (FirstKey, &["-1", "256"][..]),
        (LastKey, &["127.0"][..]),
        (MiddleKey, &["C4"][..]),
        (ReferenceKey, &["+69"][..]),
        (
            ReferenceFrequency,
            &["0", "0.0", "-440.0", "inf", "nan", "4.4e2", "440.0 Hz", "."][..],
        ),
        (FormalOctave, &["1200.0", "+12", "2147483648", "-"][..]),
    ];
    for (index, (field, values)) in fields.into_iter().enumerate() {
        for value in values {
            assert_eq!(
                parse_kbm(&with(index, value)),
                Err(KbmError::Bad {
                    line: index + 1,
                    field
                }),
                "{field}: {value:?}"
            );
        }
        let cut: Vec<u8> = HEADER[..index]
            .iter()
            .flat_map(|value| [value.as_bytes(), b"\n"])
            .flatten()
            .copied()
            .collect();
        assert_eq!(parse_kbm(&cut), Err(KbmError::Missing { field }));
    }
}

#[test]
fn a_map_that_is_not_its_entries_is_refused() {
    for entry in ["X", "+1", "1.0", "1 2", "-", "x x", "2147483648"] {
        assert_eq!(
            parse_kbm(&file(HEADER, &["0", entry])),
            Err(KbmError::BadEntry { line: 9 }),
            "{entry:?}"
        );
    }
    // A blank line between two entries is neither of them.
    assert_eq!(
        parse_kbm(&file(HEADER, &["0", "", "2"])),
        Err(KbmError::BadEntry { line: 9 })
    );
    let two = file(
        ["2", "0", "127", "60", "60", "264.0", "2"],
        &["0", "1", "2"],
    );
    assert_eq!(
        parse_kbm(&two),
        Err(KbmError::ExtraEntry { line: 10, size: 2 })
    );
    let none = file(["0", "0", "127", "60", "60", "264.0", "12"], &["0"]);
    assert_eq!(
        parse_kbm(&none),
        Err(KbmError::ExtraEntry { line: 8, size: 0 })
    );
}

#[test]
fn values_that_make_no_mapping_are_refused_by_name() {
    assert_eq!(
        parse_kbm(&with(3, "128")),
        Err(KbmError::Mapping(KeyMappingError::Key { key: 128 }))
    );
    assert_eq!(
        parse_kbm(&with(1, "128")),
        Err(KbmError::Mapping(KeyMappingError::Key { key: 128 }))
    );
    let mut header = HEADER;
    (header[1], header[2]) = ("100", "10");
    assert_eq!(
        parse_kbm(&file(header, &["0"])),
        Err(KbmError::Mapping(KeyMappingError::Range {
            first: 100,
            last: 10
        }))
    );
    // "If this is done with the frequency reference note it will be considered an error."
    assert_eq!(
        parse_kbm(&file(HEADER, &["x"])),
        Err(KbmError::Mapping(KeyMappingError::ReferenceUnmapped {
            key: 60
        }))
    );
    assert_eq!(parse_kbm(b"\xEF\xBB\xBF12\n"), Err(KbmError::ByteOrderMark));
}

/// A size is a claim, not a length to allocate.
#[test]
fn a_huge_size_holds_only_the_entries_read() {
    let mut header = HEADER;
    header[0] = "4294967295";
    let mapping = parse_kbm(&file(header, &["0"])).unwrap();
    assert!(mapping.pitch(&Temperament::just(), 60).is_some());
    assert_eq!(mapping.pitch(&Temperament::just(), 61), None);
}
