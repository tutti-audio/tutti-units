use tutti_scala::{SclError, parse_scl};
use tutti_units::Cents;

/// The "example of a valid file" of the format page.
const MEANTONE: &[u8] = b"! meanquar.scl
!
1/4-comma meantone scale. Pietro Aaron's temperament (1523)
 12
!
 76.04900
 193.15686
 310.26471
 5/4
 503.42157
 579.47057
 696.57843
 25/16
 889.73529
 1006.84314
 1082.89214
 2/1
";

fn cents(over: f64, under: f64) -> f64 {
    1200.0 * (over / under).log2()
}

fn one(line: &str) -> Result<Cents, SclError> {
    let file = format!("one pitch\n1\n{line}\n");
    parse_scl(file.as_bytes()).map(|scale| scale.pitches()[0])
}

#[test]
fn the_pages_meantone_file_is_a_chain_of_quarter_comma_fifths() {
    let scale = parse_scl(MEANTONE).unwrap();
    assert_eq!(
        scale.description(),
        b"1/4-comma meantone scale. Pietro Aaron's temperament (1523)"
    );
    let tuning = scale.temperament().unwrap();
    assert_eq!(tuning.degrees().len(), 12);
    // Four such fifths make a pure major third and two octaves, so a fifth is the fourth root
    // of 5. Each degree is this many fifths from degree 0, brought within the octave.
    let fifth = 1200.0 * 5.0_f64.log2() / 4.0;
    let fifths = [0, 7, 2, -3, 4, -1, 6, 1, 8, 3, -2, 5];
    for (degree, fifths) in (0..).zip(fifths) {
        let expected = (f64::from(fifths) * fifth).rem_euclid(1200.0);
        let got = tuning.cents(degree).get();
        assert!((got - expected).abs() < 1e-5, "degree {degree}: {got}");
    }
    assert_eq!(tuning.period(), Cents::new(1200.0));
}

/// The lines the page calls "all valid pitch lines".
#[test]
fn every_valid_pitch_line_of_the_page_reads() {
    let lines = [
        ("81/64", cents(81.0, 64.0)),
        ("408.0", 408.0),
        (" 408.", 408.0),
        ("5", cents(5.0, 1.0)),
        ("-5.0", -5.0),
        ("10/20", -1200.0),
        ("100.0 cents", 100.0),
        (" 100.0 C#", 100.0),
        (" 5/4   E\\", cents(5.0, 4.0)),
        ("\t3/2\t! a fifth", cents(3.0, 2.0)),
        (".5", 0.5),
        ("2147483647/2147483646", cents(2147483647.0, 2147483646.0)),
    ];
    for (line, expected) in lines {
        let got = one(line).unwrap().get();
        assert!((got - expected).abs() < 1e-9, "{line:?}: {got}");
    }
    assert!((one("3/2").unwrap().get() - 701.955).abs() < 5e-4);
}

#[test]
fn a_pitch_line_that_is_no_value_is_refused_with_its_line() {
    for line in [
        "",
        "C#",
        "5/4E",
        "100.0cents",
        "5 /4",
        "5/ 4",
        "408 .0",
        "3/2/1",
        "/2",
        "3/",
        "+5.0",
        "+2",
        "1.0e3",
        "1.2.3",
        ".",
        "-",
        "--5.0",
        "inf.",
        "1,5",
        "18446744073709551616",
    ] {
        assert_eq!(one(line), Err(SclError::BadPitch { line: 3 }), "{line:?}");
    }
    for line in ["-5/4", "5/-4", "-2"] {
        assert_eq!(
            one(line),
            Err(SclError::NegativeRatio { line: 3 }),
            "{line:?}"
        );
    }
    for line in ["0", "0/1", "1/0"] {
        assert_eq!(one(line), Err(SclError::ZeroRatio { line: 3 }), "{line:?}");
    }
    let huge = format!("{}.0", "9".repeat(400));
    assert_eq!(one(&huge), Err(SclError::BadPitch { line: 3 }));
}

#[test]
fn a_count_of_zero_reads_and_is_no_temperament() {
    let scale = parse_scl(b"! nothing\n\n 0 \n").unwrap();
    assert_eq!(scale.description(), b"");
    assert!(scale.pitches().is_empty());
    assert_eq!(
        scale.temperament(),
        Err(tutti_scala::tutti_music::TemperamentError::Empty)
    );
}

#[test]
fn pitches_keep_the_order_of_the_file_and_a_period_below_the_first_note_is_no_temperament() {
    let scale = parse_scl(b"unsorted\n3\n700.0\n200.0\n1200.0\n").unwrap();
    assert_eq!(scale.pitches(), [700.0, 200.0, 1200.0].map(Cents::new));
    let falling = parse_scl(b"falling\n1\n1/2\n").unwrap();
    assert!(falling.temperament().is_err());
}

#[test]
fn the_description_and_comments_hold_any_bytes_and_lines_can_end_in_cr_lf() {
    let scale = parse_scl(b"! \xff\r\nDani\xe9lou\r\n1\r\n2/1\r\n\r\n  \r\n! end\r\n").unwrap();
    assert_eq!(scale.description(), b"Dani\xe9lou");
    assert_eq!(scale.pitches(), [Cents::new(1200.0)]);
    // No line ending after the last pitch.
    assert_eq!(parse_scl(b"d\n1\n2/1").unwrap().pitches().len(), 1);
}

#[test]
fn a_file_with_the_wrong_lines_is_refused_by_name() {
    use SclError::*;
    let cases: [(&[u8], SclError); 12] = [
        (b"", MissingDescription),
        (b"! only a comment\n", MissingDescription),
        (b"description\n", MissingCount),
        (b"description\n\n", BadCount { line: 2 }),
        (b"d\ntwelve\n", BadCount { line: 2 }),
        (b"d\n-1\n", BadCount { line: 2 }),
        (b"d\n1 pitch\n2/1\n", BadCount { line: 2 }),
        (b"d\n99999999999999999999999999\n", BadCount { line: 2 }),
        (
            b"d\n2\n! c\n2/1\n",
            MissingPitch {
                expected: 2,
                found: 1,
            },
        ),
        (b"d\n1\n3/2\n\n2/1\n", ExtraLine { line: 5 }),
        (b"d\n0\n2/1\n", ExtraLine { line: 3 }),
        (b"\xEF\xBB\xBF! c\nd\n0\n", ByteOrderMark),
    ];
    for (file, error) in cases {
        assert_eq!(parse_scl(file), Err(error), "{}", file.escape_ascii());
    }
}

/// A count is a claim, not a length to allocate: one no memory could hold is only unmet.
#[test]
fn a_huge_count_is_a_missing_pitch() {
    let file = format!("d\n{}\n2/1\n", usize::MAX);
    assert_eq!(
        parse_scl(file.as_bytes()),
        Err(SclError::MissingPitch {
            expected: usize::MAX,
            found: 1
        })
    );
}

/// Every file of a few bytes drawn from the ones the format uses, and the valid file with each
/// byte changed or the file cut at each: an answer every time, never a panic.
#[test]
fn no_input_panics() {
    const ALPHABET: &[u8] = b"\n\r !/.-0129x\t\xff";
    let mut state = 0x2545_F491_4F6C_DD1D_u64;
    let mut next = move |below: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % below as u64) as usize
    };
    for _ in 0..20_000 {
        let length = next(40);
        let input: Vec<u8> = (0..length)
            .map(|_| ALPHABET[next(ALPHABET.len())])
            .collect();
        let _ = parse_scl(&input);
        let _ = tutti_scala::parse_kbm(&input);
    }
    for at in 0..MEANTONE.len() {
        let _ = parse_scl(&MEANTONE[..at]);
        for &byte in ALPHABET {
            let mut changed = MEANTONE.to_vec();
            changed[at] = byte;
            if let Ok(scale) = parse_scl(&changed) {
                let _ = scale.temperament();
            }
        }
    }
}
