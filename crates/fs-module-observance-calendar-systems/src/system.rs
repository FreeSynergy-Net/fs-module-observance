//! A calendar system: the trait every system sits behind, and the checked name that picks one.
//!
//! Pattern: Strategy – one `System` object per calendar; a new calendar is a new row in the registry, existing
//! code stays untouched. `CalendarSystem` is the checked name (Value object) resolved by the one registry.

use std::fmt;

use fs_kernel_types::Date;
use fs_kernel_types::coded::Coded;

use crate::{CalendarCode, Fields, registry};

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
