//! A calendar system: the trait every system sits behind, and the checked name that picks one.
//!
//! Pattern: Strategy – one `System` object per calendar; a new calendar is a new row in the registry, existing
//! code stays untouched. `CalendarSystem` is the checked name (Value object) resolved by the one registry.

use std::fmt;

use fs_kernel_types::Date;
use fs_kernel_types::coded::Coded;

use crate::{CalendarCode, Fields, MonthShape, SystemMonth, Week, registry};

/// One calendar system, able to turn a Gregorian day into its own numbers and back.
///
/// Pattern: Strategy – the objects differ only in the calendar they know; none of their foreign types leaks out.
pub trait System: Send + Sync {
    /// The BCP 47 `-u-ca-` keyword of the system, such as `hebrew` or `islamic-umalqura`.
    fn name(&self) -> &'static str;

    /// The numbers of a Gregorian day in this system.
    ///
    /// # Errors
    /// [`CalendarCode::OutOfRange`] if the system cannot count that day (every system counts years -9999 to 9999).
    fn fields_of(&self, day: Date) -> Result<Fields, Coded<CalendarCode>>;

    /// The Gregorian day of these numbers.
    ///
    /// # Errors
    /// [`CalendarCode::NoSuchDate`] if the day does not exist in this system; [`CalendarCode::OutOfRange`] if it
    /// exists but has no date in the years 0000 to 9999 of the shared date type.
    fn day_of(&self, fields: Fields) -> Result<Date, Coded<CalendarCode>>;

    /// The week of this system (its length, the weekday of the shared day-count epoch, the rule): data of the registry row.
    fn week(&self) -> Week;

    /// The weekday of a Gregorian day as an index below the week length, counted from the system's own day 0.
    ///
    /// The day number is a signed count of days from one Gregorian epoch, so days before it stay correct.
    ///
    /// # Errors
    /// [`CalendarCode::OutOfRange`] if the system cannot count that day.
    fn weekday(&self, day: Date) -> Result<u8, Coded<CalendarCode>> {
        self.fields_of(day)?;
        Ok(self.week().weekday_of(day))
    }

    /// The months of one year in the system's own order, each with its leap flag (Hebrew leap years have 13).
    ///
    /// Found by walking the days of the year with `fields_of`, so the system's own successor rules decide the order.
    ///
    /// # Errors
    /// [`CalendarCode::OutOfRange`] if the year lies outside the shared date type; [`CalendarCode::NoSuchDate`] if the year has no day 1.
    fn months_of(&self, year: i32) -> Result<Vec<SystemMonth>, Coded<CalendarCode>> {
        let first = self.day_of(Fields::new(year, SystemMonth::new(1)?, 1))?;
        let mut months: Vec<SystemMonth> = Vec::new();
        let mut day = first;
        loop {
            let fields = self.fields_of(day)?;
            if fields.year() != year {
                break;
            }
            if months.last() != Some(&fields.month()) {
                months.push(fields.month());
            }
            match day.plus_days(1) {
                Some(next) => day = next,
                None => break,
            }
        }
        Ok(months)
    }

    /// The shape of one month: its weekday of day 1 and its number of days; the successor month is the system's own.
    ///
    /// # Errors
    /// [`CalendarCode::NoSuchDate`] if the year does not have that month; [`CalendarCode::OutOfRange`] outside the date type.
    fn month_shape(
        &self,
        year: i32,
        month: SystemMonth,
    ) -> Result<MonthShape, Coded<CalendarCode>> {
        let months = self.months_of(year)?;
        let at = months.iter().position(|m| *m == month).ok_or_else(|| {
            CalendarCode::NoSuchDate
                .failure()
                .with_text("system", self.name())
        })?;
        let first = self.day_of(Fields::new(year, month, 1))?;
        let next_first = match months.get(at + 1) {
            Some(next) => self.day_of(Fields::new(year, *next, 1))?,
            None => self.day_of(Fields::new(year + 1, SystemMonth::new(1)?, 1))?,
        };
        let days = u8::try_from(first.days_until(&next_first)).map_err(|_| {
            CalendarCode::OutOfRange
                .failure()
                .with_text("system", self.name())
        })?;
        Ok(MonthShape::new(month, self.week().weekday_of(first), days))
    }
}

/// The checked name of a calendar system. Only names of the registry exist as values.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CalendarSystem {
    name: &'static str,
}

impl CalendarSystem {
    /// The system of that BCP 47 `-u-ca-` keyword.
    ///
    /// # Errors
    /// [`CalendarCode::UnknownSystem`] if the registry has no such system.
    pub fn parse(keyword: &str) -> Result<Self, Coded<CalendarCode>> {
        registry::find(keyword)
            .map(|system| Self {
                name: system.name(),
            })
            .ok_or_else(|| {
                CalendarCode::UnknownSystem
                    .failure()
                    .with_text("name", keyword)
            })
    }

    /// Every system of the registry, in the order of its table.
    pub fn all() -> impl Iterator<Item = Self> {
        registry::all().map(|system| Self {
            name: system.name(),
        })
    }

    /// The Gregorian calendar, the one every other system converts through.
    #[must_use]
    pub fn gregorian() -> Self {
        Self {
            name: registry::GREGORIAN,
        }
    }

    /// The keyword.
    #[must_use]
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// The object that knows this calendar.
    #[must_use]
    pub fn system(&self) -> &'static dyn System {
        // A value of this type exists only for a name the registry has.
        registry::find(self.name)
            .unwrap_or_else(|| unreachable!("checked name {} left the registry", self.name))
    }
}

impl fmt::Display for CalendarSystem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name)
    }
}
