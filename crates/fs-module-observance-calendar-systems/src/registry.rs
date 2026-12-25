//! The one registry: calendar name to the adapter object that knows it.
//!
//! Pattern: Adapter + Registry – one `System` object around an ICU4X calendar per row of `TABLE`. The table is the
//! shipped default list (the BCP 47 `-u-ca-` keywords are the standard's); a new calendar is a new row, nothing
//! else changes. No `icu_calendar` type is in a public signature of this crate.

use std::sync::LazyLock;

use fs_kernel_types::coded::Coded;
use fs_kernel_types::{BasicValue, Date};
use icu_calendar::types::{Month, YearInput};
use icu_calendar::{AnyCalendar, AnyCalendarKind, Date as IcuDate, Iso, Ref};

use crate::{CalendarCode, Fields, System, SystemMonth, Week};

/// The keyword of the Gregorian calendar.
pub(crate) const GREGORIAN: &str = "gregory";

/// Keyword and ICU4X calendar kind of every system offered.
/// The years ICU4X accepts for every calendar: -9999 to 9999 in the calendar's own numbering.
const YEARS: std::ops::RangeInclusive<i32> = -9999..=9999;

const TABLE: &[(&str, AnyCalendarKind)] = &[
    (GREGORIAN, AnyCalendarKind::Gregorian),
    ("hebrew", AnyCalendarKind::Hebrew),
    ("islamic-civil", AnyCalendarKind::HijriTabularTypeIIFriday),
    ("islamic-tbla", AnyCalendarKind::HijriTabularTypeIIThursday),
    ("islamic-umalqura", AnyCalendarKind::HijriUmmAlQura),
    ("chinese", AnyCalendarKind::Chinese),
    ("dangi", AnyCalendarKind::Dangi),
    ("julian", AnyCalendarKind::Julian),
    ("coptic", AnyCalendarKind::Coptic),
    ("ethiopic", AnyCalendarKind::Ethiopian),
    ("persian", AnyCalendarKind::Persian),
    ("indian", AnyCalendarKind::Indian),
    ("buddhist", AnyCalendarKind::Buddhist),
    ("japanese", AnyCalendarKind::Japanese),
    ("roc", AnyCalendarKind::Roc),
];

static SYSTEMS: LazyLock<Vec<IcuSystem>> = LazyLock::new(|| {
    TABLE
        .iter()
        .map(|&(name, kind)| IcuSystem {
            name,
            calendar: AnyCalendar::new(kind),
        })
        .collect()
});

/// The system of that keyword, if the registry has it.
pub(crate) fn find(keyword: &str) -> Option<&'static dyn System> {
    SYSTEMS
        .iter()
        .find(|s| s.name == keyword)
        .map(|s| s as &dyn System)
}

/// Every system, in table order.
pub(crate) fn all() -> impl Iterator<Item = &'static dyn System> {
    SYSTEMS.iter().map(|s| s as &dyn System)
}

/// A system counted by one ICU4X calendar.
struct IcuSystem {
    name: &'static str,
    calendar: AnyCalendar,
}

impl IcuSystem {
    /// The ICU4X day in this system's own calendar, or why there is none.
    fn icu_day(
        &self,
        fields: Fields,
    ) -> Result<IcuDate<Ref<'_, AnyCalendar>>, Coded<CalendarCode>> {
        if !YEARS.contains(&fields.year()) {
            return Err(CalendarCode::OutOfRange
                .failure()
                .with_text("system", self.name));
        }
        let month = if fields.month().is_leap() {
            Month::leap(fields.month().number())
        } else {
            Month::new(fields.month().number())
        };
        IcuDate::try_new(
            YearInput::Extended(fields.year()),
            month,
            fields.day(),
            Ref(&self.calendar),
        )
        .map_err(|_| {
            CalendarCode::NoSuchDate
                .failure()
                .with_text("system", self.name)
        })
    }
}

impl System for IcuSystem {
    fn name(&self) -> &'static str {
        self.name
    }

    fn week(&self) -> Week {
        // All shipped systems count a continuous seven-day week over the Gregorian days; the epoch day (a Monday) is index 0.
        Week::shipped(7, 0)
    }

    fn fields_of(&self, day: Date) -> Result<Fields, Coded<CalendarCode>> {
        let out_of_range = || {
            CalendarCode::OutOfRange
                .failure()
                .with_text("system", self.name)
        };
        let iso =
            IcuDate::try_new_iso(day.year(), day.month(), day.day()).map_err(|_| out_of_range())?;
        let here = iso.to_calendar(Ref(&self.calendar));
        if !YEARS.contains(&here.year().extended_year()) {
            return Err(out_of_range());
        }
        let month = SystemMonth::checked(here.month().number(), here.month().to_input().is_leap())?;
        Ok(Fields::new(
            here.year().extended_year(),
            month,
            here.day_of_month().0,
        ))
    }

    fn day_of(&self, fields: Fields) -> Result<Date, Coded<CalendarCode>> {
        let iso = self.icu_day(fields)?.to_calendar(Iso);
        let text = format!(
            "{:04}-{:02}-{:02}",
            iso.year().extended_year(),
            iso.month().ordinal,
            iso.day_of_month().0
        );
        let date = Date::parse(&text).map_err(|_| {
            CalendarCode::OutOfRange
                .failure()
                .with_text("system", self.name)
        })?;
        // The day must come back as the same numbers: ICU4X may clamp, a checked day never does.
        if self.fields_of(date)? == fields {
            Ok(date)
        } else {
            Err(CalendarCode::NoSuchDate
                .failure()
                .with_text("system", self.name))
        }
    }
}
