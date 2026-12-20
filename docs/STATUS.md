# Plenty Calendar: status

## UI round 0.23.0 (branch `ui-0230`, from `rust` d683eb6): paused 20 Dec for laptop heat

- **Where it is:** reading done (helper rules, Declan's review, outcome letter, audit CAL-*, sweeps plan, Pixel 3a notes, CAL-02 repro). No code changed yet; nothing pushed.
- **Next (one push):** Calendars rows rebuilt (square with a tick on the left, name, "Plenty Connect"/"Local" with the sync line, ⋮ only; the row's own `min-height` stops overriding its words' height, CAL-01/03/06/07 wording); CAL-02 the tick flips its one row at once and the heavy work (reminders, widgets, sync) runs once after a short quiet, never waiting on the lock a sync round holds over the network; CAL-04 "Share a public link" / "Change web address"; CAL-08 "Show in other apps" to Settings; CAL-10 Send a copy by QR; W1, W4, W5, W6, W10, W11 (one event: bin with Undo, no question); small-screen fixes (Settings foot, top-bar title, month cells); STATUS rewritten under 40 lines (P4).
- **Waits for Core 0.34.0:** centred menus with the blur, top-bar order, loading bar, one permission at a time, join runner and honest "Synced 20 minutes ago", Add to calendar.

## 0.22.0 released (19 Dec 2026)

- **Released:** https://github.com/plentysoftware/plenty-calendar/releases/tag/v0.22.0 (pre-release, beta), from `main` 64c100c, Release run 50434537852 (its first try hit Maven Central's "Too Many Requests"; the re-run of the failed job passed).
- **Signing:** all three APKs (arm64, armv7, x86_64) checked with `apksigner verify --print-certs`: SHA-256 `1a5e1a45d5a311f2806e65d273ced968aea737f7d70c9c5c8eb4bfe62a45d83b`, the family key.
- **F-Droid:** plenty-fdroid repo.yml 50440980641 green; https://apps.plentysoftware.org/repo/index-v1.json lists 0.22.0.
- **Website:** plentysoftware.org deploy 50442605323 green; plentysoftware.org/apps/calendar/ shows 0.22.0.
- **Old releases:** 0.20.4 deleted; 0.21.0 kept as the fallback. Tags kept.

## Alignment round (18 Dec): 0.22.0 ready on `rust` (not released)

**0.22.0 ready:** on Plenty Core v0.33.0 (the submodule at the tag, b75dbcd), `VERSION_CODE` 27, release note `.github/release-note.md`. **All green on `rust` c949dba (19 Dec):** Build 50381652174, Screens 50381652463 (all six screens), Household 50381652391. `android/gradle.properties` gives Gradle 4 GB. The bar's view tab names the view you're on (Day, Week, Month, Agenda, Year; both month views are Month), as 0.20.4's did; tapping it opens the view menu.

- **Transfer between devices works.** Save to a folder, Share, Send to a device nearby, From a file and Scan another device's code all did nothing in Calendar (Plenty Core 0.32.0's finding). `crates/app/src/transfer.rs` answers them through `Tapped::Move`: Calendar's file (the one Backups write) saved, shared, or offered once over the Wi-Fi with a code; one brought in from a file or another device's code as Bring in does.
- **Back after Edit** returns to the event's details (the form now returns to where it opened: the details, the shifts after New shift, the views after New event).
- **For screen readers:** the start and end time rows under Starts and Ends say "Start time, 18:00" and "End time, 19:00" (they said ", 18:00"); a ticked task's tick says "Mark as not done" (first pass).
- **Core 0.32.0 (from 0.26.0):** Help, Plenty Software and the privacy policy through `Tapped::Open`; `export` says Calendar's file has no password and no Plenty Connect details; licence `GPL-3.0-only`; Slint from `plenty-core/tools/slint.sh`; Screens with 180 minutes a screen. With it, the large-text bottom bar keeps clear of the gesture bar ("Calendars", not "Calend"). With the move come Plenty Core's fixes for every app: About shows the Core version and Privacy is last; wrapped rows no longer drawn over the next; scrolling shared pages keep clear of the gesture bar; tap to type (a swipe over a text box no longer opens the keyboard); first open's buttons scroll with the words at large text; bottom-bar labels keep their room; the screens walk reaches Settings' end and reports one that stops early.
- **GitHub's description** says "your calendar and the family's", as the website (it said "your calendars and the household's"; alignment 8). F-Droid's summary is the main session's listing step.

### Feature parity (0.22.0)

Against 0.20.4 (Fossify Calendar) and everything agreed since; REWRITE.md's inventory is all ticked.

- [x] Day, week, month, agenda and year views; events and tasks; repeats; reminders; time zones
- [x] Local calendars, phone accounts (DAVx5), linked calendars (a link for any calendar app), shared and family calendars through Plenty Connect
- [x] Shifts; holidays (Australia's states, national days elsewhere); contact birthdays and anniversaries
- [x] Bring in and send .ics; print; widgets (month, list, date) and the tile; Home Assistant both ways
- [x] Sync with another device and through a folder; Your data, Backups (the bin in backups, 17 Dec), the recycle bin, App lock

### Left, and why

- Join with the camera denied (finding 1): left for Core 0.33.0's one Join Plenty Connect flow.
- National days twice when Australia and a state are both ticked; Format's 12-hour default (Core's Format now reads the region table); the holidays fallback for other countries: part B's suggestions, waiting for Declan's go.
- The month grid's cells say only "N events" to a screen reader (finding 2) and the view switcher sits behind the "Month" button (finding 4): design questions for the phone round.
- Shifts on Plenty Connect wait for Plenty Connect 0.35.0 (a private `shifts` collection).

## Alignment round, first pass (18 Dec)

- For screen readers: a ticked task's tick says "Mark as not done" (every tick said "Mark as done"). ded441d: Build 50075393245, Screens 50075393176, Household 50075393047 green.
- Still open: the form's unnamed start and end time rows (needs a spoken name on Plenty Core's Row), Back after Edit going to the views.

## Version

Released: **0.21.0 (beta), rewritten in Rust** (16 Dec 2026, `v0.21.0 at 3341c03`), on `main` and `rust`, VERSION_CODE 26 (APKs 261, 262, 263), on **Plenty Core 0.26.0** (50a33e7, Calendar's pieces released). Before it: 0.20.4 (beta), Kotlin. Part A and A2 (laptop) and part B (Pixel 9a) done 16 December 2026 (below). Outline: inbox `4-Apps/Calendar/20261216 Plenty Calendar Rust rewrite outline 1.0.0.md`. Inventory: `docs/REWRITE.md`.

## Where part A got to

- GitHub (part A): green at app `19b6949`: Build 49701621126, Screens 49701621099, Household 49701621014; Plenty Core `calendar-core` a5e7710 (0.25.0 merged in), Check 49701597580 (green on a re-run: the flaky `two_phones_pair_sync_and_unpair` test). `calendar-core` was merged and released as Plenty Core 0.26.0 (50a33e7).

- `crates/calendar` (engine, 55 tests and 5 doc tests), `crates/logic` (17 tests), `crates/app` (Slint + shell), `android/`, workflows (Build, Screens, Household, Release on the Rust app). Core: `ui/calendar.slint` + `calendar.rs`, shell `calstore` (calendar store both ways) + `contacts`.
- Part A2 (16 December): Sync with another device and through a folder (`logic/devices.rs`, `app/othersync.rs`, Other ways to sync shown again), the three widget set-up screens, Link for any calendar app, Print (PDF to Android's print screen), the snooze picker, Plays as and Keep ringing (Core's `calnotify`), linked calendars over plain http at home only (`logic/fetch.rs`), the full time zone list (`app/extras.rs`).
- Still for part B: events in Home Assistant two-way sends checked on a real server.

## Where part B got to (16 December 2026, Pixel 9a, GitHub's debug APK with 0.20.4-shaped made-up data)

The last code of part B is `c461d7b` (Build 49718419551 green; Plenty Core `calendar-core` d037ed3, Check 49718398915 green); the commit after it is STATUS only (its Build, Screens and Household runs are in the GitHub list). Screenshots (made-up data only): inbox `4-Apps/Calendar/20261216 Calendar 0.21.0 Pixel screenshots/`.

**Checked and working**
- **The takeover:** a 0.20.4-shaped `events.db` and `Prefs.xml` (two calendars, a repeat with an exception, a monthly event, an all-day event, a ticked task, made-up notes) placed before first open: everything came across (the exception day stayed empty, the ticked task stayed ticked, week numbers and the default duration kept), and the old files were only read. The first sync changing nothing is covered by the logic tests (no server on the phone).
- **Every view:** Month, Week, Day, Agenda, Year; search; the bar's View, Add and Menu menus (Go to date, Print, Manage holidays); the Calendars screen and its menus; event details (Duplicate, Send a copy, Delete); the event and task forms (one pinned Save, "Save your changes?" on leaving), the time zone list and its search (Brisbane), Add shifts (made the usual four, added shifts to two days), Manage holidays (Queensland and Australia ticked: Christmas Day, Boxing Day and the extra day came), delete with Undo and Bring it back from the bin.
- **Reminders:** an event 2 minutes ahead fired on the minute on 0.20.4's channel names (`simple_calendar_0_5_1`); Snooze straight from the notification (same time, 10 minutes later) and through the picker (5 minutes); Mark as done on a task's notification ticked the task; Plays as Alarm made the channel `USAGE_ALARM`; Keep ringing set Android's insistent flag; Snooze and Mark as done buttons are where the design has them.
- **Print:** Menu, Print opened Android's print screen with the agenda as a list; Save as PDF into `Download/plenty-test` made a PDF (removed afterwards, and its media-index entry).
- **Settings:** every page opened and Back worked (Plenty Connect, Other ways to sync (opened only), Your data, Backups, Recycle bin, Calendars, New events and lists, Shifts, Views, Notifications, Make it yours, Accessibility, Language and region, Format, Privacy and security, About: App 0.21.0, Core 0.25.0). App lock: set a PIN, turned it off again.
- **Shortcuts:** `am start` on the launcher component with `plenty_open` = new_event, new_task and add_shifts opened the right form or screen.

**Fixed (batch 1 in `368708b`, batch 2 below)**
- Lists were stretched or cut off: rows on the Calendars screen and Calendar's own pages, cards on event details, search results, Add shifts' buttons (all grew to fill the screen, or sat as one huge button); the notes on those pages ran off the sides without wrapping; the section titles on Manage holidays and the notes were squashed to nothing; the tick boxes on Manage holidays sat in the middle and did nothing when tapped. Rows now start at the top and take their own height (`alignment: start`; `PRowView` is a layout).
- The agenda cards cut off the place line; ticked tasks showed a box with a dark square instead of a tick (Core `EventCard`).
- The week's title ("Monday 14 December – Sunday 20 December") pushed the Later arrow off the screen: now "14 – 20 December".
- The Permissions row opened Settings again (Calendar never gave Core its page): the page now has Notifications, Phone calendars and Birthdays and anniversaries, each with its reason (rows for the last two ask for the permission only when tapped).
- Reminder times in the notification were 12-hour on a 24-hour phone: they follow the Format choice, else the phone.
- The year view's days sat off their weekday letters in the first and last rows of a month (Core `YearGrid`), and a month with five rows started higher than one with six.
- A menu left open (a long-pressed day's New event / Add a shift) stayed over the next screen: screens now close menus.
- Print opened on an index card (Android's pick when the first printer is a photo printer): Core's `PlentyPrint` starts on A4 (Letter in the US and Canada).
- **Batch 2:** adding a calendar (Manage holidays, a link, an import, a server calendar, a device's) when the phone had never chosen which calendars show hid every other calendar (only the new one stayed shown). Now it starts from "all shown". The small month on Add shifts had uneven columns where a day had words under it (Core `MonthGrid`).

**Not checked** (and why)
- Anything that needs the phone's Calendar or Contacts permission (Show in other apps, phone accounts, Add contact birthdays and anniversaries, Clock seeing holidays): Declan's own events are on this phone, so the debug app was never given the permission. The Permissions page was opened and left alone.
- The widgets (placing one, its set-up screens; the home screen isn't touched) and the Quick Settings tile (it opens the same screens as the shortcuts, which work).
- Pairing with a second phone and a folder sync, Home Assistant two-way sends, Link for any calendar app, a linked calendar on plain http at home: logic tests only.
- Help and Send feedback (they leave the app), Plenty Software, What's new.
- The notification-permission ask: the debug build was given Notifications by `pm grant`; the Permissions page row is the way people ask.

**Seen, not changed (held, with a suggested answer)**
- Ticking both Australia and Queensland on Manage holidays puts the national days in twice (each state's list already holds them). Suggested: leave as is and say "Includes the national days" under each state.
- After Edit on an event's details, Back goes to the views, not back to the details. Suggested: back to the details.
- Format shows "Time format: Region default: 12-hour" on a phone set to 24-hour (the views follow the phone); Core's Format page, for the Plenty Connect chat.
- The form's Starts and Ends rows have an unnamed time row under them (a screen reader reads ", 18:00").
- The Agenda's tick buttons are all named "Mark as done", also on a ticked task.

**Phone slips (told plainly):** the first APK downloaded was a leftover Plenty Recorder debug build in the scratch folder (not Calendar's); it was installed for a moment and uninstalled again, touching nothing else. A tap in a loop of taps long-pressed a day in the month and opened the New event menu; it was closed. Reminders rang on the Alarm stream for a few minutes (Keep ringing); each was dismissed by tapping its notification.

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
- 16 Dec: the old Kotlin app/ removed (Declan); main gets it at the next release, when Build checks it. The root settings.gradle.kts, build.gradle.kts and gradle/libs.versions.toml went with it (the Rust build uses android/'s own); gradlew, gradle/wrapper and gradle.properties stay. tools/words.py read app/'s strings once; to run it again, take them from the old tag.
- 17 Dec, Declan ("all yes"): **every app's backup carries the bin.** The backup file gains a top-level `bin` list (each binned event, calendar with its events, or "every event", with when it was deleted), which 0.20.4 passes over; bringing it in puts each back in the bin with its deletion time and new numbers (as everything brought in gets), leaving out ones already here (same title and start, same calendar name) and ones 30 days old. Live events always come in under new numbers, so none in this phone's bin is revived. Also: Screens pictures keep showing the app already set up for first open; the privacy round's design calls are accepted as in Plenty Core's STATUS.

## Held (waiting for Declan's go)

- Part B's four small things (national days twice when a state is ticked, Back after Edit, Format's 12-hour default, unnamed time rows) are listed under "Seen, not changed" in part B above, each with a suggested answer.

- **Holidays fallback** (handover §15): the crate has no regions. Suggested: keep our own regional rules for Australia's states (built), credit the state governments' lists; other countries national only. Fossify had regional files for some other countries that this lacks.
- **Print** as shell code (handover §15): suggested yes, **built** (a PDF of the view through Core's print, as Notes); say no and it goes back to sharing an .ics.

## Still to click-test (a later session, with the right phone or server)

- Pair with a second phone (a 0.20.4 phone too) and a folder sync; Link for any calendar app on a test server; a linked calendar on plain http at home; Home Assistant two-way sends on a real server.
- With Calendar and Contacts allowed on a phone that has no real events: Show in other apps, then Clock sees holidays; Add contact birthdays and anniversaries; phone accounts' events and deleting one; a settings file from another phone doesn't change which calendars show.
- Placing the three widgets (their set-up screens open) and the Quick Settings tile; the list widget's how-far-ahead and header carried over from 0.20.4.
- A real 0.20.4 phone's data (links, shares, bin) rather than the made-up file; the first sync changes nothing against a server.

## For the Plenty Connect chat

- Server: a private `shifts` collection, listed in `hello.collections` (family answer 51).
- Standard: Calendar's title is the date; the bar of actions with a centre +; Declan's five-extras exception (§19.6).

## Screens pictures (17 Dec 2026)

- Screens screenshots were black (the app hides itself from screenshots until "Allow screenshots?" is answered, and the check never answered it). Fixed on `rust` 0a90b49: `tools/screens_seed.sh` writes `files/rust/calendar-app.json` with screenshots allowed (and True black, a new install's look) before the first start, on the emulator's debug build only (run-as), so first open is still a new person's; a broken seed fails the check. Screens 49881362193 green; the pictures on ci-results `screens-rust*` show the app. Release builds still start hidden.
