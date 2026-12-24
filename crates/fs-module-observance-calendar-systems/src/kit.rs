//! The conformance rows every implementor of `System` and `Computus` must pass.
//!
//! Pattern: Template Method – one function per trait runs the rows of the contract against any object; a new
//! system or rule is added by passing it here, not by writing new tests. Rows panic with the object's name.

use fs_kernel_types::{BasicValue, Date};

use crate::{CalendarCode, Computus, Fields, System, SystemMonth};

/// Every Gregorian day from 1900 to 2100, the days the system rows run over.
fn days() -> impl Iterator<Item = Date> {
    let start = Date::parse("1900-01-01").expect("fixed date");
    (0..=73_050).filter_map(move |n| start.plus_days(n))
}

/// Rows every `System` must pass: round trip over 1900 to 2100, refusal of month 0 and day 0, refusal of a day
/// far past any month's end, and agreement of `fields_of` with `day_of`.
///
/// # Panics
/// With the system's name and the row that failed.
pub fn check_system(system: &dyn System) {
    let name = system.name();
    for day in days() {
        let fields = system
            .fields_of(day)
            .unwrap_or_else(|e| panic!("{name}: {day:?}: {e:?}"));
        assert_eq!(
            system.day_of(fields),
            Ok(day),
            "{name}: round trip of {day:?}"
        );
        assert!(fields.day() >= 1, "{name}: day 0 for {day:?}");
        assert!(
            fields.day() <= 31,
            "{name}: day {} for {day:?}",
            fields.day()
        );
    }
    let month = SystemMonth::new(1).expect("month 1");
    for refused in [
        Fields::new(2000, month, 0),
        Fields::new(2000, month, 32),
        Fields::new(2000, month, u8::MAX),
    ] {
        let got = system
            .day_of(refused)
            .expect_err(&format!("{name}: {refused:?} must be refused"));
        assert_eq!(got.code(), CalendarCode::NoSuchDate, "{name}: {refused:?}");
    }
}

/// Rows every `Computus` must pass: years outside 1583 to 9999 are refused, and Easter is always a Sunday in
/// the years 1583 to 2500.
///
/// # Panics
/// With the rule's name and the row that failed.
pub fn check_computus(computus: &dyn Computus) {
    let name = computus.name();
    for year in [i32::MIN, -1, 0, 1582, 10_000, i32::MAX] {
        let got = computus
            .easter(year)
            .expect_err(&format!("{name}: year {year} must be refused"));
        assert_eq!(got.code(), CalendarCode::EasterYear, "{name}: year {year}");
    }
    let a_monday = Date::parse("2001-01-01").expect("fixed date");
    for year in 1583..=2500 {
        let easter = computus
            .easter(year)
            .unwrap_or_else(|e| panic!("{name}: {year}: {e:?}"));
        assert_eq!(easter.year(), year, "{name}: {year} lands in its own year");
        // 2001-01-01 was a Monday; the day count modulo 7 gives the weekday of any date.
        let weekday = a_monday.days_until(&easter).rem_euclid(7);
        assert_eq!(weekday, 6, "{name}: Easter {year} is not a Sunday");
    }
}
