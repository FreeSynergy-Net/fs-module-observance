//! Days with a clock change (23 and 25 hours) and a refused window length.
//! Values: US Naval Observatory AA API 4.0.1 (read 15.12.2026), see `tests/published_values.rs` for the method.

mod support;

use fs_kernel_types::GeoPoint;
use fs_module_observance_sun::{
    SolarPositioning, SunCode, SunEvent, SunQuery, SunSource, SunTimes, SunWindow, WindowBounds,
};
use support::*;

fn between(start: &str, end: &str) -> Result<SunWindow, fs_kernel_types::coded::Coded<SunCode>> {
    SunWindow::between(utc(start), utc(end))
}

fn london(window: SunWindow) -> SunTimes {
    let point = GeoPoint::from_lat_lon(51.5072, -0.1276).unwrap();
    SolarPositioning
        .times(&SunQuery::new(point, window))
        .expect("an answer")
}

// USNO, London (51.5072 N, 0.1276 W), 2026-10-25, tz 0 (UTC): Begin Civil Twilight 06:07, Rise 06:42,
// Upper Transit 11:45, Set 16:47, End Civil Twilight 17:21. The clocks go back that night: the local day is 25 h,
// from 2026-10-24T23:00Z to 2026-10-26T00:00Z (local midnights of BST and GMT).
#[test]
fn a_25_hour_day() {
    let window = between("2026-10-24T23:00:00Z", "2026-10-26T00:00:00Z").unwrap();
    let t = london(window);
    assert!(matches(
        &t,
        &Published {
            civil_begin: "2026-10-25T06:07:00Z",
            rise: "2026-10-25T06:42:00Z",
            noon: "2026-10-25T11:45:00Z",
            set: "2026-10-25T16:47:00Z",
            civil_end: "2026-10-25T17:21:00Z",
        }
    ));
}

// USNO, London, 2026-03-29, tz 0 (UTC): Begin Civil Twilight 05:09, Rise 05:43, Upper Transit 12:05, Set 18:29,
// End Civil Twilight 19:02. The clocks go forward: a 23 h day. The window here is cut so that it ENDS six minutes
// after the sunset (18:35Z): the event near the edge must still be found, and the dusk after the edge must not.
#[test]
fn a_23_hour_day_with_the_sunset_at_its_edge() {
    let window = between("2026-03-28T19:35:00Z", "2026-03-29T18:35:00Z").unwrap();
    let t = london(window);
    assert!(near(t.sunrise(), "2026-03-29T05:43:00Z"));
    assert!(near(t.solar_noon(), "2026-03-29T12:05:00Z"));
    assert!(near(t.sunset(), "2026-03-29T18:29:00Z"));
    // Civil dusk (19:02Z) lies after the edge: not in this window.
    let (_, dusk) = civil(&t);
    assert_eq!(dusk, SunEvent::Never);
}

#[test]
fn a_length_outside_the_bounds_is_refused() {
    let refused = |end: &str| between("2026-03-29T00:00:00Z", end).unwrap_err().code();
    assert_eq!(refused("2026-03-29T19:59:00Z"), SunCode::WindowLength);
    assert_eq!(refused("2026-03-30T02:01:00Z"), SunCode::WindowLength);
    assert_eq!(refused("2026-03-28T00:00:00Z"), SunCode::WindowLength);
    // The bounds are the edges: 20 h and 26 h are allowed.
    assert!(between("2026-03-29T00:00:00Z", "2026-03-29T20:00:00Z").is_ok());
    assert!(between("2026-03-29T00:00:00Z", "2026-03-30T02:00:00Z").is_ok());
    // Other bounds are data.
    let wide = WindowBounds {
        min_hours: 1,
        max_hours: 48,
    };
    assert!(
        SunWindow::between_within(
            utc("2026-03-29T00:00:00Z"),
            utc("2026-03-29T05:00:00Z"),
            &wide
        )
        .is_ok()
    );
}
