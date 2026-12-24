//! The small value objects: horizons, names, windows.

use fs_kernel_types::coded::ErrorCode;
use fs_kernel_types::{BasicValue, Date, Decimal, Measure, UnitRef};
use fs_module_observance_sun::{Horizon, HorizonName, SunCode, SunWindow, WELL_KNOWN};

fn deg(text: &str) -> Measure {
    Measure::new(Decimal::parse(text).unwrap(), UnitRef::ucum("deg").unwrap())
}

#[test]
fn every_table_row_is_a_horizon_and_nothing_else_is() {
    for name in Horizon::well_known_names() {
        let horizon = Horizon::well_known(name).expect("table row");
        assert_eq!(horizon.name().as_str(), name);
    }
    assert_eq!(Horizon::well_known_names().count(), WELL_KNOWN.len());
    assert!(Horizon::well_known("fajr").is_none());
    let civil = Horizon::well_known("civil").unwrap();
    assert_eq!(civil.angle(), &deg("-6"));
}

#[test]
fn a_custom_horizon_is_checked() {
    let name = || HorizonName::new("peak").unwrap();
    assert!(Horizon::custom(name(), deg("-18")).is_ok());
    assert!(Horizon::custom(name(), deg("91")).is_err());
    assert!(Horizon::custom(name(), deg("-90.5")).is_err());
    let metres = Measure::new(Decimal::parse("-6").unwrap(), UnitRef::ece("MTR").unwrap());
    let refused = Horizon::custom(name(), metres).unwrap_err();
    assert_eq!(refused.code(), SunCode::HorizonAngle);
}

#[test]
fn names_are_lower_case_words() {
    for good in ["civil", "fajr-18", "a1"] {
        assert!(HorizonName::new(good).is_ok(), "{good}");
    }
    for bad in [
        "",
        "Civil",
        "two words",
        "-x",
        "x-",
        "a--b",
        &"x".repeat(41),
    ] {
        assert!(HorizonName::new(bad).is_err(), "{bad}");
    }
}

#[test]
fn the_codes_have_distinct_words() {
    let words: Vec<_> = SunCode::ALL.iter().map(|c| c.as_str()).collect();
    for (i, w) in words.iter().enumerate() {
        assert!(!words[i + 1..].contains(w));
    }
}

#[test]
fn a_utc_day_is_24_hours_from_midnight() {
    let window = SunWindow::utc_day(&Date::parse("2026-03-20").unwrap());
    assert_eq!(
        window.start().to_rfc3339().as_deref(),
        Some("2026-03-20T00:00:00.000Z")
    );
    assert_eq!(window.end().millis() - window.start().millis(), 86_400_000);
    assert_eq!(
        window.end(),
        SunWindow::utc_day(&Date::parse("2026-03-21").unwrap()).start()
    );
    let before_epoch = SunWindow::utc_day(&Date::parse("1969-12-31").unwrap());
    assert_eq!(before_epoch.start().millis(), -86_400_000);
}
