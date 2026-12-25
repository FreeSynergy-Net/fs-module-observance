//! Converts a day between calendar systems and computes the movable date of Easter.
//!
//! Pattern: Adapter – a thin hull around `icu_calendar` (the calendars, in the registry) and `computus` (Easter);
//! no type of the two foreign crates is in a public signature. The date is the shared `fs_kernel_types::Date`.
//!
//! * [`CalendarSystem`] is a checked name (BCP 47 `-u-ca-` keyword), resolved by the one registry to an object
//!   behind the trait [`System`].
//! * [`SystemDate`] is a day that exists in its system; `from_gregorian` and `to_gregorian` convert both ways.
//! * [`Computus`] with [`Western`] and [`Orthodox`] gives Easter Sunday of a year.
//!
//! * [`Week`] is the week of a system (length, offset, rule) and [`WeekPreference`] the person's first day and weekend;
//!   `System::weekday`, `System::months_of` and `System::month_shape` give the weekday of a day, the ordered months of a
//!   year and the shape (first weekday, days) of one month.
//!
//! Not here: holidays, regions, people, anniversaries, times of day, time zones. A system's year and month are the
//! system's own numbers; this crate does no calendar arithmetic of its own.

mod code;
mod computus;
mod date;
mod fields;
pub mod kit;
mod registry;
mod system;
mod week;

pub use code::CalendarCode;
pub use computus::{Computus, Orthodox, Western};
pub use date::SystemDate;
pub use fields::{Fields, SystemMonth};
pub use system::{CalendarSystem, System};
pub use week::{MonthShape, Week, WeekPreference, WeekRule};
