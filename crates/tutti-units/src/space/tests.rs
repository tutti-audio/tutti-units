use super::*;

// What is deliberately *absent* is as load-bearing as what is present.
// These must not compile; the ledger is here so a future contributor does
// not "helpfully" add them.
//
// - `Metres - Metres` — the difference can be negative, which no `Metres` is;
//   `Metres::abs_diff` is the replacement.
// - `Metres * f64`, `Metres / f64` — a negative or NaN factor leaves the range;
//   `Metres::scaled` is the replacement and returns `None` for it.
// - `-Metres`, `-Speed` — there is no signed distance or velocity type.
// - `Metres::from(f64)`, `Speed::from(f64)` — each could build a value the type
//   refuses; `new` is the checked constructor. `Metres` is a `Unit` whose `from_raw`
//   is `clamped`; `Speed` is not a `Unit`.
// - `Speed * Seconds -> Metres` — not yet used.
// - `Metres / Seconds -> Speed` — not yet used.
// - `Speed + Speed`, `Speed * f64` — the speed of sound is one medium's
//   constant, not an amount.
// - `Metres - Metres` — the difference can be negative, which no `Metres` is;
//   `Metres::abs_diff` is the replacement.
// - `Metres * f64`, `Metres / f64` — a negative or NaN factor leaves the range;
//   `Metres::scaled` is the replacement and returns `None` for it.
// - `-Metres`, `-Speed` — there is no signed distance or velocity type.
// - `Metres::from(f64)`, `Speed::from(f64)` — each could build a value the type
//   refuses; `new` is the checked constructor. `Metres` is a `Unit` whose `from_raw`
//   is `clamped`; `Speed` is not a `Unit`.
// - `Speed * Seconds -> Metres` — not yet used.
// - `Metres / Seconds -> Speed` — not yet used.
// - `Speed + Speed`, `Speed * f64` — the speed of sound is one medium's
//   constant, not an amount.

#[test]
fn azimuth_wraps_rather_than_saturating() {
    // The shipped bug this type exists to prevent: a saturating clamp maps
    // 190 degrees to 180 (hard left). It is 170 degrees to the *right*.
    assert_eq!(Azimuth(190.0).wrap(), Azimuth(-170.0));
    assert_eq!(Azimuth(-190.0).wrap(), Azimuth(170.0));

    // `rem_euclid`, not `%`: several full turns in either direction still
    // land in range, which plain `%` does not manage for negatives.
    assert_eq!(Azimuth(360.0 + 45.0).wrap(), Azimuth(45.0));
    assert_eq!(Azimuth(-720.0 - 45.0).wrap(), Azimuth(-45.0));

    // The range is half-open at +180: one endpoint, not two names for it.
    assert_eq!(Azimuth(180.0).wrap(), Azimuth(-180.0));
}

#[test]
fn azimuth_takes_the_short_way_across_the_seam() {
    // The second shipped bug: `to - self` reports -340 here. The listener
    // hears the panner sweep almost all the way around to travel 20
    // degrees.
    let from = Azimuth(170.0);
    let to = Azimuth(-170.0);
    assert_eq!(from.shortest_arc_to(to), ArcDegrees(20.0));
    assert_eq!(to.shortest_arc_to(from), ArcDegrees(-20.0));

    // And the interpolator built on it crosses the seam rather than
    // retreating from it: halfway from 170 to -170 is 180, not 0.
    assert_eq!(from.lerp_shortest(to, 0.5), Azimuth(-180.0));
    assert_eq!(from.lerp_shortest(to, 0.0), from);
    assert_eq!(from.lerp_shortest(to, 1.0), to);
}

#[test]
fn azimuth_rotation_stays_on_the_circle() {
    assert_eq!(Azimuth(170.0).rotate_by(ArcDegrees(20.0)), Azimuth(-170.0));
    // Mirroring across the front axis — the one operator a bearing keeps.
    assert_eq!(-Azimuth(45.0), Azimuth(-45.0));
}

#[test]
fn elevation_saturates_where_azimuth_wraps() {
    // Same numbers, opposite correct answers — which is why one angle
    // type could not serve both. Past the pole, elevation stops.
    assert_eq!(Elevation::clamped(120.0), Elevation::UP);
    assert_eq!(Elevation::clamped(-120.0), Elevation::DOWN);
    // Where the identical azimuth input wraps to the far side instead.
    assert_eq!(Azimuth(120.0).wrap(), Azimuth(120.0));
    assert_eq!(Azimuth(200.0).wrap(), Azimuth(-160.0));

    assert_eq!(
        Elevation::clamped(Elevation::NEUTRAL.get() + 30.0),
        Elevation(30.0)
    );
    assert_eq!(
        Elevation::clamped(Elevation(80.0).get() + 30.0),
        Elevation::UP
    );

    // Ordering is meaningful here and absent on `Azimuth`.
    assert!(Elevation::DOWN < Elevation::NEUTRAL);
    assert!(Elevation::NEUTRAL < Elevation::UP);
}

#[test]
fn elevation_lerp_needs_no_seam_handling() {
    assert_eq!(Elevation(0.0).lerp(Elevation(90.0), 0.5), Elevation(45.0));
    assert_eq!(
        Elevation(-90.0).lerp(Elevation(90.0), 0.5),
        Elevation::NEUTRAL
    );
}

#[test]
fn arc_degrees_composes_like_the_displacement_it_is() {
    assert_eq!(ArcDegrees(20.0) + ArcDegrees(15.0), ArcDegrees(35.0));
    assert_eq!(ArcDegrees(20.0) * 0.5, ArcDegrees(10.0));
    assert_eq!(-ArcDegrees(20.0), ArcDegrees(-20.0));
    assert!(ArcDegrees(10.0) < ArcDegrees(20.0));
}

/// **A distance over the speed of sound is the delay `r / c`**: 343 m at 343 m/s
/// is one second, and the delay is linear in the distance.
#[test]
fn a_distance_over_the_speed_of_sound_is_its_delay() {
    assert_eq!(
        Metres::new(343.0).unwrap() / Speed::SOUND_IN_AIR_20C,
        Seconds::new(1.0)
    );
    assert_eq!(
        Metres::new(171.5).unwrap() / Speed::SOUND_IN_AIR_20C,
        Seconds::new(0.5)
    );
    assert_eq!(Metres::NEUTRAL / Speed::SOUND_IN_AIR_20C, Seconds::new(0.0));
}

/// **The ratio of two distances is the bare number `a / b`**, the `1 / r` of an
/// inverse-distance gain.
#[test]
fn a_ratio_of_distances_is_a_bare_number() {
    assert_eq!(Metres::new(1.0).unwrap() / Metres::new(4.0).unwrap(), 0.25);
    assert_eq!(Metres::new(6.0).unwrap() / Metres::new(3.0).unwrap(), 2.0);
}

/// **`abs_diff` is the gap in either order**, and `Add` sums and stays in range.
#[test]
fn abs_diff_is_the_gap_and_add_keeps_the_range() {
    let (a, b) = (Metres::new(5.0).unwrap(), Metres::new(2.0).unwrap());
    assert_eq!(a.abs_diff(b), Metres::new(3.0).unwrap());
    assert_eq!(b.abs_diff(a), Metres::new(3.0).unwrap());
    assert_eq!(a.abs_diff(a), Metres::NEUTRAL);
    assert_eq!(a + b, Metres::new(7.0).unwrap());
    let mut c = a;
    c += b;
    assert_eq!(c, Metres::new(7.0).unwrap());
    assert_eq!(
        Metres::new(f64::MAX).unwrap() + Metres::new(f64::MAX).unwrap(),
        Metres::new(f64::MAX).unwrap()
    );
}

/// **`scaled` refuses what `new` refuses**: a negative or NaN factor and an
/// overflow.
#[test]
fn scaled_refuses_a_product_that_is_not_a_distance() {
    assert_eq!(
        Metres::new(2.0).unwrap().scaled(1.5),
        Some(Metres::new(3.0).unwrap())
    );
    assert_eq!(Metres::new(2.0).unwrap().scaled(0.0), Some(Metres::NEUTRAL));
    assert_eq!(Metres::new(2.0).unwrap().scaled(-1.0), None);
    assert_eq!(Metres::new(2.0).unwrap().scaled(f64::NAN), None);
    assert_eq!(Metres::new(f64::MAX).unwrap().scaled(2.0), None);
}

/// A distance and a speed order in their own unit.
#[test]
fn a_distance_and_a_speed_order() {
    assert!(Metres::new(1.0).unwrap() < Metres::new(3.0).unwrap());
    assert!(Speed::new(300.0).unwrap() < Speed::SOUND_IN_AIR_20C);
    assert_eq!(Metres::default(), Metres::NEUTRAL);
}
