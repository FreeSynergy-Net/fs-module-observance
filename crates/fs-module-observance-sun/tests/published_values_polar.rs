//! Polar day and night, a custom horizon, and the mutants by hand.
//! Values: US Naval Observatory AA API 4.0.1 (read 15.12.2026), see `tests/published_values.rs` for the method.

mod support;

use fs_kernel_types::GeoPoint;
use fs_module_observance_sun::{
    Horizon, HorizonName, SolarPositioning, SunEvent, SunQuery, SunSource, SunTimes,
};
use support::*;

// USNO, Tromso (69.6496 N, 18.956 E), 2026-12-21, tz +1: Sun "continuously below the Horizon"; Begin Civil
// Twilight 09:31, End Civil Twilight 13:53 (local) = 08:31Z and 12:53Z. Local day = from 2026-12-20T23:00Z.
#[test]
fn tromso_polar_night() {
    let t = times(69.6496, 18.956, "2026-12-20T23:00:00Z");
    assert_eq!(t.sunrise(), SunEvent::Never);
    assert_eq!(t.sunset(), SunEvent::Never);
    let (dawn, dusk) = civil(&t);
    assert!(near(dawn, "2026-12-21T08:31:00Z"));
    assert!(near(dusk, "2026-12-21T12:53:00Z"));
    let nautical = t.twilight(&HorizonName::new("nautical").unwrap()).unwrap();
    assert!(matches!(nautical.dawn, SunEvent::At(_)));
    // The transit still exists in the dark: between dawn and dusk.
    let SunEvent::At(noon) = t.solar_noon() else {
        panic!("a transit exists")
    };
    assert!(utc("2026-12-21T08:31:00Z") < noon && noon < utc("2026-12-21T12:53:00Z"));
}

// USNO, Tromso, 2026-06-21, tz +2: "continuously above the Horizon" and "above the Twilight Limit";
// Upper Transit 12:46 local = 10:46Z. Local day = from 2026-06-20T22:00Z.
#[test]
fn tromso_midnight_sun() {
    let t = times(69.6496, 18.956, "2026-06-20T22:00:00Z");
    assert_eq!(t.sunrise(), SunEvent::Always);
    assert_eq!(t.sunset(), SunEvent::Always);
    for twilight in t.twilights() {
        assert_eq!(twilight.dawn, SunEvent::Always);
        assert_eq!(twilight.dusk, SunEvent::Always);
    }
    assert!(near(t.solar_noon(), "2026-06-21T10:46:00Z"));
}

// Mutants by hand: a wrong answer must fail the same check the real answer passes.
#[test]
fn mutant_swapped_sunrise_and_sunset_fails() {
    let real = greenwich();
    let swapped = SunTimes::new(
        real.window(),
        real.sunset(),
        real.sunrise(),
        real.solar_noon(),
        real.twilights().to_vec(),
    );
    assert!(matches(&real, &GREENWICH));
    assert!(!matches(&swapped, &GREENWICH));
}

#[test]
fn mutant_swapped_dawn_and_dusk_fails() {
    let real = suva();
    let mut twilights = real.twilights().to_vec();
    for t in &mut twilights {
        std::mem::swap(&mut t.dawn, &mut t.dusk);
    }
    let mutant = SunTimes::new(
        real.window(),
        real.sunrise(),
        real.sunset(),
        real.solar_noon(),
        twilights,
    );
    assert!(matches(&real, &SUVA));
    assert!(!matches(&mutant, &SUVA));
}

#[test]
fn mutant_polar_answers_swapped_fail() {
    let night = times(69.6496, 18.956, "2026-12-20T23:00:00Z");
    assert_eq!(night.sunrise(), SunEvent::Never);
    assert_ne!(night.sunrise(), SunEvent::Always);
    let day = times(69.6496, 18.956, "2026-06-20T22:00:00Z");
    assert_ne!(day.sunrise(), SunEvent::Never);
}

#[test]
fn a_custom_horizon_is_data() {
    use fs_kernel_types::{Decimal, Measure, UnitRef};
    let angle = Measure::new(
        Decimal::parse("-18").unwrap(),
        UnitRef::ucum("deg").unwrap(),
    );
    let fajr = Horizon::custom(HorizonName::new("fajr-18").unwrap(), angle).unwrap();
    let point = GeoPoint::from_lat_lon(51.4769, -0.0005).unwrap();
    let mut query = SunQuery::new(point, day("2026-03-20T00:00:00Z"));
    query.horizons = vec![fajr];
    let t = SolarPositioning.times(&query).unwrap();
    let name = HorizonName::new("fajr-18").unwrap();
    let custom = t.twilight(&name).expect("asked for");
    // The same angle as the well-known `astronomical`: the same instant.
    let astro = SolarPositioning
        .times(&SunQuery::new(point, day("2026-03-20T00:00:00Z")))
        .unwrap();
    let well_known = astro
        .twilight(&HorizonName::new("astronomical").unwrap())
        .unwrap();
    assert_eq!(custom.dawn, well_known.dawn);
}
