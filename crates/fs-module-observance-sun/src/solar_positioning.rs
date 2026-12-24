//! The one [`SunSource`]: NREL's Solar Position Algorithm through the crate `solar-positioning`.
//!
//! Pattern: Adapter – a thin hull around `solar_positioning::SolarEvents` (SPA, ±0.0003° in position, years
//! -2000..6000). No type of that crate is in a public signature.
//!
//! Floats live ONLY here (Julian dates, degrees, the search); everything that leaves is `Utc` to the second,
//! `Measure` in degrees or a [`SunEvent`].
//!
//! Exactness: the crate refines each crossing to 100 ms; the Julian date has about 0.04 ms of resolution; the result
//! is rounded to the NEAREST whole second (at most 0.5 s). Numerically the answer is thus within 0.6 s of what the
//! model says. The model itself adds the position error of ±0.0003°, a fraction of a second where the sun crosses
//! the horizon steeply and more towards the poles, where it crosses shallowly. Standard refraction is assumed; real
//! air differs by minutes at the horizon, so no one should read these times closer than a minute.

use fs_kernel_types::coded::Coded;
use fs_kernel_types::{Decimal, Utc};
use solar_positioning::events::Events;
use solar_positioning::{Error, Horizon as Elevation, Location, SolarEvents, delta_t};

use crate::{Horizon, SunCode, SunEvent, SunQuery, SunSource, SunTimes, Twilight};

const UNIX_EPOCH_JD: f64 = 2_440_587.5;
const MS_PER_DAY: f64 = 86_400_000.0;
const SECONDS_PER_DAY: f64 = 86_400.0;
/// The transit search runs a minute past 24 h: the solar day is up to 30 s longer than 24 h, so a transit near the
/// end of the window is still found.
const TRANSIT_SLACK_DAYS: f64 = 60.0 / SECONDS_PER_DAY;
const RISE_SET: &str = "sun-rise-set";

/// SPA through `solar-positioning`.
#[derive(Clone, Copy, Debug, Default)]
pub struct SolarPositioning;

impl SunSource for SolarPositioning {
    fn times(&self, query: &SunQuery) -> Result<SunTimes, Coded<SunCode>> {
        let start = julian(query.window.start());
        let end = julian(query.window.end());
        let place = Location {
            latitude: query.point.lat(),
            longitude: query.point.lon(),
        };
        let delta = delta_for(query)?;
        let calculator = SolarEvents::new();

        let rise_set =
            Horizon::well_known(RISE_SET).ok_or_else(|| SunCode::Calculation.failure())?;
        let day = calculator
            .for_interval_from_julian(start, end, place, delta, elevation(&rise_set))
            .map_err(|e| failed(&e))?;
        let noon = calculator
            .next_transit_from_julian(start, end + TRANSIT_SLACK_DAYS, place.longitude, delta)
            .map_err(|e| failed(&e))?;

        let mut twilights = Vec::with_capacity(query.horizons.len());
        for horizon in &query.horizons {
            let events = calculator
                .for_interval_from_julian(start, end, place, delta, elevation(horizon))
                .map_err(|e| failed(&e))?;
            twilights.push(Twilight {
                horizon: horizon.clone(),
                dawn: first(&events, &events.rises),
                dusk: first(&events, &events.sets),
            });
        }
        Ok(SunTimes::new(
            query.window,
            first(&day, &day.rises),
            first(&day, &day.sets),
            noon.map_or(SunEvent::Never, |jd| SunEvent::At(instant(jd))),
            twilights,
        ))
    }
}

/// The first crossing of a list, or the reason there is none: above all window = `Always`, else `Never`.
fn first(events: &Events<f64>, crossings: &[f64]) -> SunEvent {
    match crossings.first() {
        Some(jd) => SunEvent::At(instant(*jd)),
        None if events.always_above() => SunEvent::Always,
        None => SunEvent::Never,
    }
}

/// The elevation of the horizon as the crate's custom angle (degrees from the `Measure`).
fn elevation(horizon: &Horizon) -> Elevation {
    let angle = &horizon.angle().value;
    Elevation::Custom(decimal_to_f64(angle))
}

fn decimal_to_f64(value: &Decimal) -> f64 {
    #[allow(clippy::cast_precision_loss)] // a horizon angle has a handful of digits
    let mantissa = value.mantissa() as f64;
    mantissa / 10f64.powi(i32::from(value.scale()))
}

/// Delta T (TT minus UT) for the month of the window start, held constant for the day.
fn delta_for(query: &SunQuery) -> Result<f64, Coded<SunCode>> {
    let (year, month) = year_month(query.window.start());
    delta_t::estimate_from_date(year, month).map_err(|_| SunCode::OutsideModel.failure())
}

/// Calendar year and month of an instant (proleptic Gregorian, civil-from-days of H. Hinnant).
fn year_month(at: Utc) -> (i32, u32) {
    let days = at.millis().div_euclid(86_400_000);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    (
        i32::try_from(year).unwrap_or(i32::MAX),
        u32::try_from(month).unwrap_or(1),
    )
}

#[allow(clippy::cast_precision_loss)] // milliseconds of a year 0..9999 are far below 2^53
fn julian(at: Utc) -> f64 {
    UNIX_EPOCH_JD + at.millis() as f64 / MS_PER_DAY
}

/// A Julian date as an instant, rounded to the nearest whole second.
#[allow(clippy::cast_possible_truncation)] // the rounded seconds of years 0..9999 fit an i64
fn instant(jd: f64) -> Utc {
    let seconds = ((jd - UNIX_EPOCH_JD) * SECONDS_PER_DAY).round() as i64;
    Utc::from_millis(seconds.saturating_mul(1_000))
}

fn failed(error: &Error) -> Coded<SunCode> {
    SunCode::Calculation
        .failure()
        .with_text("detail", error.to_string())
}
