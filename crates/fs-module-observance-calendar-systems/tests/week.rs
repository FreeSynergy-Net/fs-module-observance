//! Rows for the week, the weekday, the months of a year and the shape of a month.

use fs_kernel_types::{BasicValue, Date};
use fs_module_observance_calendar_systems::{
    CalendarCode, CalendarSystem, SystemMonth, Week, WeekPreference, WeekRule,
};

fn day(text: &str) -> Date {
    Date::parse(text).expect("fixed date")
}

fn system(name: &str) -> CalendarSystem {
    CalendarSystem::parse(name).expect("registered")
}

#[test]
fn weekday_is_right_before_and_after_the_epoch() {
    let gregorian = system("gregory");
    // 2001-01-01 was a Monday (index 0); 1800-01-01 a Wednesday; 2024-02-01 a Thursday.
    for (text, index) in [
        ("2001-01-01", 0),
        ("1800-01-01", 2),
        ("2024-02-01", 3),
        ("0000-01-01", 5),
    ] {
        assert_eq!(gregorian.system().weekday(day(text)), Ok(index), "{text}");
    }
}

#[test]
fn weeks_run_on_over_every_month_border_in_every_system() {
    for system in CalendarSystem::all() {
        let mut previous = system.system().weekday(day("2023-12-25")).expect("weekday");
        let mut today = day("2023-12-25");
        for _ in 0..800 {
            today = today.plus_days(1).expect("date");
            let index = system.system().weekday(today).expect("weekday");
            assert_eq!(index, (previous + 1) % 7, "{system}: {today:?}");
            previous = index;
        }
    }
}

#[test]
fn hebrew_leap_year_has_thirteen_months_in_order() {
    let hebrew = system("hebrew");
    let leap = hebrew.system().months_of(5784).expect("months");
    assert_eq!(leap.len(), 13);
    assert_eq!(leap.iter().filter(|m| m.is_leap()).count(), 1);
    assert_eq!(leap[0], SystemMonth::new(1).expect("month"));
    let common = hebrew.system().months_of(5785).expect("months");
    assert_eq!(common.len(), 12);
    assert!(common.iter().all(|m| !m.is_leap()));
}

#[test]
fn month_lengths_add_up_to_the_year_length_in_every_system() {
    for system in CalendarSystem::all() {
        for year in [1999, 2024, 2025] {
            let Ok(months) = system.system().months_of(year) else {
                continue;
            };
            let total: i64 = months
                .iter()
                .map(|m| i64::from(system.system().month_shape(year, *m).expect("shape").days()))
                .sum();
            let start = system
                .system()
                .day_of(fs_module_observance_calendar_systems::Fields::new(
                    year, months[0], 1,
                ))
                .expect("day 1");
            let next = system
                .system()
                .day_of(fs_module_observance_calendar_systems::Fields::new(
                    year + 1,
                    SystemMonth::new(1).expect("month"),
                    1,
                ))
                .expect("next day 1");
            assert_eq!(total, start.days_until(&next), "{system} {year}");
        }
    }
}

#[test]
fn month_shape_of_a_leap_february_and_its_rows() {
    let gregorian = system("gregory");
    let february = SystemMonth::new(2).expect("month");
    let shape = gregorian
        .system()
        .month_shape(2024, february)
        .expect("shape");
    assert_eq!((shape.first_weekday(), shape.days()), (3, 29));
    let week = gregorian.system().week();
    let monday = WeekPreference::new(&week, 0, &[5, 6]).expect("preference");
    let sunday = WeekPreference::new(&week, 6, &[5, 6]).expect("preference");
    assert_eq!(shape.rows(&week, &monday), 5);
    // 29 days starting on Thursday: with Sunday first the lead is 4, so (4 + 29) / 7 rounds up to 5 as well; a month of 28
    // days starting on the first day has exactly 4 rows.
    assert_eq!(shape.rows(&week, &sunday), 5);
    let february_2026 = gregorian
        .system()
        .month_shape(2026, february)
        .expect("shape");
    assert_eq!(
        (february_2026.first_weekday(), february_2026.days()),
        (6, 28)
    );
    let sunday_first = WeekPreference::new(&week, 6, &[5, 6]).expect("preference");
    assert_eq!(february_2026.rows(&week, &sunday_first), 4);
}

#[test]
fn preference_indices_must_be_below_the_week_length() {
    let week = system("gregory").system().week();
    for (first, weekend) in [(7u8, vec![5u8]), (0, vec![7]), (255, vec![])] {
        let refused = WeekPreference::new(&week, first, &weekend).expect_err("refused");
        assert_eq!(refused.code(), CalendarCode::WeekIndex);
    }
}

#[test]
fn an_unknown_week_rule_is_refused() {
    assert_eq!(WeekRule::parse("continuous"), Ok(WeekRule::Continuous));
    assert_eq!(WeekRule::parse("month-bound"), Ok(WeekRule::MonthBound));
    let refused = WeekRule::parse("fortnight").expect_err("refused");
    assert_eq!(refused.code(), CalendarCode::WeekRule);
    assert_eq!(system("gregory").system().week().length(), 7);
    let _: Week = system("hebrew").system().week();
}
