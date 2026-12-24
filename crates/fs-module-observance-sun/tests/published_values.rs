//! The adapter against PUBLISHED values: US Naval Observatory, Astronomical Applications Department, "Complete Sun
//! and Moon Data for One Day" (`https://aa.usno.navy.mil/api/rstt/oneday?date=<date>&coords=<lat,lon>&tz=<offset>`,
//! API 4.0.1, read 15.12.2026). The USNO gives minutes in local standard time with the offset `tz` we asked for; we
//! turn the local minutes into UTC here. A minute value is cut or rounded to the minute, so the tolerance is 60 s.
//! The USNO uses the same conventions as the crate: rise/set at -50', civil twilight at -6°.
//!
//! The local day is passed as `SunWindow::between(local midnight, next local midnight)`: the lib itself does no zone
//! math. The last rows are days with a clock change (23 and 25 hours) and a refused length.

mod support;

use fs_module_observance_sun::SunEvent;
use support::*;

#[test]
fn greenwich_at_the_equinox() {
    assert!(matches(&greenwich(), &GREENWICH));
}

#[test]
fn sydney_in_the_southern_spring() {
    assert!(matches(&sydney(), &SYDNEY));
}

#[test]
fn suva_near_the_date_line() {
    assert!(matches(&suva(), &SUVA));
}

#[test]
fn anadyr_across_the_date_line_in_winter() {
    assert!(matches(&anadyr(), &ANADYR));
}

#[test]
fn instants_are_whole_seconds() {
    for t in [greenwich(), sydney(), suva(), anadyr()] {
        for event in [t.sunrise(), t.sunset(), t.solar_noon()] {
            let SunEvent::At(at) = event else {
                panic!("no polar place here")
            };
            assert_eq!(at.millis() % 1_000, 0);
        }
    }
}
