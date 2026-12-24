//! The question and the answer: [`SunQuery`], [`SunEvent`], [`Twilight`], [`SunTimes`].
//!
//! Pattern: Value object – plain data, built by a [`crate::SunSource`]; polar day and night are answers
//! ([`SunEvent::Always`], [`SunEvent::Never`]), never an error and never a made-up time.

use fs_kernel_types::{GeoPoint, Utc};

use crate::{Horizon, HorizonName, SunWindow};

/// One event of the day.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SunEvent {
    /// It happens at this instant (UTC, to the whole second).
    At(Utc),
    /// It does not happen in the window, and the sun is not above the horizon the whole window: polar night for
    /// this horizon (or the rare day with only one of rise and set).
    Never,
    /// The sun crosses the horizon not at all and is above it the whole window: polar day (midnight sun) for this
    /// horizon. A rise and a set both answer `Always` then.
    Always,
}

/// Dawn and dusk at one horizon: the rise and the set of the sun's centre at that angle below the horizon.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Twilight {
    /// The horizon these two belong to.
    pub horizon: Horizon,
    /// The morning crossing.
    pub dawn: SunEvent,
    /// The evening crossing.
    pub dusk: SunEvent,
}

/// What is asked: a point, a window of one day, and the horizons for dawn and dusk.
#[derive(Clone, Debug, PartialEq)]
pub struct SunQuery {
    /// The place. Its height is not used (events are at sea level).
    pub point: GeoPoint,
    /// The day.
    pub window: SunWindow,
    /// The horizons to give dawn and dusk for; sunrise, sunset and noon are always given.
    pub horizons: Vec<Horizon>,
}

impl SunQuery {
    /// Sunrise, sunset, noon and the three twilights (`civil`, `nautical`, `astronomical`).
    #[must_use]
    pub fn new(point: GeoPoint, window: SunWindow) -> Self {
        let horizons = ["civil", "nautical", "astronomical"]
            .into_iter()
            .filter_map(Horizon::well_known)
            .collect();
        Self {
            point,
            window,
            horizons,
        }
    }
}

/// The sun's day at a place: all instants are UTC, to the whole second.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SunTimes {
    window: SunWindow,
    sunrise: SunEvent,
    sunset: SunEvent,
    solar_noon: SunEvent,
    twilights: Vec<Twilight>,
}

impl SunTimes {
    /// Assemble an answer (what every [`crate::SunSource`] does).
    #[must_use]
    pub fn new(
        window: SunWindow,
        sunrise: SunEvent,
        sunset: SunEvent,
        solar_noon: SunEvent,
        twilights: Vec<Twilight>,
    ) -> Self {
        Self {
            window,
            sunrise,
            sunset,
            solar_noon,
            twilights,
        }
    }

    /// The window this answers.
    #[must_use]
    pub fn window(&self) -> SunWindow {
        self.window
    }

    /// The first sunrise in the window (upper limb at the horizon, conventional refraction).
    #[must_use]
    pub fn sunrise(&self) -> SunEvent {
        self.sunrise
    }

    /// The first sunset in the window.
    #[must_use]
    pub fn sunset(&self) -> SunEvent {
        self.sunset
    }

    /// The first upper transit of the sun in the window; the sun is due south or north then (solar noon).
    #[must_use]
    pub fn solar_noon(&self) -> SunEvent {
        self.solar_noon
    }

    /// Dawn and dusk for a horizon of the query, by its name.
    #[must_use]
    pub fn twilight(&self, horizon: &HorizonName) -> Option<&Twilight> {
        self.twilights.iter().find(|t| t.horizon.name() == horizon)
    }

    /// All twilights, in the order of the query.
    #[must_use]
    pub fn twilights(&self) -> &[Twilight] {
        &self.twilights
    }
}
