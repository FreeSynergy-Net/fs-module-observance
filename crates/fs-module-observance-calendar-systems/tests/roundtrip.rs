//! Round trips Gregorian <-> every system over a long range of days, and conversion between two systems.

use fs_kernel_types::{BasicValue, Date};
use fs_module_observance_calendar_systems::{CalendarSystem, SystemDate};

#[test]
fn every_system_round_trips_every_ninth_day_of_the_whole_date_range_it_can_count() {
    let start = Date::parse("0200-01-01").expect("date");
    for sys in CalendarSystem::all() {
        let mut converted = 0_u32;
        for n in (0..3_000_000_i64).step_by(9) {
            let Some(day) = start.plus_days(n) else { break };
            let Ok(there) = SystemDate::from_gregorian(sys, day) else {
                continue;
            };
            let back = SystemDate::new(sys, there.year(), there.month(), there.day())
                .unwrap_or_else(|e| panic!("{sys}: {there} refused: {e:?}"));
            assert_eq!(back.to_gregorian(), day, "{sys}: {there}");
            assert_eq!(back, there, "{sys}");
            converted += 1;
        }
        assert!(converted > 100_000, "{sys} converted only {converted} days");
    }
}

#[test]
fn consecutive_days_step_by_one_in_every_system() {
    let start = Date::parse("2020-01-01").expect("date");
    for sys in CalendarSystem::all() {
        let mut previous = SystemDate::from_gregorian(sys, start).expect("convert");
        for n in 1..=1500 {
            let day = start.plus_days(n).expect("date");
            let today = SystemDate::from_gregorian(sys, day).expect("convert");
            let rolled = today.month() != previous.month() || today.year() != previous.year();
            assert!(
                rolled || today.day() == previous.day() + 1,
                "{sys}: {previous} -> {today}"
            );
            assert!(
                !rolled || today.day() == 1 || sys.name() == "japanese",
                "{sys}: {previous} -> {today}"
            );
            previous = today;
        }
    }
}

#[test]
fn a_day_moves_between_two_systems_and_back() {
    let hebrew = CalendarSystem::parse("hebrew").expect("registered");
    let julian = CalendarSystem::parse("julian").expect("registered");
    let day = SystemDate::from_gregorian(
        CalendarSystem::gregorian(),
        Date::parse("2026-12-15").expect("date"),
    )
    .expect("convert");
    let via = day
        .in_system(hebrew)
        .expect("convert")
        .in_system(julian)
        .expect("convert");
    assert_eq!(via.to_gregorian(), day.to_gregorian());
}
