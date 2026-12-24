# Checklist: fs-module-observance

Idea: the observance module = a service (kind of the shared module standard) that answers which observances hold for a region or place on a day.

These are the open items for this repo.

- [ ] Rule shape of the data package (for the importer): per country `holidays` > country > `names`, `dayoff`, `zones`, `langs`, `days` (or `states`); examples: fixed date `10-03`, Easter offset `easter -2`, nth weekday `2nd sunday in May`, relative `3rd sunday after 09-01`. Countries needed first: DE (16 states), AT (9), CH (26 cantons), US (51 incl. DC): all present upstream.
- [ ] OB-2: module core: base kind `Observance` with kinds `Holiday` (public holiday, feast), `FastPeriod`, `RestTime`, `FoodRule`; date rules as objects behind one trait (fixed date, Easter offset, nth weekday, date in a calendar system, announced date); commands `observance.on` (day + place or region; public holidays only unless a tradition is asked for by name), `observance.list`, `observance.get`; importer that turns the rules of the data package `fs-data-holidays` into records (public holidays of DE with all Laender, AT, CH, US with all states). Waits for OB-1 (calendar systems lib) and the place service.
- [ ] OB-3: crate `fs-observance-conditions`: leaf condition kinds `observance.public-holiday` and `observance.named`; place and time only through the released `ConditionSpec::about` facts; answer Open for no place, a region without a rule set, or a date not yet announced.
- [ ] OB-4: traditions and their feasts and fasts as data (Western and Orthodox Christian, Jewish, Islamic main dates), including announced dates shown as "expected" until announced.
- [ ] OB-5: condition kind `observance.practice`: the answer follows the visibility of the ASKING person (a share not given answers Open, the same as no practice), so it is no oracle; no service seat may read a practice. Full review before release (sensitive data).
- [ ] Local corrections of imported rules stay in the data package (or as records carrying the same licence object), never mixed into code.
- [x] Remove the placeholder `scaffold.toml` in the same commit that adds the first `Cargo.toml`. (2026-12-25)
- [ ] Release caller (package build) once OB-2 has content.


## Sun times (crate `fs-module-observance-sun`, moved from fs-lib-sun@631aca3e)

- [ ] OB-6: adapter (candidate crate `salah`, check in OB-0): sun times by point and day; prayer-time calculation methods (MWL, ISNA, Umm al-Qura and others) as named data, never as code; conformance kit run.
- [ ] LU-1 review: an Opus trait review of `SunSource`, `SunEvent` (`At | Never | Always`) and `Horizon` before the first tag.
- [ ] Conformance kit for `SunSource` (feature `conformance`, rules: sunrise before sunset, noon between them, polar answers, whole seconds) run by every implementor; today the tests in `crates/fs-module-observance-sun/tests` only run `SolarPositioning`.
- [ ] `deny.toml` (licence check) for the new dependency tree.
- [ ] More published checks (NOAA values) and a high-latitude day where only one of rise and set happens in the window.
- [ ] N1: `SunSource` moves to an interface crate once weather or a second source uses it (then `fs-module-observance-sun` keeps only the adapter).
- [ ] LU-2 (OB-6): prayer methods (MWL, ISNA, Umm al-Qura, ...) as data over `salah`, high-latitude rule as data. Not in the first slice.
- [ ] 21.12. Conformance kit for SunSource run by every implementor · Today the tests only run SolarPositioning
- [ ] 21.12. Minimum Rust version rise · The project minimum rises from 1.89 to 1.95 in one step; each lib declares its floor; a dependency forcing more is recorded in the checklist with the reason (decision needed)
- [ ] 21.12. Move SunSource to an interface crate when a second user exists · Needed once weather or a second source uses it
- [ ] 21.12. OB-6: sun-times adapter for prayer-time methods · Candidate crate salah; prayer-time calculation methods as named data, never code; conformance kit run
- [ ] 21.12. Sun and rest time library · Sun library and RestTime plus fast windows; the salah crate is wrapped behind our library; methods as data; starts after rename round R-2
- [ ] 21.12. Sun library · Answers UTC instants only, time zones stay elsewhere; a day is asked with place and local date and zone; polar day and night answered as at, never or always; accuracy tests against published tables at 3 to 4 places
- [ ] 21.12. Time-zone arithmetic and prayer-time methods are missing · Answers are UTC to the second; no time-zone arithmetic, no holidays, no prayer-time methods yet

## Calendar systems (crate `fs-module-observance-calendar-systems`, moved from fs-lib-calendar-systems@87105e85)

- [ ] OB-1 (LC-1 built on branch unreviewed/lc1-init, 15.12.2026; open: review, CI green on Windows, then `main`): adapter over `icu_calendar` and a computus crate: a calendar system is a name from data mapping to an ICU4X calendar; a system date converts to and from the shared date type; Western and Orthodox Easter (Orthodox = Julian computus mapped to Gregorian); conformance kit run; no own calendar arithmetic.
- [ ] Review: the month number of a `SystemMonth` is the ICU4X month number (Hebrew Tishri = 1, leap Adar I = leap 5, Chinese leap months repeat the number they follow); decide whether programs need named months instead.
- [ ] `System` rows live in one table in `registry.rs` (shipped default); decide whether the list becomes a catalog entry (data) instead of a code table.
- [ ] A day outside the years 0000 to 9999 of `fs_kernel_types::Date`, or outside -9999..9999 of a system, is refused (`OutOfRange`); ask whether ancient dates need a wider date type in fs-kernel-types.
- [ ] Rust floor: `rust-version` is 1.89, the project floor; `icu_calendar` 2.4.0 needs 1.88, `computus` 2.0.0 needs 1.81, so no reason above the floor. Follow the floor when it moves to 1.95.
- [ ] LC-2: helpers for anniversaries (next_after, age_on, missing-day rule as data) once OB-2 needs them.
- [ ] The cited Easter tables (Wikipedia "List of dates for Easter", after van Gent) come from the same algorithm family; add a second, independent source (church calendars) when one is at hand.
- [ ] N1: the Easter tables in `tests/data` come from one non-independent source (Wikipedia / van Gent); add a second source before release.
- [ ] Cited values for the minor systems (tabular Hijri, Persian, Coptic, Ethiopic, Indian, ROC, Buddhist, Japanese): months and days are only covered by round trips and the kit.
- [ ] 21.12. Add a second Easter source before release · Easter tables come from one source that is not independent
- [ ] 21.12. Calendar systems library · Split: calendar-systems library and sun library; exact pins with deny list first; the project's minimum Rust version rises in one step; one registry for calendar names from the standard keyword list
- [ ] 21.12. Calendar systems library after the rename round · ICU4X adapter, computus and a test kit for the calendar systems library; starts after rename round R-2
- [ ] 21.12. Catalog entry for the calendar registry rows · The 15 system rows sit in one table in the code; a card asks whether they become a catalog entry
- [ ] 21.12. Decide on dates outside years 0000 to 9999 · Dates outside are refused; ask whether ancient dates need a wider date type (decision needed)
- [ ] 21.12. Decide on named months · Month number of a SystemMonth is the ICU4X number; decide whether programs need named months (decision needed)
- [ ] 21.12. LC-2: anniversary helpers · next_after, age_on and the missing-day rule as data, once the observance module needs them
- [ ] 21.12. Skeletons and main branch only with green CI · Skeletons are created in the build steps; main is created only with green CI with windows on
Prepared with the help of an AI assistant (Claude).
- [ ] 21.12. Keep local corrections of imported rules as data · Records under the same licence, never code
- [ ] 21.12. Name-day data per region · a NameDay kind with data per region, after the licence check of the lists
- [ ] 21.12. OB-2: module core and importer · Kinds Holiday, FastPeriod, RestTime, FoodRule; date rules as objects; commands observance.on, list and get; waits for OB-1 and the place service
- [ ] 21.12. OB-3: conditions crate fs-observance-conditions · Leaf kinds observance.public-holiday and observance.named; answers Open when no place, no rule set or date not announced
- [ ] 21.12. OB-4: traditions as data · Western and Orthodox Christian, Jewish and Islamic main dates; announced dates shown as expected
- [ ] 21.12. OB-5: practice condition · Answers follow the visibility of the asking person; no service seat may read a practice; full review before release
- [ ] 21.12. Release caller once OB-2 has content
- [ ] 21.12. Remove the placeholder scaffold.toml · In the same commit that adds the first Cargo.toml
- [ ] 21.12. Rule shape for the data package importer · Per country: names, dayoff, zones, langs, days or states; examples fixed date, Easter offset, nth weekday, relative weekday; DE, AT, CH and US first
- [ ] 21.12. Conformance kit for SunSource run by every implementor · Today the tests only run SolarPositioning
- [ ] 21.12. Minimum Rust version rise · The project minimum rises from 1.89 to 1.95 in one step; each lib declares its floor; a dependency forcing more is recorded in the checklist with the reason (decision needed)
- [ ] 21.12. Move SunSource to an interface crate when a second user exists · Needed once weather or a second source uses it
- [ ] 21.12. OB-6: sun-times adapter for prayer-time methods · Candidate crate salah; prayer-time calculation methods as named data, never code; conformance kit run
- [ ] 21.12. Sun and rest time library · Sun library and RestTime plus fast windows; the salah crate is wrapped behind our library; methods as data; starts after rename round R-2
- [ ] 21.12. Sun library · Answers UTC instants only, time zones stay elsewhere; a day is asked with place and local date and zone; polar day and night answered as at, never or always; accuracy tests against published tables at 3 to 4 places
- [ ] 21.12. Time-zone arithmetic and prayer-time methods are missing · Answers are UTC to the second; no time-zone arithmetic, no holidays, no prayer-time methods yet
- [ ] 21.12. Add a second Easter source before release · Easter tables come from one source that is not independent
- [ ] 21.12. Calendar systems library · Split: calendar-systems library and sun library; exact pins with deny list first; the project's minimum Rust version rises in one step; one registry for calendar names from the standard keyword list
- [ ] 21.12. Calendar systems library after the rename round · ICU4X adapter, computus and a test kit for the calendar systems library; starts after rename round R-2
- [ ] 21.12. Catalog entry for the calendar registry rows · The 15 system rows sit in one table in the code; a card asks whether they become a catalog entry
- [ ] 21.12. Decide on dates outside years 0000 to 9999 · Dates outside are refused; ask whether ancient dates need a wider date type (decision needed)
- [ ] 21.12. Decide on named months · Month number of a SystemMonth is the ICU4X number; decide whether programs need named months (decision needed)
- [ ] 21.12. LC-2: anniversary helpers · next_after, age_on and the missing-day rule as data, once the observance module needs them
- [ ] 21.12. Skeletons and main branch only with green CI · Skeletons are created in the build steps; main is created only with green CI with windows on
