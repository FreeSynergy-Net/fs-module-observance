//! Easter dates against published tables.
//!
//! Source of the rows (fetched 15.12.2026): Wikipedia, "List of dates for Easter", tables "Occurrences, weeks and
//! ordinal Sundays of the 35 Gregorian Easter dates" and "Occurrences of the 35 Julian Easter dates" (the counts are
//! those of Robert H. van Gent, "Perpetual Easter and Passover Calculator",
//! `https://webspace.science.uu.nl/~gent0113/easter/easter_text2c.htm`). The files in `tests/data` hold every year
//! 1583 to 9999 those tables name: the years listed per Gregorian date plus the "latest" and "next" year of every
//! date. The Orthodox file gives the JULIAN month and day; the test maps it through the `julian` system.
//! The text of the same page states the invariants checked at the end (Western between 22 March and 25 April,
//! Orthodox between 4 April and 8 May Gregorian, difference 0, 7, 28 or 35 days).

use fs_kernel_types::{BasicValue, Date};
use fs_module_observance_calendar_systems::{
    CalendarSystem, Computus, Orthodox, SystemDate, SystemMonth, Western,
};

fn rows(text: &str) -> Vec<(i32, u8, u8)> {
    text.lines()
        .map(|l| {
            let mut p = l.split('\t').map(|x| x.parse::<i32>().expect("number"));
            let (y, m, d) = (
                p.next().expect("year"),
                p.next().expect("month"),
                p.next().expect("day"),
            );
            (
                y,
                u8::try_from(m).expect("month"),
                u8::try_from(d).expect("day"),
            )
        })
        .collect()
}

#[test]
fn western_easter_matches_the_published_table() {
    let table = rows(include_str!("data/easter-western.tsv"));
    assert!(table.len() > 500);
    for (year, month, day) in table {
        let want = Date::parse(&format!("{year:04}-{month:02}-{day:02}")).expect("date");
        assert_eq!(Western.easter(year), Ok(want), "western {year}");
    }
}

#[test]
fn orthodox_easter_matches_the_published_julian_dates() {
    let table = rows(include_str!("data/easter-orthodox-julian.tsv"));
    assert!(table.len() > 100);
    let julian = CalendarSystem::parse("julian").expect("registered");
    for (year, month, day) in table {
        let want = SystemDate::new(julian, year, SystemMonth::new(month).expect("month"), day)
            .expect("exists");
        assert_eq!(
            Orthodox.easter(year),
            Ok(want.to_gregorian()),
            "orthodox {year}"
        );
    }
}

#[test]
fn easter_2000_to_2100_stays_in_the_published_ranges_and_differences() {
    let lo_w = |y: i32| Date::parse(&format!("{y:04}-03-22")).expect("date");
    let hi_w = |y: i32| Date::parse(&format!("{y:04}-04-25")).expect("date");
    let lo_o = |y: i32| Date::parse(&format!("{y:04}-04-04")).expect("date");
    let hi_o = |y: i32| Date::parse(&format!("{y:04}-05-08")).expect("date");
    for year in 2000..=2100 {
        let west = Western.easter(year).expect("western");
        let east = Orthodox.easter(year).expect("orthodox");
        assert!(
            lo_w(year) <= west && west <= hi_w(year),
            "western {year}: {west:?}"
        );
        assert!(
            lo_o(year) <= east && east <= hi_o(year),
            "orthodox {year}: {east:?}"
        );
        let gap = west.days_until(&east);
        assert!(
            [0, 7, 28, 35].contains(&gap),
            "{year}: Orthodox is {gap} days after Western"
        );
    }
}

#[test]
fn spot_years_named_in_the_published_text() {
    // 2000: 23 April both (a leap year, day 114); 2011: 24 April both; 2026: 5 April / 12 April; 2028: 16 April Orthodox.
    for (year, west, east) in [
        (2000, "2000-04-23", "2000-04-30"),
        (2011, "2011-04-24", "2011-04-24"),
        (2025, "2025-04-20", "2025-04-20"),
        (2026, "2026-04-05", "2026-04-12"),
        (2028, "2028-04-16", "2028-04-16"),
    ] {
        assert_eq!(
            Western.easter(year),
            Date::parse(west).map_err(|_| unreachable!()),
            "western {year}"
        );
        assert_eq!(
            Orthodox.easter(year),
            Date::parse(east).map_err(|_| unreachable!()),
            "orthodox {year}"
        );
    }
}
