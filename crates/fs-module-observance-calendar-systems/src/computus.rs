//! The movable date of Easter, Western and Orthodox.
//!
//! Pattern: Strategy – one `Computus` object per church calendar; a new tradition is a new object. Both stand on the
//! `computus` crate (Gregorian and Julian formulas); the Orthodox date is its Julian Easter mapped to Gregorian
//! through the registry's `julian` system, so no calendar arithmetic is written here.

use fs_kernel_types::coded::Coded;
use fs_kernel_types::{BasicValue, Date};

use crate::{CalendarCode, CalendarSystem, SystemDate, SystemMonth};

/// The first and last year the `computus` crate answers for.
const FIRST_YEAR: i32 = 1583;
const LAST_YEAR: i32 = 9999;

/// A rule that gives Easter Sunday of a year.
///
/// Pattern: Strategy – the objects differ only in the rule; the answer is always a Gregorian date.
pub trait Computus: Send + Sync {
    /// A name for logs and tests: `western` or `orthodox`.
    fn name(&self) -> &'static str;

    /// Easter Sunday of the year `easter_year`, as a Gregorian date. The year is the one in which the day falls.
    ///
    /// # Errors
    /// [`CalendarCode::EasterYear`] outside 1583 to 9999; [`CalendarCode::OutOfRange`] if the date lies outside the
    /// years of the shared date type.
    fn easter(&self, easter_year: i32) -> Result<Date, Coded<CalendarCode>>;
}

/// Gregorian computus, as the Catholic and Protestant churches keep it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Western;

/// Julian computus, mapped to Gregorian, as the Orthodox churches keep it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Orthodox;

fn year_in_range(year: i32) -> Result<(), Coded<CalendarCode>> {
    if (FIRST_YEAR..=LAST_YEAR).contains(&year) {
        Ok(())
    } else {
        Err(CalendarCode::EasterYear
            .failure()
            .with_number("year", u64::try_from(year).unwrap_or(0)))
    }
}

/// A month and day as the `computus` crate returns them, turned into our types.
fn month_of(number: u32) -> Result<SystemMonth, Coded<CalendarCode>> {
    SystemMonth::new(u8::try_from(number).unwrap_or(0))
}

impl Computus for Western {
    fn name(&self) -> &'static str {
        "western"
    }

    fn easter(&self, easter_year: i32) -> Result<Date, Coded<CalendarCode>> {
        year_in_range(easter_year)?;
        let found =
            computus::gregorian(easter_year).map_err(|_| CalendarCode::EasterYear.failure())?;
        Date::parse(&format!(
            "{:04}-{:02}-{:02}",
            found.year, found.month, found.day
        ))
        .map_err(|_| CalendarCode::OutOfRange.failure())
    }
}

impl Computus for Orthodox {
    fn name(&self) -> &'static str {
        "orthodox"
    }

    fn easter(&self, easter_year: i32) -> Result<Date, Coded<CalendarCode>> {
        year_in_range(easter_year)?;
        let found =
            computus::julian(easter_year).map_err(|_| CalendarCode::EasterYear.failure())?;
        let julian = CalendarSystem::parse("julian")?;
        let day = u8::try_from(found.day).map_err(|_| CalendarCode::NoSuchDate.failure())?;
        SystemDate::new(julian, found.year, month_of(found.month)?, day).map(|d| d.to_gregorian())
    }
}
