//! The span of time a "day" is asked for.
//!
//! Pattern: Value object – a start and an end instant. This crate does no time-zone arithmetic: a caller that wants
//! a LOCAL day takes the instant of local midnight and of the NEXT local midnight from its zone object (a day with
//! a clock change is 23 or 25 hours) and gives both here.

use fs_kernel_types::coded::Coded;
use fs_kernel_types::{BasicValue, Date, Utc};

use crate::SunCode;

const HOUR_MS: i64 = 3_600_000;

/// How long a window may be: named data, with a default that fits every local day (23 and 25 hours included) and
/// refuses what is no day. A caller with other needs passes its own bounds to [`SunWindow::between_within`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WindowBounds {
    /// Shortest allowed length in whole hours.
    pub min_hours: u32,
    /// Longest allowed length in whole hours.
    pub max_hours: u32,
}

/// The default bounds: 20 to 26 hours.
pub const DEFAULT_WINDOW_BOUNDS: WindowBounds = WindowBounds {
    min_hours: 20,
    max_hours: 26,
};

impl Default for WindowBounds {
    fn default() -> Self {
        DEFAULT_WINDOW_BOUNDS
    }
}

/// A day's span of time, from an instant to a later one (UTC).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SunWindow {
    start: Utc,
    end: Utc,
}

impl SunWindow {
    /// A window from `start` (included) to `end` (not included), within [`DEFAULT_WINDOW_BOUNDS`].
    ///
    /// # Errors
    /// [`SunCode::WindowLength`] when its length is outside the bounds.
    pub fn between(start: Utc, end: Utc) -> Result<Self, Coded<SunCode>> {
        Self::between_within(start, end, &DEFAULT_WINDOW_BOUNDS)
    }

    /// A window from `start` to `end` within the given bounds.
    ///
    /// # Errors
    /// [`SunCode::WindowLength`] when its length is outside the bounds.
    pub fn between_within(
        start: Utc,
        end: Utc,
        bounds: &WindowBounds,
    ) -> Result<Self, Coded<SunCode>> {
        let length = end.millis().saturating_sub(start.millis());
        let shortest = i64::from(bounds.min_hours) * HOUR_MS;
        let longest = i64::from(bounds.max_hours) * HOUR_MS;
        if length < shortest || length > longest {
            return Err(SunCode::WindowLength.failure());
        }
        Ok(Self { start, end })
    }

    /// The UTC calendar day of `date`: from 00:00:00Z to the next 00:00:00Z (24 hours).
    #[must_use]
    pub fn utc_day(date: &Date) -> Self {
        let days = Date::parse("1970-01-01").map_or(0, |epoch| epoch.days_until(date));
        let start = days.saturating_mul(24 * HOUR_MS);
        Self {
            start: Utc::from_millis(start),
            end: Utc::from_millis(start.saturating_add(24 * HOUR_MS)),
        }
    }

    /// The first instant of the window (included).
    #[must_use]
    pub fn start(&self) -> Utc {
        self.start
    }

    /// The end of the window (not included).
    #[must_use]
    pub fn end(&self) -> Utc {
        self.end
    }
}
