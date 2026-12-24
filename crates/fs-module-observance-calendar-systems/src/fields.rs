//! The three numbers of a day inside one calendar system.
//!
//! Pattern: Value object – a checked month (number and leap flag) and the plain year and day fields a `System`
//! reads and writes. Whether the day exists is the system's to say (`System::day_of`).

use fs_kernel_types::coded::Coded;

use crate::CalendarCode;

/// A month of a calendar system: its number and whether it is the leap month of that number.
///
/// The number is the one of the system's month code (Hebrew Tishri = 1 … Elul = 12, the leap month Adar I is the
/// leap month 5; Chinese leap months repeat the number of the month they follow), 1 to 13 (Coptic, Ethiopic).
/// Whether that month exists in a given year is checked with the whole day.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SystemMonth {
    number: u8,
    leap: bool,
}

impl SystemMonth {
    /// A regular month.
    ///
    /// # Errors
    /// [`CalendarCode::MonthNumber`] outside 1 to 13.
    pub fn new(number: u8) -> Result<Self, Coded<CalendarCode>> {
        Self::checked(number, false)
    }

    /// The leap month of that number.
    ///
    /// # Errors
    /// [`CalendarCode::MonthNumber`] outside 1 to 13.
    pub fn leap(number: u8) -> Result<Self, Coded<CalendarCode>> {
        Self::checked(number, true)
    }

    pub(crate) fn checked(number: u8, leap: bool) -> Result<Self, Coded<CalendarCode>> {
        if (1..=13).contains(&number) {
            Ok(Self { number, leap })
        } else {
            Err(CalendarCode::MonthNumber.failure())
        }
    }

    /// The month number, 1 to 13.
    #[must_use]
    pub fn number(self) -> u8 {
        self.number
    }

    /// Whether this is the leap month of its number.
    #[must_use]
    pub fn is_leap(self) -> bool {
        self.leap
    }
}

/// Year, month and day as one calendar system counts them. The year is the system's extended year (a proleptic
/// number that may be zero or negative; for the Chinese and Korean calendars the related Gregorian year).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Fields {
    year: i32,
    month: SystemMonth,
    day: u8,
}

impl Fields {
    /// The three numbers; no check that the day exists.
    #[must_use]
    pub fn new(year: i32, month: SystemMonth, day: u8) -> Self {
        Self { year, month, day }
    }

    /// The year.
    #[must_use]
    pub fn year(&self) -> i32 {
        self.year
    }

    /// The month.
    #[must_use]
    pub fn month(&self) -> SystemMonth {
        self.month
    }

    /// The day of the month, counted from 1.
    #[must_use]
    pub fn day(&self) -> u8 {
        self.day
    }
}
