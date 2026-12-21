# Checklist: fs-module-observance

Idea: the observance module = a service (kind of the shared module standard) that answers which observances hold for a region or place on a day.

These are the open items for this repo.

- [ ] Rule shape of the data package (for the importer): per country `holidays` > country > `names`, `dayoff`, `zones`, `langs`, `days` (or `states`); examples: fixed date `10-03`, Easter offset `easter -2`, nth weekday `2nd sunday in May`, relative `3rd sunday after 09-01`. Countries needed first: DE (16 states), AT (9), CH (26 cantons), US (51 incl. DC): all present upstream.
- [ ] OB-2: module core: base kind `Observance` with kinds `Holiday` (public holiday, feast), `FastPeriod`, `RestTime`, `FoodRule`; date rules as objects behind one trait (fixed date, Easter offset, nth weekday, date in a calendar system, announced date); commands `observance.on` (day + place or region; public holidays only unless a tradition is asked for by name), `observance.list`, `observance.get`; importer that turns the rules of the data package `fs-data-holidays` into records (public holidays of DE with all Laender, AT, CH, US with all states). Waits for OB-1 (calendar systems lib) and the place service.
- [ ] OB-3: crate `fs-observance-conditions`: leaf condition kinds `observance.public-holiday` and `observance.named`; place and time only through the released `ConditionSpec::about` facts; answer Open for no place, a region without a rule set, or a date not yet announced.
- [ ] OB-4: traditions and their feasts and fasts as data (Western and Orthodox Christian, Jewish, Islamic main dates), including announced dates shown as "expected" until announced.
- [ ] OB-5: condition kind `observance.practice`: the answer follows the visibility of the ASKING person (a share not given answers Open, the same as no practice), so it is no oracle; no service seat may read a practice. Full review before release (sensitive data).
- [ ] Local corrections of imported rules stay in the data package (or as records carrying the same licence object), never mixed into code.
- [ ] Remove the placeholder `scaffold.toml` in the same commit that adds the first `Cargo.toml`.
- [ ] Release caller (package build) once OB-2 has content.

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
