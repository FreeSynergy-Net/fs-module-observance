//! Sun times for a place and a day: sunrise, sunset, solar noon, dawn and dusk at named horizons.
//!
//! Pattern: Adapter – a thin hull around the SPA crate `solar-positioning` behind the trait [`SunSource`]
//! (Strategy), so the crate behind it can be swapped; no type of a foreign crate is in a public signature.
//!
//! The place is `fs_kernel_types::GeoPoint` (no second point type). The day is a [`SunWindow`], from an instant to a later one (23 to 25 hours on a clock-change day; the length bound is data):
//! this crate answers in UTC and does NO time-zone arithmetic; a caller that wants a local day gives the instants of
//! local midnight and the next local midnight. Angles are `Measure` in UCUM `deg`; instants are `Utc` to the whole second.
//!
//! Polar day and night are answers: a [`SunEvent`] is `At`, `Never` or `Always`, never an error and never a guessed
//! time. Floats exist ONLY inside the adapter ([`SolarPositioning`], where the rounding and its error bound are
//! stated); no public signature has one.
//!
//! Not here: prayer-time methods (a later step), time zones, holidays, the moon, solar position at an instant.

mod code;
mod horizon;
mod solar_positioning;
mod source;
mod times;
mod window;

pub use code::SunCode;
pub use horizon::{Horizon, HorizonName, WELL_KNOWN};
pub use solar_positioning::SolarPositioning;
pub use source::SunSource;
pub use times::{SunEvent, SunQuery, SunTimes, Twilight};
pub use window::{DEFAULT_WINDOW_BOUNDS, SunWindow, WindowBounds};
