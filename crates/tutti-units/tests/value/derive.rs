//! The checks of `#[derive(Unit)]` itself: the range-checked forms it writes.

mod bits_range {
    //! A `#[derive(Unit)]` type declared `bits = W` keeps the range-checked contract
    //! over `0..=(1 << width) - 1`, and adds `MAX` and `masked`.

    use crate::range_contract::{RangeContract, check_range_contract};
    use tutti_units::{OutOfRange, Unit};

    /// A 7-bit field.
    #[derive(Clone, Copy, Debug, PartialEq, Unit)]
    #[unit(range(bits = 7))]
    pub struct Seven(u8);

    /// A 28-bit field.
    #[derive(Clone, Copy, Debug, PartialEq, Unit)]
    #[unit(range(bits = 28))]
    pub struct TwentyEight(u32);

    /// The range is the width's bits all clear to all set.
    #[test]
    fn a_bits_type_holds_zero_to_all_bits_set() {
        check_range_contract(&RangeContract {
            new: Seven::new,
            get: Seven::get,
            valid: &[0, 1, 64, 127],
            invalid: &[128, 200, u8::MAX],
        });
        check_range_contract(&RangeContract {
            new: TwentyEight::new,
            get: TwentyEight::get,
            valid: &[0, 1, 0x0800_0000, 0x0FFF_FFFF],
            invalid: &[0x1000_0000, u32::MAX],
        });
        assert_eq!(Seven::MIN.get(), 0);
        assert_eq!(Seven::MAX.get(), 127);
        assert_eq!(TwentyEight::MAX.get(), 0x0FFF_FFFF);
    }

    /// `masked` keeps the low bits and agrees with `new` inside the range.
    #[test]
    fn masked_keeps_the_low_bits() {
        for raw in 0..=u8::MAX {
            assert_eq!(Seven::masked(raw).get(), raw & 0x7F);
            assert_eq!(Seven::new(raw), (raw < 128).then(|| Seven::masked(raw)));
        }
        assert_eq!(TwentyEight::masked(u32::MAX), TwentyEight::MAX);
    }

    /// The error carries the refused raw and is `Eq`.
    #[test]
    fn the_error_carries_the_raw_and_is_eq() {
        fn is_eq<T: Eq>(_: &T) {}
        let err = Seven::try_from(130).unwrap_err();
        is_eq(&err);
        assert_eq!(err, OutOfRange::<Seven>(130));
        assert!(err.to_string().contains("130"));
    }
}

mod span_range {
    //! `range(min = a, max = b)` over an integer raw writes the closed interval, its `MIN` and
    //! `MAX`, and an error that names the type and the range.

    use crate::range_contract::{RangeContract, check_range_contract};
    use tutti_units::{OutOfRange, RangeChecked, Unit};

    /// A voice count of `1..=8`.
    #[derive(Clone, Copy, Debug, PartialEq, Unit)]
    #[unit(range(min = 1, max = 8))]
    pub struct Voices(u8);

    /// A transposition of `-12..=12` semitones.
    #[derive(Clone, Copy, Debug, PartialEq, Unit)]
    #[unit(range(min = -12, max = 12))]
    pub struct Transpose(i8);

    /// Everything but the top: `0..=254`.
    #[derive(Clone, Copy, Debug, PartialEq, Unit)]
    #[unit(range(min = 0, max = 254))]
    pub struct NotTop(u8);

    /// An unsigned raw whose range starts above zero, and a signed one cut at the bottom only.
    #[derive(Clone, Copy, Debug, PartialEq, Unit)]
    #[unit(range(min = -127, max = 127))]
    pub struct NotBottom(i8);

    #[test]
    fn a_span_holds_exactly_its_closed_interval() {
        check_range_contract(&RangeContract {
            new: Voices::new,
            get: Voices::get,
            valid: &[1, 4, 8],
            invalid: &[0, 9, u8::MAX],
        });
        check_range_contract(&RangeContract {
            new: Transpose::new,
            get: Transpose::get,
            valid: &[-12, 0, 12],
            invalid: &[-13, 13, i8::MIN, i8::MAX],
        });
        check_range_contract(&RangeContract {
            new: NotTop::new,
            get: NotTop::get,
            valid: &[0, 254],
            invalid: &[255],
        });
        check_range_contract(&RangeContract {
            new: NotBottom::new,
            get: NotBottom::get,
            valid: &[-127, 127],
            invalid: &[-128],
        });
    }

    #[test]
    fn a_span_writes_its_ends() {
        assert_eq!((Voices::MIN.get(), Voices::MAX.get()), (1, 8));
        assert_eq!((Transpose::MIN.get(), Transpose::MAX.get()), (-12, 12));
        assert_eq!((NotTop::MIN.get(), NotTop::MAX.get()), (0, 254));
        assert_eq!((NotBottom::MIN.get(), NotBottom::MAX.get()), (-127, 127));
    }

    #[test]
    fn the_error_names_the_type_the_range_and_the_raw() {
        let err = Transpose::try_from(13).unwrap_err();
        assert_eq!(err, OutOfRange::<Transpose>(13));
        assert_eq!(err.to_string(), "Transpose: 13 is not within -12..=12");
        assert_eq!(format!("{err:?}"), "OutOfRange<Transpose>(13)");
        assert_eq!(<Transpose as RangeChecked>::NAME, "Transpose");
        assert_eq!(<Transpose as RangeChecked>::RANGE, "within -12..=12");
    }
}

mod ranged_derive {
    //! `#[derive(Unit)]` writes the range-checked contract over a predicate, and `new(..).unwrap()`
    //! is a constant.

    use crate::range_contract::{RangeContract, check_range_contract};
    use tutti_units::{OutOfRange, Quantity, Unit};

    /// A finite value in `0..=2`.
    #[derive(Clone, Copy, Debug, PartialEq, Unit)]
    #[unit(range(what = "finite and within 0..=2", valid = |raw| raw >= 0.0 && raw <= 2.0))]
    struct Closed(f64);

    /// A count of `1..=8`.
    #[derive(Clone, Copy, Debug, PartialEq, Unit)]
    #[cfg_attr(feature = "serde", unit(Serde))]
    #[unit(range(what = "within 1..=8", valid = |k| k >= 1 && k <= 8))]
    struct Count(u8);

    /// A tilt in `-1..=1`, neutral `0`.
    #[derive(Clone, Copy, Debug, PartialEq, Unit)]
    #[cfg_attr(feature = "serde", unit(Serde))]
    #[unit(range(min = -1.0, max = 1.0, neutral = 0.0))]
    struct Tilt(f64);

    /// A level in `0..=4`, neutral `1`.
    #[derive(Clone, Copy, Debug, PartialEq, Unit)]
    #[unit(range(min = 0.0, max = 4.0, neutral = 1.0))]
    struct Level(f64);

    /// A value from `0` to the largest float, neutral `0`.
    #[derive(Clone, Copy, Debug, PartialEq, Unit)]
    #[unit(range(min = 0.0, max = f64::MAX, neutral = 0.0))]
    struct Big(f64);

    const TWO: Closed = Closed::new(2.0).unwrap();

    /// The range of a predicate is exactly the raws it accepts: a NaN and an infinity fail the
    /// comparisons, and nothing is clamped.
    #[test]
    fn a_float_predicate_refuses_nan_and_the_infinities() {
        check_range_contract(&RangeContract {
            new: Closed::new,
            get: Closed::get,
            valid: &[0.0, 1.0, 2.0],
            invalid: &[-0.0001, 2.0001, f64::NAN, f64::INFINITY, f64::NEG_INFINITY],
        });
        check_range_contract(&RangeContract {
            new: Count::new,
            get: Count::get,
            valid: &[1, 8],
            invalid: &[0, 9, u8::MAX],
        });
    }

    /// `new(..).unwrap()` is usable in a constant, so a literal that is no value cannot compile.
    #[test]
    fn new_unwrap_is_const() {
        assert_eq!(TWO.get(), 2.0);
    }

    /// The refused raw rides in the error, whose text names it and the range.
    #[test]
    fn try_from_carries_the_refused_raw() {
        assert_eq!(Count::try_from(9), Err(OutOfRange::<Count>(9)));
        assert_eq!(
            OutOfRange::<Count>(9).to_string(),
            "Count: 9 is not within 1..=8".to_string()
        );
        assert_eq!(u8::from(Count::new(3).unwrap()), 3);
    }

    /// An `f64` raw is a `Quantity` reading its raw.
    #[test]
    fn an_f64_raw_is_a_quantity_reading_its_raw() {
        assert_eq!(Quantity::get(Closed::new(1.5).unwrap()), 1.5);
    }

    /// The derive writes `Quantity` for every `f64` raw, and an interval type is a `Unit` too.
    #[test]
    fn quantity_is_written_for_a_non_unit_and_an_interval_type_is_a_unit() {
        fn quantity<Q: Quantity>(_: Q) {}
        fn unit<U: tutti_units::Unit>(_: U) {}
        quantity(tutti_units::FramesPerBeat::new(24_000.0).expect("in range"));
        unit(tutti_units::Normalized::new(0.5).expect("in range"));
    }

    /// The interval form refuses outside its literals and writes its words from them.
    #[test]
    fn an_interval_is_checked_against_its_literals() {
        check_range_contract(&RangeContract {
            new: Level::new,
            get: Level::get,
            valid: &[0.0, 1.0, 4.0],
            invalid: &[-0.1, 4.1, f64::NAN, f64::INFINITY, f64::NEG_INFINITY],
        });
        assert_eq!(
            OutOfRange::<Level>(5.0).to_string(),
            "Level: 5.0 is not within 0..=4"
        );
    }

    /// `from_raw` holds the interval: past an end it lands on the end, an infinity on its nearer
    /// end, a NaN on the neutral, and a value inside passes untouched.
    #[test]
    fn an_interval_saturates_through_from_raw() {
        assert_eq!(Level::from_raw(9.0), Level::MAX);
        assert_eq!(Level::from_raw(-9.0), Level::MIN);
        assert_eq!(Level::from_raw(f64::INFINITY), Level::MAX);
        assert_eq!(Level::from_raw(f64::NEG_INFINITY), Level::MIN);
        assert_eq!(Level::from_raw(f64::NAN).get(), 1.0);
        assert_eq!(Level::from_raw(2.5).get(), 2.5);
        assert_eq!(Level::clamped(f64::NAN), Level::default());
        assert_eq!(Quantity::get(Level::new(3.0).unwrap()), 3.0);
    }

    /// A unit with a declared interval is a `Quantity`, orders, prints its raw and has the
    /// interval's `min`, `max` and `clamp`.
    #[test]
    fn an_interval_orders_prints_and_clamps() {
        assert_eq!(Quantity::get(Level::new(2.5).unwrap()), 2.5);
        assert!(Level::MIN < Level::MAX);
        assert_eq!(Level::new(2.5).unwrap().to_string(), "2.5");
        assert_eq!(
            Level::new(1.0).unwrap().max(Level::new(3.0).unwrap()),
            Level::new(3.0).unwrap()
        );
        assert_eq!(
            Level::new(1.0).unwrap().min(Level::new(3.0).unwrap()),
            Level::new(1.0).unwrap()
        );
        assert_eq!(
            Level::new(3.5)
                .unwrap()
                .clamp(Level::new(1.0).unwrap(), Level::new(2.0).unwrap()),
            Level::new(2.0).unwrap()
        );
        assert_eq!(
            Level::new(0.5)
                .unwrap()
                .clamp(Level::new(1.0).unwrap(), Level::new(2.0).unwrap()),
            Level::new(1.0).unwrap()
        );
        assert_eq!(
            Level::new(1.5)
                .unwrap()
                .clamp(Level::new(1.0).unwrap(), Level::new(2.0).unwrap()),
            Level::new(1.5).unwrap()
        );
    }

    /// `clamp` refuses an inverted pair, as `f64::clamp` does.
    #[test]
    #[should_panic(expected = "lower end")]
    fn clamp_panics_when_the_ends_are_inverted() {
        let _ = Level::new(1.0)
            .unwrap()
            .clamp(Level::new(2.0).unwrap(), Level::new(1.0).unwrap());
    }

    /// A symmetric interval negates inside itself and defaults to its neutral.
    #[test]
    fn a_symmetric_interval_negates() {
        assert_eq!(-Tilt::MAX, Tilt::MIN);
        assert_eq!(-Tilt::new(0.25).unwrap(), Tilt::new(-0.25).unwrap());
        assert_eq!(Tilt::default().get(), 0.0);
        assert_eq!(Level::default().get(), 1.0);
    }

    /// An `f64` bound may be `f64::MAX`: the error names it, and an infinity lands on it.
    #[test]
    fn an_interval_may_end_at_f64_max() {
        assert_eq!(Big::MAX.get(), f64::MAX);
        assert_eq!(Big::new(f64::INFINITY), None);
        assert_eq!(Big::from_raw(f64::INFINITY), Big::MAX);
        assert_eq!(Big::from_raw(-1.0), Big::MIN);
        assert_eq!(
            OutOfRange::<Big>(-1.0).to_string(),
            "Big: -1.0 is not within 0..=f64::MAX"
        );
    }

    /// No `f64` unit holds negative zero: `new`, `from_raw`, `clamped` and `Neg` of either form
    /// store positive zero, for a range that starts at zero and one that crosses it.
    #[test]
    fn negative_zero_is_held_as_positive_zero() {
        let held = [
            Closed::new(-0.0).unwrap().get(),
            Big::new(-0.0).unwrap().get(),
            Big::from_raw(-0.0).get(),
            Big::clamped(-0.0).get(),
            Tilt::new(-0.0).unwrap().get(),
            Tilt::from_raw(-0.0).get(),
            Tilt::clamped(-0.0).get(),
            (-Tilt::new(0.0).unwrap()).get(),
        ];
        for raw in held {
            assert_eq!(raw, 0.0);
            assert!(raw.is_sign_positive());
        }
    }

    /// `Serde` beside `range(..)` writes the raw and reads it back through `TryFrom<Raw>`: a raw the
    /// range refuses fails to deserialize with the error's text, NaN and an integer's overflow included.
    #[cfg(feature = "serde")]
    #[test]
    fn serde_writes_the_raw_and_refuses_a_refused_raw() {
        assert_eq!(
            serde_json::to_string(&Tilt::new(0.5).unwrap()).unwrap(),
            "0.5"
        );
        assert_eq!(
            serde_json::from_str::<Tilt>("-1.0").unwrap(),
            Tilt::new(-1.0).unwrap()
        );
        let refused = serde_json::from_str::<Tilt>("1.5").unwrap_err().to_string();
        assert!(
            refused.contains(&OutOfRange::<Tilt>(1.5).to_string()),
            "{refused}"
        );
        assert!(serde_json::from_str::<Tilt>("null").is_err());

        assert_eq!(serde_json::to_string(&Count::new(8).unwrap()).unwrap(), "8");
        assert_eq!(
            serde_json::from_str::<Count>("1").unwrap(),
            Count::new(1).unwrap()
        );
        let refused = serde_json::from_str::<Count>("9").unwrap_err().to_string();
        assert!(
            refused.contains(&OutOfRange::<Count>(9).to_string()),
            "{refused}"
        );
        assert!(serde_json::from_str::<Count>("0").is_err());
        assert!(serde_json::from_str::<Count>("300").is_err());
    }
}
