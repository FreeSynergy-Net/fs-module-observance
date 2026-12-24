//! Shared helpers of the published-value tests (not a test file itself).

#![allow(dead_code)]

use fs_kernel_types::{GeoPoint, Utc};
use fs_module_observance_sun::{
    HorizonName, SolarPositioning, SunEvent, SunQuery, SunSource, SunTimes, SunWindow,
};

pub const TOLERANCE_MS: i64 = 60_000;

pub fn utc(text: &str) -> Utc {
    Utc::parse(text).expect("a valid instant")
}

pub fn day(start: &str) -> SunWindow {
    let start = utc(start);
    SunWindow::between(start, Utc::from_millis(start.millis() + 24 * 3_600_000)).unwrap()
}

pub fn times(lat: f64, lon: f64, window_start: &str) -> SunTimes {
    let point = GeoPoint::from_lat_lon(lat, lon).expect("a point");
    let query = SunQuery::new(point, day(window_start));
    SolarPositioning.times(&query).expect("an answer")
}

pub fn near(event: SunEvent, expected: &str) -> bool {
    match event {
        SunEvent::At(at) => (at.millis() - utc(expected).millis()).abs() <= TOLERANCE_MS,
        _ => false,
    }
}

pub fn civil(times: &SunTimes) -> (SunEvent, SunEvent) {
    let name = HorizonName::new("civil").expect("a name");
    let twilight = times.twilight(&name).expect("civil was asked for");
    (twilight.dawn, twilight.dusk)
}

/// What the USNO publishes for one place and day, as UTC instants.
pub struct Published {
    pub civil_begin: &'static str,
    pub rise: &'static str,
    pub noon: &'static str,
    pub set: &'static str,
    pub civil_end: &'static str,
}

/// True when every published value is met; the mutant tests below feed it wrong answers.
pub fn matches(times: &SunTimes, published: &Published) -> bool {
    let (dawn, dusk) = civil(times);
    near(dawn, published.civil_begin)
        && near(times.sunrise(), published.rise)
        && near(times.solar_noon(), published.noon)
        && near(times.sunset(), published.set)
        && near(dusk, published.civil_end)
}

// USNO, Greenwich (51.4769 N, 0.0005 W), 2026-03-20, tz 0: Begin Civil Twilight 05:30, Rise 06:03,
// Upper Transit 12:07, Set 18:13, End Civil Twilight 18:46.
pub const GREENWICH: Published = Published {
    civil_begin: "2026-03-20T05:30:00Z",
    rise: "2026-03-20T06:03:00Z",
    noon: "2026-03-20T12:07:00Z",
    set: "2026-03-20T18:13:00Z",
    civil_end: "2026-03-20T18:46:00Z",
};

// USNO, Sydney (33.8688 S, 151.2093 E), 2026-09-23, tz +10: 05:19, Rise 05:44, Transit 11:48, Set 17:52, 18:17 local.
pub const SYDNEY: Published = Published {
    civil_begin: "2026-09-22T19:19:00Z",
    rise: "2026-09-22T19:44:00Z",
    noon: "2026-09-23T01:48:00Z",
    set: "2026-09-23T07:52:00Z",
    civil_end: "2026-09-23T08:17:00Z",
};

// USNO, Suva (18.1416 S, 178.4419 E, near the 180 meridian), 2026-06-21, tz +12: 06:13, Rise 06:37,
// Transit 12:08, Set 17:39, 18:03 local. The local day begins on the previous UTC day: the date-line case.
pub const SUVA: Published = Published {
    civil_begin: "2026-06-20T18:13:00Z",
    rise: "2026-06-20T18:37:00Z",
    noon: "2026-06-21T00:08:00Z",
    set: "2026-06-21T05:39:00Z",
    civil_end: "2026-06-21T06:03:00Z",
};

// USNO, Anadyr area (64.7337 N, 177.5155 E), 2026-12-21, tz +12: 08:50, Rise 10:15, Transit 12:08, Set 14:01,
// 15:25 local. A short polar-edge day on the far side of the date line.
pub const ANADYR: Published = Published {
    civil_begin: "2026-12-20T20:50:00Z",
    rise: "2026-12-20T22:15:00Z",
    noon: "2026-12-21T00:08:00Z",
    set: "2026-12-21T02:01:00Z",
    civil_end: "2026-12-21T03:25:00Z",
};

pub fn greenwich() -> SunTimes {
    times(51.4769, -0.0005, "2026-03-20T00:00:00Z")
}
pub fn sydney() -> SunTimes {
    times(-33.8688, 151.2093, "2026-09-22T14:00:00Z")
}
pub fn suva() -> SunTimes {
    times(-18.1416, 178.4419, "2026-06-20T12:00:00Z")
}
pub fn anadyr() -> SunTimes {
    times(64.7337, 177.5155, "2026-12-20T12:00:00Z")
}
