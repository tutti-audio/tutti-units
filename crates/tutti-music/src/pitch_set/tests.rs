use super::*;
use tutti_test_support::range_contract::{RangeContract, check_range_contract};

fn set(bits: u16) -> PitchClassSet {
    PitchClassSet::new(bits).unwrap()
}

/// The raw is the twelve bits: a raw with a bit past the twelfth is refused, and `masked`
/// keeps the low twelve of a raw a wire has just framed.
#[test]
fn the_range_is_twelve_bits() {
    check_range_contract(&RangeContract {
        new: PitchClassSet::new,
        get: PitchClassSet::get,
        valid: &[0, 1, 0x91, 0xAB5, 0x0FFF],
        invalid: &[0x1000, 0x8000, u16::MAX],
    });
    assert_eq!(PitchClassSet::MAX.get(), 0x0FFF);
    assert_eq!(PitchClassSet::masked(0xFFFF), PitchClassSet::MAX);
    assert_eq!(PitchClassSet::masked(0xF091), set(0x091));
    assert_eq!(PitchClassSet::default(), PitchClassSet::EMPTY);
}

/// Bit `n` is the class `n` semitones above the reference: the major triad `{0, 4, 7}` is
/// 0x91 and the minor triad `{0, 3, 7}` is 0x89.
#[test]
fn bit_n_is_the_class_n_semitones_up() {
    let major_triad = [PitchClass::C, PitchClass::E, PitchClass::G];
    assert_eq!(
        major_triad.into_iter().collect::<PitchClassSet>().get(),
        0x91
    );
    let minor_triad = [PitchClass::C, PitchClass::DSharp, PitchClass::G];
    assert_eq!(
        minor_triad.into_iter().collect::<PitchClassSet>().get(),
        0x89
    );
    for class in PitchClass::ALL {
        assert_eq!(
            PitchClassSet::from_iter([class]).get(),
            1 << class.semitones_above_c()
        );
    }
}

/// The major scale `{0, 2, 4, 5, 7, 9, 11}` is 0xAB5, the low twelve bits of the VST3
/// SDK's `0x5ab5` example.
#[test]
fn the_major_scale_is_0xab5() {
    let major = [0u8, 2, 4, 5, 7, 9, 11].map(PitchClass::from_semitones_above_c);
    assert_eq!(major.into_iter().collect::<PitchClassSet>().get(), 0xAB5);
    assert_eq!(set(0xAB5).len(), 7);
}

/// `above` rotates the twelve bits up by the root: a major triad over G is `{G, B, D}`, and a
/// major scale over D is `{D, E, F#, G, A, B, C#}`.
#[test]
fn above_places_a_set_over_its_root() {
    let g_major = set(0x91).above(PitchClass::G);
    assert_eq!(
        g_major.iter().collect::<Vec<_>>(),
        [PitchClass::D, PitchClass::G, PitchClass::B]
    );
    let d_major = set(0xAB5).above(PitchClass::D);
    let want = [
        PitchClass::CSharp,
        PitchClass::D,
        PitchClass::E,
        PitchClass::FSharp,
        PitchClass::G,
        PitchClass::A,
        PitchClass::B,
    ];
    assert_eq!(d_major.iter().collect::<Vec<_>>(), want);
    assert_eq!(set(0x91).above(PitchClass::C), set(0x91));
}

/// `relative_to` undoes `above`, over every one of the 4096 sets and the twelve roots, and
/// `above` keeps the count.
#[test]
fn relative_to_is_the_inverse_of_above_over_every_set_and_root() {
    for bits in 0..=PitchClassSet::MAX.get() {
        let s = set(bits);
        for root in PitchClass::ALL {
            let above = s.above(root);
            assert_eq!(above.relative_to(root), s, "{s:?} over {root}");
            assert_eq!(above.len(), s.len());
            assert_eq!(s.relative_to(root).above(root), s, "{s:?} to {root}");
        }
    }
}

/// `insert` and `remove` answer whether the set changed, and `contains` reads it back.
#[test]
fn insert_and_remove_report_whether_the_set_changed() {
    let mut s = PitchClassSet::EMPTY;
    assert!(s.is_empty());
    assert!(s.insert(PitchClass::E));
    assert!(!s.insert(PitchClass::E));
    assert!(s.contains(PitchClass::E) && !s.contains(PitchClass::F));
    assert!(s.remove(PitchClass::E));
    assert!(!s.remove(PitchClass::E));
    assert!(s.is_empty());
}

/// Union, intersection and complement are the bitwise ones, the complement within twelve bits.
#[test]
fn the_operators_are_union_intersection_and_complement_within_twelve_bits() {
    assert_eq!(set(0x91) | set(0x89), set(0x99));
    assert_eq!(set(0x91) & set(0x89), set(0x81));
    assert_eq!(!set(0x91), set(0xF6E));
    assert_eq!(!PitchClassSet::EMPTY, PitchClassSet::MAX);
    assert_eq!(!!set(0xAB5), set(0xAB5));
}

/// The iterator runs ascending from C, back to front too, and knows its length.
#[test]
fn the_iterator_is_ascending_double_ended_and_exact() {
    let it = set(0xAB5).iter();
    assert_eq!(it.len(), 7);
    let forward: Vec<_> = it.clone().collect();
    let mut backward: Vec<_> = it.rev().collect();
    backward.reverse();
    assert_eq!(forward, backward);
    assert!(forward.windows(2).all(|w| w[0] < w[1]));
    assert_eq!(
        PitchClassSet::MAX.iter().collect::<Vec<_>>(),
        PitchClass::ALL
    );
    assert_eq!(PitchClassSet::EMPTY.iter().next(), None);
}

/// A set prints as its classes.
#[test]
fn debug_lists_the_classes() {
    assert_eq!(format!("{:?}", set(0x91)), "PitchClassSet{C, E, G}");
    assert_eq!(format!("{:?}", PitchClassSet::EMPTY), "PitchClassSet{}");
}

#[cfg(feature = "serde")]
mod persisted {
    use super::*;
    use tutti_test_support::range_contract::check_range_serde;

    /// A set is its twelve bits in a document, and a raw past the twelfth is refused.
    #[test]
    fn serde_is_the_raw_and_refuses_a_bit_past_the_twelfth() {
        check_range_serde(&RangeContract {
            new: PitchClassSet::new,
            get: PitchClassSet::get,
            valid: &[0, 0x91, 0xAB5, 0x0FFF],
            invalid: &[0x1000, 0xFFFF],
        });
        assert_eq!(serde_json::to_string(&set(0x91)).unwrap(), "145");
        assert!(serde_json::from_str::<PitchClassSet>("4096").is_err());
    }
}
