# Plenty Calendar: status

## Version

Released: 0.20.4 (beta, Kotlin). In progress: **0.21.0, the Rust rewrite** on branch `rust` (VERSION_CODE 26 → 261/262/263), on Plenty Core branch `calendar-core` (from Core 0.22.0, not version-bumped). Part A (laptop) done 16 December 2026; part B (Pixel 9a) next. Outline: inbox `4-Apps/Calendar/20261216 Plenty Calendar Rust rewrite outline 1.0.0.md`. Inventory: `docs/REWRITE.md`.

## Paused (16 December 2026, laptop warm) — exactly where part A is

- `rust` at 57fe085 (pushed): Build 49686824177 at 64bf749 failed only on two clippy findings, fixed in 57fe085; its Build was running when paused. Plenty Core `calendar-core` at 3f19d14 (origin/main 0.23.0 merged in, no version bump; Check at d595fce green, 49682412242).
- Next on resume: read the Build for 57fe085 (`gh run list --branch rust --workflow Build`); fix anything it finds; check Core's Check on 3f19d14; then the inbox log row, card run ids, clear `target/` folders (`~/plenty/plenty-calendar/target`), report.
- No local work is running.

## Where part A got to

- `crates/calendar` (engine, 58 tests), `crates/logic` (12 tests), `crates/app` (Slint + shell), `android/`, workflows (Build, Screens, Household, Release on the Rust app). Core: `ui/calendar.slint` + `calendar.rs`, shell `calstore` (calendar store both ways) + `contacts`.
- Not built in part A (part B or a part A2): Sync with another device and through a folder (Other ways to sync is hidden), the three widget set-up screens, Link for any calendar app, Print through Android's print screen (shares an .ics for now), the snooze-time picker on the notification, Keep ringing / Plays as (channel only), http links at home (https only), events in Home Assistant two-way sends checked on a real server, the time zone list (a short list for now).

## Decisions made for Declan (16 December 2026)

- **jiff, not chrono** (family answer): no `rrule` or `icalendar` crates; repeats follow 0.20.4's own model, .ics by our own reader and writer.
- **Holidays:** `holidays-rs` 0.8 (Apache-2.0) for every country it has; Australia's states from our own rules (the crate has no regions); Queensland 2026 and 2027 tested against the government list.
- **Shifts on the server:** their own private collection `shifts` (family answer 51), sent only when the server lists it in hello; otherwise they stay on the phone with the "server needs an update" line.
- **Phone accounts' events** are read straight from Android's calendar store (0.20.4 copied them into its database; those copies aren't taken over, so nothing doubles).
- **Deleting a phone account's event** asks first (family answer 36: it can't come back from the bin).

## Held (waiting for Declan's go)

- **Holidays fallback** (handover §15): the crate has no regions. Suggested: keep our own regional rules for Australia's states (built), credit the state governments' lists; other countries national only. Fossify had regional files for some other countries that this lacks.
- **Print** as shell code (handover §15): suggested yes, through Core's print (a PDF of the view); until then Print shares the events on screen as an .ics.

## Click-test first (part B)

- The takeover on a phone with 0.20.4's data: calendars, events with repeats and exceptions, ticked tasks, links, shares; the first sync changes nothing.
- Month, Week, Day, Agenda, Year, search; the bar's menus; event details and the form; Add shifts; the Calendars screen; Settings pages.
- Reminders go off on time on the old channels; Snooze and Mark as done; widgets and shortcuts still work.
- Show in other apps, then Clock sees holidays; a settings file from another phone doesn't change which calendars show.

## For the Plenty Connect chat

- Server: a private `shifts` collection, listed in `hello.collections` (family answer 51).
- Standard: Calendar's title is the date; the bar of actions with a centre +; Declan's five-extras exception (§19.6).
