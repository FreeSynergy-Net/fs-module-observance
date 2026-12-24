//! Known conversions, checked against published values.
//!
//! 2026-12-15 (a Tuesday):
//! * Hebrew 5 Tevet 5787: hebcal.com converter (`https://www.hebcal.com/converter?cfg=json&gy=2026&gm=12&gd=15&g2h=1`,
//!   fetched 15.12.2026 -> `hy 5787, hm Tevet, hd 5`); also fits Hanukkah 2026 (25 Kislev = 5 December).
//! * Islamic: aladhan.com `gToH/15-12-2026` (fetched 15.12.2026, method HJCoSA) gives 6 Rajab 1448; the Umm al-Qura
//!   civil calendar of Saudi Arabia gives the same day, which this test pins for `islamic-umalqura`.
//! * Julian 2 December 2026: the Julian calendar is 13 days behind the Gregorian in 1900 to 2099
//!   (Wikipedia "Julian calendar", table of conversion).
//! * Chinese: Hong Kong Observatory `lunardate.php?date=2026-12-15` (fetched 15.12.2026) -> `LunarYear 丙午年,
//!   LunarDate 十一月初七`, month 11 day 7 of the year 2026 (related Gregorian year).
//! * Buddhist (+543), ROC (-1911), Persian 1405, Coptic 1743, Ethiopic 2019, Indian (Saka) 1948: the year of
//!   2026 from the published epoch offsets of those calendars (Buddhist Era 543 BCE, Minguo 1912 = 1, Persian
//!   year 1405 starts in March 2026, Coptic and Ethiopic years start in September 2026, Saka era 78 CE).
//!   Months and days of these systems are covered by the round-trip and kit rows, not by cited values.

use fs_kernel_types::{BasicValue, Date};
use fs_module_observance_calendar_systems::{CalendarSystem, SystemDate};

fn on_2026_12_15(name: &str) -> SystemDate {
    let sys = CalendarSystem::parse(name).expect("registered");
    SystemDate::from_gregorian(sys, Date::parse("2026-12-15").expect("date")).expect("convert")
}

fn numbers(day: &SystemDate) -> (i32, u8, bool, u8) {
    (
        day.year(),
        day.month().number(),
        day.month().is_leap(),
        day.day(),
    )
}

#[test]
fn hebrew_is_5_tevet_5787() {
    // ICU4X numbers the Hebrew months from Tishri = 1, so Tevet is month 4.
    assert_eq!(numbers(&on_2026_12_15("hebrew")), (5787, 4, false, 5));
}

#[test]
fn islamic_umalqura_is_6_rajab_1448() {
    assert_eq!(
        numbers(&on_2026_12_15("islamic-umalqura")),
        (1448, 7, false, 6)
    );
}

#[test]
fn julian_is_2_december_2026() {
    assert_eq!(numbers(&on_2026_12_15("julian")), (2026, 12, false, 2));
}

#[test]
fn chinese_is_month_11_day_7() {
    assert_eq!(numbers(&on_2026_12_15("chinese")), (2026, 11, false, 7));
}

#[test]
fn the_year_numbers_of_the_epoch_offset_calendars() {
    assert_eq!(on_2026_12_15("buddhist").year(), 2026 + 543);
    assert_eq!(on_2026_12_15("roc").year(), 2026 - 1911);
    assert_eq!(on_2026_12_15("persian").year(), 1405);
    assert_eq!(on_2026_12_15("coptic").year(), 1743);
    assert_eq!(on_2026_12_15("ethiopic").year(), 2019);
    assert_eq!(on_2026_12_15("indian").year(), 1948);
    assert_eq!(on_2026_12_15("gregory").year(), 2026);
}

#[test]
fn old_published_anchor_days() {
    // 1 Muharram 1 AH (civil) = Friday 16 July 622 Julian (Reingold and Dershowitz): 0622-07-19 Gregorian proleptic.
    let civil = CalendarSystem::parse("islamic-civil").expect("registered");
    let day = SystemDate::from_gregorian(civil, Date::parse("0622-07-19").expect("date"))
        .expect("convert");
    assert_eq!((day.year(), day.month().number(), day.day()), (1, 1, 1));
    // 1 Tishri 1 AM = 7 October 3761 BCE Julian; out of the shared date type, so the anchor is 1 Tishri 3761 (year 0).
    let hebrew = CalendarSystem::parse("hebrew").expect("registered");
    let new_year = SystemDate::from_gregorian(hebrew, Date::parse("0000-09-24").expect("date"))
        .expect("convert");
    assert_eq!(new_year.year(), 3761);
    // 1 January 1 Julian = 3 January 1 Gregorian proleptic; 15 October 1582 is 5 October 1582 Julian.
    let julian = CalendarSystem::parse("julian").expect("registered");
    let reform = SystemDate::from_gregorian(julian, Date::parse("1582-10-15").expect("date"))
        .expect("convert");
    assert_eq!(
        (reform.year(), reform.month().number(), reform.day()),
        (1582, 10, 5)
    );
}
