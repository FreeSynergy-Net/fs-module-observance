//! Hostile rows: days that do not exist, limits, unknown names.

use fs_kernel_types::{BasicValue, Date};
use fs_module_observance_calendar_systems::{
    CalendarCode, CalendarSystem, SystemDate, SystemMonth,
};

fn system(name: &str) -> CalendarSystem {
    CalendarSystem::parse(name).expect("registered")
}

fn month(n: u8) -> SystemMonth {
    SystemMonth::new(n).expect("1..=13")
}

fn code<T: std::fmt::Debug>(
    r: Result<T, fs_kernel_types::coded::Coded<CalendarCode>>,
) -> CalendarCode {
    r.expect_err("must be refused").code()
}

#[test]
fn month_numbers_outside_one_to_thirteen_are_refused_at_construction() {
    assert_eq!(code(SystemMonth::new(0)), CalendarCode::MonthNumber);
    assert_eq!(code(SystemMonth::new(14)), CalendarCode::MonthNumber);
    assert_eq!(code(SystemMonth::leap(0)), CalendarCode::MonthNumber);
    assert_eq!(code(SystemMonth::new(u8::MAX)), CalendarCode::MonthNumber);
}

#[test]
fn month_thirteen_exists_only_where_the_system_has_it() {
    for name in [
        "gregory",
        "hebrew",
        "islamic-civil",
        "chinese",
        "julian",
        "persian",
        "indian",
    ] {
        assert_eq!(
            code(SystemDate::new(system(name), 2000, month(13), 1)),
            CalendarCode::NoSuchDate,
            "{name}"
        );
    }
    for name in ["coptic", "ethiopic"] {
        assert!(
            SystemDate::new(system(name), 1700, month(13), 1).is_ok(),
            "{name} has a thirteenth month"
        );
    }
}

#[test]
fn day_zero_and_days_past_the_month_end_are_refused() {
    let gregory = system("gregory");
    assert_eq!(
        code(SystemDate::new(gregory, 2026, month(1), 0)),
        CalendarCode::NoSuchDate
    );
    assert_eq!(
        code(SystemDate::new(gregory, 2026, month(4), 31)),
        CalendarCode::NoSuchDate
    );
    assert_eq!(
        code(SystemDate::new(gregory, 2026, month(1), 32)),
        CalendarCode::NoSuchDate
    );
}

#[test]
fn leap_day_exists_only_in_a_leap_year() {
    let gregory = system("gregory");
    assert!(SystemDate::new(gregory, 2024, month(2), 29).is_ok());
    assert_eq!(
        code(SystemDate::new(gregory, 2025, month(2), 29)),
        CalendarCode::NoSuchDate
    );
    assert_eq!(
        code(SystemDate::new(gregory, 1900, month(2), 29)),
        CalendarCode::NoSuchDate,
        "1900 is no leap year"
    );
    assert!(SystemDate::new(gregory, 2000, month(2), 29).is_ok());
    // The Julian calendar has a leap day in 1900.
    assert!(SystemDate::new(system("julian"), 1900, month(2), 29).is_ok());
}

#[test]
fn leap_month_exists_only_in_a_leap_year() {
    let hebrew = system("hebrew");
    let adar_one = SystemMonth::leap(5).expect("month 5");
    // 5784 (2023/24) is a Hebrew leap year, 5785 is not.
    assert!(SystemDate::new(hebrew, 5784, adar_one, 1).is_ok());
    assert_eq!(
        code(SystemDate::new(hebrew, 5785, adar_one, 1)),
        CalendarCode::NoSuchDate
    );
    // A leap month in a calendar without leap months.
    assert_eq!(
        code(SystemDate::new(system("gregory"), 2024, adar_one, 1)),
        CalendarCode::NoSuchDate
    );
    // Chinese: 2025 has a leap sixth month, 2024 has none.
    let leap_six = SystemMonth::leap(6).expect("month 6");
    assert!(SystemDate::new(system("chinese"), 2025, leap_six, 1).is_ok());
    assert_eq!(
        code(SystemDate::new(system("chinese"), 2024, leap_six, 1)),
        CalendarCode::NoSuchDate
    );
}

#[test]
fn days_outside_the_shared_date_type_are_refused_not_wrapped() {
    for name in ["gregory", "hebrew", "julian", "chinese"] {
        let sys = system(name);
        assert_eq!(
            code(SystemDate::new(sys, 20_000, month(1), 1)),
            CalendarCode::OutOfRange,
            "{name} far future"
        );
        assert_eq!(
            code(SystemDate::new(sys, -20_000, month(1), 1)),
            CalendarCode::OutOfRange,
            "{name} far past"
        );
    }
    assert_eq!(
        code(SystemDate::new(system("gregory"), 10_000, month(1), 1)),
        CalendarCode::OutOfRange
    );
    assert_eq!(
        code(SystemDate::new(system("gregory"), -1, month(1), 1)),
        CalendarCode::OutOfRange
    );
    assert!(SystemDate::new(system("gregory"), 0, month(1), 1).is_ok());
    assert!(SystemDate::new(system("gregory"), 9999, month(12), 31).is_ok());
}

#[test]
fn the_limits_of_the_date_type_convert_or_are_refused_without_a_panic() {
    let first = Date::parse("0000-01-01").expect("date");
    let last = Date::parse("9999-12-31").expect("date");
    for sys in CalendarSystem::all() {
        for end in [first, last] {
            match SystemDate::from_gregorian(sys, end) {
                Ok(day) => assert_eq!(day.to_gregorian(), end, "{sys}"),
                Err(e) => assert_eq!(e.code(), CalendarCode::OutOfRange, "{sys}"),
            }
        }
    }
}

#[test]
fn unknown_names_are_refused() {
    for name in [
        "",
        "Hebrew",
        "gregorian",
        "islamic",
        "iso8601",
        "-u-ca-hebrew",
        "hebrew ",
    ] {
        assert_eq!(
            code(CalendarSystem::parse(name)),
            CalendarCode::UnknownSystem,
            "{name:?}"
        );
    }
}
