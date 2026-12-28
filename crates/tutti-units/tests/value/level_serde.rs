//! A `Db` is saved whole: silence, which is negative infinity, as the text `"-inf"` in a format
//! for people and as the number in a binary one.
#![cfg(feature = "serde")]

use serde::de::IntoDeserializer;
use serde::de::value::{
    Error, F64Deserializer, I128Deserializer, MapDeserializer, StrDeserializer, U128Deserializer,
};
use serde::{Deserialize, Serialize};
use tutti_units::{Amplitude, Db};

fn silence() -> Db {
    Db::from_amplitude(Amplitude::SILENT)
}

#[test]
fn silence_is_the_text_minus_inf_in_json() {
    assert_eq!(serde_json::to_string(&silence()).unwrap(), r#""-inf""#);
    assert_eq!(serde_json::from_str::<Db>(r#""-inf""#).unwrap(), silence());
}

#[test]
fn a_finite_level_is_a_bare_number_in_json() {
    assert_eq!(serde_json::to_string(&Db::new(-6.0)).unwrap(), "-6.0");
    for (json, level) in [("-6.5", -6.5), ("-6", -6.0), ("0", 0.0), ("12", 12.0)] {
        assert_eq!(serde_json::from_str::<Db>(json).unwrap(), Db::new(level));
    }
}

#[test]
fn a_binary_format_holds_the_number() {
    for level in [silence(), Db::new(-6.0), Db::UNITY, Db::new(f64::MAX)] {
        let bytes = postcard::to_allocvec(&level).unwrap();
        assert_eq!(bytes, level.get().to_le_bytes());
        assert_eq!(postcard::from_bytes::<Db>(&bytes).unwrap(), level);
    }
}

#[test]
fn nan_and_positive_infinity_are_refused_both_ways() {
    for number in [f64::NAN, f64::INFINITY] {
        assert!(serde_json::to_string(&Db::new(number)).is_err());
        assert!(postcard::to_allocvec(&Db::new(number)).is_err());
        assert!(postcard::from_bytes::<Db>(&number.to_le_bytes()).is_err());
        // JSON has no number for these: hand the value to the deserializer directly.
        assert!(Db::deserialize(F64Deserializer::<Error>::new(number)).is_err());
    }
}

#[test]
fn a_finite_number_as_text_is_a_level() {
    for (text, level) in [("-6.5", -6.5), ("-6", -6.0), ("0", 0.0), ("1e1", 10.0)] {
        let read = Db::deserialize(StrDeserializer::<Error>::new(text)).unwrap();
        assert_eq!(read, Db::new(level), "{text:?}");
    }
    assert_eq!(
        serde_json::from_str::<Db>(r#""-6""#).unwrap(),
        Db::new(-6.0)
    );
}

#[test]
fn a_query_string_is_read() {
    #[derive(Deserialize)]
    struct Query {
        level: Db,
    }

    for (query, level) in [("level=-6.5", Db::new(-6.5)), ("level=-inf", silence())] {
        let read: Query = serde_urlencoded::from_str(query).unwrap();
        assert_eq!(read.level, level, "{query}");
    }
    assert!(serde_urlencoded::from_str::<Query>("level=inf").is_err());
}

#[test]
fn an_integer_of_128_bits_is_read() {
    let signed = Db::deserialize(I128Deserializer::<Error>::new(-6));
    assert_eq!(signed.unwrap(), Db::new(-6.0));
    let unsigned = Db::deserialize(U128Deserializer::<Error>::new(6));
    assert_eq!(unsigned.unwrap(), Db::new(6.0));
}

#[test]
fn no_other_text_is_a_level() {
    for text in [
        "inf",
        "+inf",
        "nan",
        "NaN",
        "-Inf",
        "-infinity",
        "1e999",
        "-1e999",
        "-6 dB",
        " -6",
        "",
    ] {
        assert!(
            Db::deserialize(StrDeserializer::<Error>::new(text)).is_err(),
            "{text:?} was read"
        );
    }
}

/// With its feature `arbitrary_precision`, `serde_json` gives a number as a map with its text.
#[test]
fn a_number_as_a_map_with_its_text_is_read() {
    let number = |key: &'static str, text: &'static str| {
        let map = MapDeserializer::<_, Error>::new([(key, text)].into_iter());
        Db::deserialize(map.into_deserializer())
    };
    let key = "$serde_json::private::Number";
    assert_eq!(number(key, "-6.5").unwrap(), Db::new(-6.5));
    assert_eq!(number(key, "-inf").unwrap(), silence());
    // A number too large to hold is not silence.
    assert!(number(key, "1e999").is_err());
    assert!(number(key, "-1e999").is_err());
    assert!(number("decibels", "-6.5").is_err());
}

/// A level inside a flattened struct or an untagged enum is read through a buffer, which says it
/// is for people.
#[test]
fn silence_is_read_through_a_buffer() {
    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Fader {
        level: Db,
    }

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Channel {
        #[serde(flatten)]
        fader: Fader,
    }

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    #[serde(untagged)]
    enum Setting {
        Level(Db),
    }

    let channel = Channel {
        fader: Fader { level: silence() },
    };
    let json = serde_json::to_string(&channel).unwrap();
    assert_eq!(json, r#"{"level":"-inf"}"#);
    assert_eq!(serde_json::from_str::<Channel>(&json).unwrap(), channel);
    let setting = Setting::Level(silence());
    let json = serde_json::to_string(&setting).unwrap();
    assert_eq!(serde_json::from_str::<Setting>(&json).unwrap(), setting);
}
