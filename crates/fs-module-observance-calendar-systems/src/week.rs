//! The week of a calendar system, the person's first day and weekend, and the shape of one month.
//!
//! Pattern: Value object – the week RULE of a system (data of its registry row) is kept apart from the PERSON's
//! preference (first day, weekend); both are checked when made, never wrapped afterwards.

use fs_kernel_types::coded::Coded;
use fs_kernel_types::{BasicValue, Date};

use crate::{CalendarCode, SystemMonth};

/// The day every weekday index is counted from: 2001-01-01, a Monday, is index 0 plus the system's offset.
const EPOCH: &str = "2001-01-01";

/// How a system's weeks run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeekRule {
    /// The weeks run on over the Gregorian days without a break (every shipped system).
    Continuous,
    /// The week restarts with each month (some historical systems); not shipped, but a row may declare it.
    MonthBound,
}

impl WeekRule {
    /// The rule of that registry word.
    ///
    /// # Errors
    /// [`CalendarCode::WeekRule`] for every word but `continuous` and `month-bound`; a rule is never guessed.
    pub fn parse(word: &str) -> Result<Self, Coded<CalendarCode>> {
        match word {
            "continuous" => Ok(Self::Continuous),
            "month-bound" => Ok(Self::MonthBound),
            other => Err(CalendarCode::WeekRule.failure().with_text("rule", other)),
        }
    }
}

/// The week of a system: its length, the index of the epoch day, and the rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Week {
    length: u8,
    offset: u8,
    rule: WeekRule,
}

impl Week {
    /// A continuous week of the registry (`length` days, the epoch day has index `offset`).
    pub(crate) fn shipped(length: u8, offset: u8) -> Self {
        Self {
            length,
            offset,
            rule: WeekRule::Continuous,
        }
    }

    /// Days per week.
    #[must_use]
    pub fn length(&self) -> u8 {
        self.length
    }

    /// The rule of this week.
    #[must_use]
    pub fn rule(&self) -> WeekRule {
        self.rule
    }

    /// The weekday index of a day: `(days since the epoch + offset)` modulo the length, with the day count signed so
    /// that days before the epoch are right too.
    ///
    /// # Panics
    /// Never: the epoch is a fixed valid date and the index is below the week length.
    #[must_use]
    pub fn weekday_of(&self, day: Date) -> u8 {
        let epoch = Date::parse(EPOCH).expect("fixed date");
        let days = epoch.days_until(&day) + i64::from(self.offset);
        u8::try_from(days.rem_euclid(i64::from(self.length))).expect("below the week length")
    }
}

/// The person's first day of the week and weekend, checked against the week of one system.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WeekPreference {
    first_day: u8,
    weekend: Vec<u8>,
}

impl WeekPreference {
    /// A preference for `week`.
    ///
    /// # Errors
    /// [`CalendarCode::WeekIndex`] if the first day or any weekend index is not below the week length.
    pub fn new(week: &Week, first_day: u8, weekend: &[u8]) -> Result<Self, Coded<CalendarCode>> {
        let bad = |index: u8| {
            CalendarCode::WeekIndex
                .failure()
                .with_text("index", index.to_string())
        };
        if first_day >= week.length() {
            return Err(bad(first_day));
        }
        if let Some(&index) = weekend.iter().find(|&&i| i >= week.length()) {
            return Err(bad(index));
        }
        Ok(Self {
            first_day,
            weekend: weekend.to_vec(),
        })
    }

    /// The index the week starts on.
    #[must_use]
    pub fn first_day(&self) -> u8 {
        self.first_day
    }

    /// The weekend indices.
    #[must_use]
    pub fn weekend(&self) -> &[u8] {
        &self.weekend
    }
}

/// One month as the grid needs it: the weekday of day 1 and the number of days.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MonthShape {
    month: SystemMonth,
    first_weekday: u8,
    days: u8,
}

impl MonthShape {
    pub(crate) fn new(month: SystemMonth, first_weekday: u8, days: u8) -> Self {
        Self {
            month,
            first_weekday,
            days,
        }
    }

    /// The month (number and leap flag).
    #[must_use]
    pub fn month(&self) -> SystemMonth {
        self.month
    }

    /// The weekday index of day 1.
    #[must_use]
    pub fn first_weekday(&self) -> u8 {
        self.first_weekday
    }

    /// The days of the month.
    #[must_use]
    pub fn days(&self) -> u8 {
        self.days
    }

    /// The rows of the grid for a person's first day: `ceil((((first_weekday - first_day) rem_euclid length) + days) / length)`.
    ///
    /// # Panics
    /// Never: a month has at most 31 days, so the count is a few rows.
    #[must_use]
    pub fn rows(&self, week: &Week, preference: &WeekPreference) -> u8 {
        let length = i16::from(week.length());
        let lead =
            (i16::from(self.first_weekday) - i16::from(preference.first_day())).rem_euclid(length);
        u8::try_from((lead + i16::from(self.days) + length - 1) / length).expect("a few rows")
    }
}
