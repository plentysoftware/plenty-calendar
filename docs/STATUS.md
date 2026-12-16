# Plenty Calendar: status

## Version

Released: 0.20.4 (beta, Kotlin). In progress: **0.21.0, the Rust rewrite** on branch `rust` (VERSION_CODE 26 → 261/262/263), on Plenty Core branch `calendar-core` (Core 0.25.0 merged in, not version-bumped; its release note is written for 0.26.0). Part A and A2 (laptop) done 16 December 2026; part B (Pixel 9a) next. Outline: inbox `4-Apps/Calendar/20261216 Plenty Calendar Rust rewrite outline 1.0.0.md`. Inventory: `docs/REWRITE.md`.

## Where part A got to

- GitHub: green at app `19b6949`: Build 49701621126, Screens 49701621099, Household 49701621014; Plenty Core `calendar-core` a5e7710 (0.25.0 merged in), Check 49701597580 (green on a re-run: the flaky `two_phones_pair_sync_and_unpair` test). Core's release note is written for 0.26.0.

- `crates/calendar` (engine, 55 tests and 5 doc tests), `crates/logic` (17 tests), `crates/app` (Slint + shell), `android/`, workflows (Build, Screens, Household, Release on the Rust app). Core: `ui/calendar.slint` + `calendar.rs`, shell `calstore` (calendar store both ways) + `contacts`.
- Part A2 (16 December): Sync with another device and through a folder (`logic/devices.rs`, `app/othersync.rs`, Other ways to sync shown again), the three widget set-up screens, Link for any calendar app, Print (PDF to Android's print screen), the snooze picker, Plays as and Keep ringing (Core's `calnotify`), linked calendars over plain http at home only (`logic/fetch.rs`), the full time zone list (`app/extras.rs`).
- Still for part B: events in Home Assistant two-way sends checked on a real server.

## Decisions made for Declan (16 December 2026)

- **jiff, not chrono** (family answer): no `rrule` or `icalendar` crates; repeats follow 0.20.4's own model, .ics by our own reader and writer.
- **Holidays:** `holidays-rs` 0.8 (Apache-2.0) for every country it has; Australia's states from our own rules (the crate has no regions); Queensland 2026 and 2027 tested against the government list.
- **Shifts on the server:** their own private collection `shifts` (family answer 51), sent only when the server lists it in hello; otherwise they stay on the phone with the "server needs an update" line.
- **Phone accounts' events** are read straight from Android's calendar store (0.20.4 copied them into its database; those copies aren't taken over, so nothing doubles).
- **Deleting a phone account's event** asks first (family answer 36: it can't come back from the bin).
- **Sync with another device carries shifts and links too** (handover §6.7, §11): two new collections, `shifts` and `links`, beside 0.20.4's `calendars` and `events`; a 0.20.4 phone leaves them alone. A link travels as its address, name, colour and how often; each device fetches it itself.
- **Plain http links** (16 December): https anywhere; plain http only when every address of the host is on your own network (`plenty_sync::net::safe_to_connect`, as Files), checked again at every redirect (three at most).
- **Keep ringing** shows the reminder again with Android's insistent flag as it comes (Core `calnotify::insist`), so Plenty Core's shared reminder plan didn't change; **Plays as** makes each calendar's channel on the chosen stream, and a new choice gets new channel ids (as 0.20.4), the old ones tidied away.
- **Snooze with "Always snooze the same time" off** opens the app with the picker (Android 12 won't let a notification button open a screen otherwise); choices 5, 10, 15, 20, 30, 60 minutes and a day; the last choice is remembered.
- **Widget set-up:** background see-through (solid, 75, 50, 25 %, see-through; colour from Widget style) for all three; the list widget's how far ahead (today, a week, a month, three months, a year) and its header. 0.20.4's `widgets` table (period, header) is taken over.
- **Link for any calendar app** is in a calendar's ⋮ menu (beside Edit), for your own calendars on the server.
- **Print** prints the view's days as a list (a heading per day), not a drawn month grid.

## Held (waiting for Declan's go)

- **Holidays fallback** (handover §15): the crate has no regions. Suggested: keep our own regional rules for Australia's states (built), credit the state governments' lists; other countries national only. Fossify had regional files for some other countries that this lacks.
- **Print** as shell code (handover §15): suggested yes, **built** (a PDF of the view through Core's print, as Notes); say no and it goes back to sharing an .ics.

## Click-test first (part B)

- The takeover on a phone with 0.20.4's data: calendars, events with repeats and exceptions, ticked tasks, links, shares; the first sync changes nothing.
- Month, Week, Day, Agenda, Year, search; the bar's menus; event details and the form; Add shifts; the Calendars screen; Settings pages.
- Reminders go off on time on the old channels; Snooze (both ways) and Mark as done; Plays as on Alarm, and Keep ringing; widgets and shortcuts still work, and placing a new widget opens its set-up screen.
- Pair with a second phone (a 0.20.4 phone too) and a folder sync; Print to Save as PDF; Link for any calendar app on a test server; a linked calendar on plain http at home; the time zone list's search.
- Show in other apps, then Clock sees holidays; a settings file from another phone doesn't change which calendars show.

## For the Plenty Connect chat

- Server: a private `shifts` collection, listed in `hello.collections` (family answer 51).
- Standard: Calendar's title is the date; the bar of actions with a centre +; Declan's five-extras exception (§19.6).
