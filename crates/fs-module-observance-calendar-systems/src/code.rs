//! Why a calendar request is refused, as codes (ADR 0057).
//!
//! Pattern: Value object – the catalog of this crate behind the shared `ErrorCode` of `fs-kernel-types`; a failure is a
//! `Coded<CalendarCode>`, and the program words it under `calendar-error-<name>`.

use fs_kernel_types::coded::{Coded, ErrorCode};

/// What is wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CalendarCode {
    /// The name is not a calendar system of the registry.
    UnknownSystem,
    /// A month number outside 1 to 13.
    MonthNumber,
    /// The day does not exist in that system (day 0, a day past the month's end, a leap month in a common year).
    NoSuchDate,
    /// The day exists but lies outside the years 0000 to 9999 of the shared date type.
    OutOfRange,
    /// The year is outside 1583 to 9999, the years the computus is defined for.
    EasterYear,
    /// A week rule that the registry does not know (only `continuous` and `month-bound` exist).
    WeekRule,
    /// A weekday index at or past the length of the week.
    WeekIndex,
}

impl ErrorCode for CalendarCode {
    const PREFIX: &'static str = "calendar-error-";

    const ALL: &'static [Self] = &[
        Self::UnknownSystem,
        Self::MonthNumber,
        Self::NoSuchDate,
        Self::OutOfRange,
        Self::EasterYear,
        Self::WeekRule,
        Self::WeekIndex,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::UnknownSystem => "unknown-system",
            Self::MonthNumber => "month-number",
            Self::NoSuchDate => "no-such-date",
            Self::OutOfRange => "out-of-range",
            Self::EasterYear => "easter-year",
            Self::WeekRule => "week-rule",
            Self::WeekIndex => "week-index",
        }
    }
}

impl CalendarCode {
    /// This code as a failure without parameters.
    pub(crate) fn failure(self) -> Coded<Self> {
        Coded::new(self)
    }
}
