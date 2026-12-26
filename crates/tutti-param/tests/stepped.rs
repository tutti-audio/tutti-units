//! `Stepped` and its derive: the step codec every stepped type has.

use tutti_param::Stepped;

#[derive(Clone, Copy, Debug, PartialEq, Stepped)]
enum Wave {
    Sine,
    Saw,
    Square,
}

/// Explicit discriminants do not change the steps.
#[derive(Clone, Copy, Debug, PartialEq, Stepped)]
enum Rate {
    Slow = 9,
    Fast = 4,
    Off,
}

/// What every stepped type holds to: its steps round-trip and the decode holds at the last
/// step from `COUNT` on.
fn assert_codec<T: Stepped + std::fmt::Debug>(values: &[T]) {
    for &v in values {
        assert!(v.to_step() < T::COUNT);
        assert_eq!(T::from_step(v.to_step()), v);
    }
    let last = T::from_step(T::COUNT - 1);
    assert_eq!(T::from_step(T::COUNT), last);
    assert_eq!(T::from_step(u32::MAX), last);
}

/// An enum's steps are its variants in declaration order.
#[test]
fn an_enum_is_stepped_in_declaration_order() {
    assert_codec(&[Wave::Sine, Wave::Saw, Wave::Square]);
    assert_eq!(Wave::COUNT, 3);
    assert_eq!(
        [Wave::Sine, Wave::Saw, Wave::Square].map(Stepped::to_step),
        [0, 1, 2]
    );
    assert_eq!(Wave::from_step(3), Wave::Square);
}

/// The derive numbers the variants by position, whatever their discriminants.
#[test]
fn the_derive_ignores_discriminants() {
    assert_codec(&[Rate::Slow, Rate::Fast, Rate::Off]);
    assert_eq!(
        [Rate::Slow, Rate::Fast, Rate::Off].map(Stepped::to_step),
        [0, 1, 2]
    );
    assert_eq!(Rate::from_step(1), Rate::Fast);
}

/// A `bool` has two steps and an integer word has all its values.
#[test]
fn a_bool_and_an_integer_word_are_stepped() {
    assert_codec(&[false, true]);
    assert_eq!(<bool as Stepped>::COUNT, 2);
    assert_codec(&[0_u8, 7, 255]);
    assert_eq!(<u8 as Stepped>::COUNT, 256);
    assert_codec(&[0_u16, 40_000, u16::MAX]);
    assert_eq!(<u16 as Stepped>::COUNT, 65_536);
}

/// The derive names each step after its variant. A `bool` and an integer have no names.
#[test]
fn the_steps_of_an_enum_have_the_names_of_its_variants() {
    assert_eq!(Wave::NAMES, ["Sine", "Saw", "Square"]);
    assert_eq!(Rate::NAMES, ["Slow", "Fast", "Off"]);
    assert!(bool::NAMES.is_empty() && u8::NAMES.is_empty());
}
