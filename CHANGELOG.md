# Changelog

## 0.0.1 (not released)

- Workspace born (AI-written, Claude Sonnet 5.5, c4): `fs-module-observance-sun` (moved from fs-lib-sun@631aca3e, crate `fs-sun`) and `fs-module-observance-calendar-systems` (moved from fs-lib-calendar-systems@87105e85, crate `fs-calendar-systems`) now live here; renamed with the family prefix (crate-names gate), code and tests unchanged. Nothing was published and no consumer existed, so no other repo moves. The old repos fs-lib-sun and fs-lib-calendar-systems are outdated; their open cards are in CHECKLIST.md.

### fs-module-observance-sun (carried over)

- Changed (AI-written, Claude Sonnet 5.5, c8; C10 MSRV order; nothing was released, so this breaks nobody): `rust-version` is 1.95, the project floor (it said 1.89). The dependency is fs-kernel-types 0.2.5.
- `fs-module-observance-sun`: sunrise, sunset, solar noon, dawn and dusk for a `GeoPoint` and a 24-hour window, with polar day and night as
  `SunEvent::Always` / `SunEvent::Never`. Trait `SunSource`, one implementation `SolarPositioning` (SPA through
  `solar-positioning` 0.8.0, pinned). Horizons are named angles (`Measure` in degrees); the four well-known ones are one table.

### fs-module-observance-calendar-systems (carried over)

- Added (AI-written, Claude Sonnet 5.5): the week of a system and the shape of a month. `Week` (length, offset, `WeekRule`: `continuous` or `month-bound`, an unknown word is refused with `CalendarCode::WeekRule`), `WeekPreference` (the person's first day and weekend, checked below the week length, `CalendarCode::WeekIndex`), `MonthShape` (weekday of day 1, days, `rows` of the grid), and on the trait `System`: `week`, `weekday`, `months_of` (ordered `SystemMonth` of a year, leap months included) and `month_shape`. Weekday indices use one signed day count and `rem_euclid`; every shipped system is a continuous 7-day week with Monday as index 0. Two new codes, so `CalendarCode` grows (non-exhaustive). Nothing was released, so this breaks nobody.

- Changed (AI-written, Claude Sonnet 5.5, c8; C10 MSRV order; nothing was released, so this breaks nobody): `rust-version` is 1.95, the project floor (it said 1.89). The dependency is fs-kernel-types 0.2.5.
- `fs-module-observance-calendar-systems`: `CalendarSystem` (15 systems by BCP 47 keyword, one registry over ICU4X), `SystemDate`
  (checked day, converts to and from the shared `Date`), `Computus` with `Western` and `Orthodox` Easter over the
  `computus` crate; conformance rows in `kit`; failures are `Coded<CalendarCode>`.

