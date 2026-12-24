# Changelog

## 0.0.1 (not released)

- Workspace born (AI-written, Claude Sonnet 5.5, c4): `fs-module-observance-sun` (moved from fs-lib-sun@631aca3e, crate `fs-sun`) and `fs-module-observance-calendar-systems` (moved from fs-lib-calendar-systems@87105e85, crate `fs-calendar-systems`) now live here; renamed with the family prefix (crate-names gate), code and tests unchanged. Nothing was published and no consumer existed, so no other repo moves. The old repos fs-lib-sun and fs-lib-calendar-systems are outdated; their open cards are in CHECKLIST.md.

### fs-module-observance-sun (carried over)

- Changed (breaking; AI-written, Claude Sonnet 5.5, c8; C10 MSRV order): `rust-version` is 1.95, the minimum of the 0.8.6 kernel crates this crate depends on (it said 1.89, which a build on 1.89 could not meet anyway).
- `fs-module-observance-sun`: sunrise, sunset, solar noon, dawn and dusk for a `GeoPoint` and a 24-hour window, with polar day and night as
  `SunEvent::Always` / `SunEvent::Never`. Trait `SunSource`, one implementation `SolarPositioning` (SPA through
  `solar-positioning` 0.8.0, pinned). Horizons are named angles (`Measure` in degrees); the four well-known ones are one table.

### fs-module-observance-calendar-systems (carried over)

- Changed (breaking; AI-written, Claude Sonnet 5.5, c8; C10 MSRV order): `rust-version` is 1.95, the minimum of the 0.8.6 kernel crates this crate depends on (it said 1.89, which a build on 1.89 could not meet anyway).
- `fs-module-observance-calendar-systems`: `CalendarSystem` (15 systems by BCP 47 keyword, one registry over ICU4X), `SystemDate`
  (checked day, converts to and from the shared `Date`), `Computus` with `Western` and `Orthodox` Easter over the
  `computus` crate; conformance rows in `kit`; failures are `Coded<CalendarCode>`.

