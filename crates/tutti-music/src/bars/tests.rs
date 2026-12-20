use super::*;

/// Bar 1 is index 0: the 1-based number and the 0-based index convert both ways.
#[test]
fn a_bar_number_is_one_based_and_its_index_zero_based() {
    assert_eq!(BarNumber::FIRST.index(), 0);
    assert_eq!(BarNumber::new(4).index(), 3);
    assert_eq!(BarNumber::from_index(3), BarNumber::new(4));
    // Pre-roll: bar 0 is index -1.
    assert_eq!(BarNumber::new(0).index(), -1);
}

/// Two positions subtract to a displacement, and a displacement moves a position.
#[test]
fn bar_numbers_and_counts_are_an_affine_pair() {
    let (a, b) = (BarNumber::new(2), BarNumber::new(7));
    assert_eq!(b - a, BarCount::new(5));
    assert_eq!(a + (b - a), b);
    assert_eq!(b - (b - a), a);
    let mut p = a;
    p += BarCount::new(3);
    p -= BarCount::new(1);
    assert_eq!(p, BarNumber::new(4));
}

/// A count adds, subtracts, negates and scales by an integer on either side.
#[test]
fn a_bar_count_composes_with_itself_and_integers() {
    let n = BarCount::new(3);
    assert_eq!(n + n, BarCount::new(6));
    assert_eq!(n - BarCount::new(5), BarCount::new(-2));
    assert_eq!(-n, BarCount::new(-3));
    assert_eq!(n * 4, BarCount::new(12));
    assert_eq!(4 * n, BarCount::new(12));
}

/// The `i32` of a plugin ABI widens losslessly and reads back; a bar outside
/// `i32` is refused, not truncated.
#[test]
fn a_bar_number_crosses_the_i32_abi() {
    assert_eq!(BarNumber::from(-3), BarNumber::new(-3));
    assert_eq!(i32::try_from(BarNumber::new(12)), Ok(12));
    for n in [i64::from(i32::MIN), i64::from(i32::MAX)] {
        assert_eq!(i64::from(i32::try_from(BarNumber::new(n)).unwrap()), n);
    }
    for n in [i64::from(i32::MAX) + 1, i64::from(i32::MIN) - 1, i64::MAX] {
        assert!(i32::try_from(BarNumber::new(n)).is_err(), "{n}");
    }
}

/// A bar number prints as the number a musician reads.
#[test]
fn bars_display_as_their_number() {
    assert_eq!(BarNumber::new(5).to_string(), "5");
    assert_eq!(BarCount::new(-2).to_string(), "-2");
}

#[test]
fn bar_number_is_an_affine_space() {
    // Subtracting two positions gives a displacement; adding a displacement
    // to a position gives a position. `BarNumber + BarNumber` is deliberately
    // absent, exactly as `Beat + Beat` is.
    assert_eq!(BarNumber::new(7) - BarNumber::new(3), BarCount::new(4));
    assert_eq!(BarNumber::new(3) + BarCount::new(4), BarNumber::new(7));
    assert_eq!(BarNumber::new(7) - BarCount::new(4), BarNumber::new(3));

    // `BarCount` composes with itself, negates, and scales by a whole number.
    assert_eq!(BarCount::new(2) + BarCount::new(3), BarCount::new(5));
    assert_eq!(BarCount::new(5) - BarCount::new(3), BarCount::new(2));
    assert_eq!(-BarCount::new(4), BarCount::new(-4));
    assert_eq!(BarCount::new(3) * 4, BarCount::new(12));
    assert_eq!(4 * BarCount::new(3), BarCount::new(12));

    let mut c = BarCount::new(2);
    c += BarCount::new(3);
    assert_eq!(c, BarCount::new(5));
    c -= BarCount::new(1);
    assert_eq!(c, BarCount::new(4));

    // The constructors every other unit newtype in this crate also has.
    assert_eq!(BarNumber::new(3).get(), 3);
    assert_eq!(BarCount::new(3).get(), 3);
    assert_eq!(BarNumber::new(2).to_string(), "2");
    assert_eq!(BarCount::new(2).to_string(), "2");

    let mut b = BarNumber::FIRST;
    b -= BarCount::new(1);
    assert_eq!(b, BarNumber::new(0), "pre-roll bars are legal");
    b += BarCount::new(1);
    b += BarCount::new(3);
    assert_eq!(b, BarNumber::new(4));

    // The 1-based/0-based conversion lives in one place.
    assert_eq!(BarNumber::FIRST.index(), 0);
    assert_eq!(BarNumber::from_index(0), BarNumber::FIRST);
}

/// Every operator stops at the ends of an `i64` instead of overflowing, and the default bar is
/// the first.
#[test]
fn bar_arithmetic_saturates_at_the_ends_of_i64() {
    let (max, min) = (BarNumber::new(i64::MAX), BarNumber::new(i64::MIN));
    assert_eq!(max + BarCount::new(1), max);
    assert_eq!(min - BarCount::new(1), min);
    assert_eq!(max - min, BarCount::new(i64::MAX));
    assert_eq!(min - max, BarCount::new(i64::MIN));
    assert_eq!(
        BarCount::new(i64::MAX) + BarCount::new(1),
        BarCount::new(i64::MAX)
    );
    assert_eq!(
        BarCount::new(i64::MIN) - BarCount::new(1),
        BarCount::new(i64::MIN)
    );
    assert_eq!(-BarCount::new(i64::MIN), BarCount::new(i64::MAX));
    assert_eq!(BarCount::new(i64::MAX) * 2, BarCount::new(i64::MAX));
    assert_eq!(-3 * BarCount::new(i64::MAX), BarCount::new(i64::MIN));
    assert_eq!(min.index(), i64::MIN);
    assert_eq!(BarNumber::from_index(i64::MAX), max);
    let mut bar = max;
    bar += BarCount::new(5);
    assert_eq!(bar, max);
    assert_eq!(BarNumber::default(), BarNumber::FIRST);
}
