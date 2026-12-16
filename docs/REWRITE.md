# Plenty Calendar 0.21.0: the rewrite's inventory (design handover 1.0.0 §10)

Ticked when built on branch `rust` (part A, laptop, 16 December 2026). Part B checks each on the Pixel 9a.

## Screens

- [x] Add shifts · the shift form · Settings › Shifts
- [x] Month · Month with the day · Week · Day · Agenda · Year · search results
- [x] Calendars · New calendar (name, colour, where it's kept) · Edit calendar
- [x] Add a linked calendar · Link settings (this phone's; server links show as calendars)
- [ ] Link for any calendar app (part B / A2)
- [x] Event details · New event / Change event · New task / Change task
- [~] Time zone list (a short list; the full searchable list is part B)
- [x] The Add, View and Menu dialogs · Go to date
- [x] Manage holidays · birthdays and anniversaries
- [~] Print (shares the events on screen as .ics until Print is a yes; held)
- [x] Bring in calendar files (one or many, into a new calendar or a picked one)
- [~] Snooze (the setting's time from the notification; the picker is part B)
- [x] First open (one screen, Join Plenty Connect, Use Plenty Connect?)
- [x] Settings and every page in §6 (Phone accounts, New events and lists, Views, Notifications; Shifts and Calendars open Calendar's own screens)
- [x] Recycle bin (events, calendars with their events, Every event)
- [ ] The three widget set-up screens (part B / A2)

## Features

- [x] The bottom bar: Calendars, the view, +, Today, Menu
- [x] The whole month, swipe, the handle for the smaller month with the day's events
- [x] Every calendar side by side, where it's kept, tick to show or hide, edit, send a copy, delete (to the bin)
- [x] Linked calendars built in; Share with family hands a link to the server
- [x] Household calendars (shares kept; others' shown as their own calendars; view-only can't change)
- [x] Home Assistant calendars, two-way where Home Assistant allows
- [x] Up to three reminders, repeating events, tasks
- [x] .ics in and out, many files at once
- [ ] Sync with another device and through a folder (part B / A2)
- [x] Show in other apps (off until turned on; the same account and names as 0.20.4)
- [x] Holidays for every country holidays-rs has, with Australia's states; contact birthdays and anniversaries
- [x] Widgets (month, list, date) under 0.20.4's names; shortcuts `new_event`, `new_task`, `add_shifts`
- [x] Opens .ics files, "add event" and "open at a time" from other apps; other Plenty apps' events arrive through the server
- [x] Every Plenty app's shared parts (Plenty Connect, Your data, Backups, Make it yours, App lock, Hide from screenshots)
- [x] New: event details · the "New event" tile · an hour for new events (new installs) · Moved to the bin · Undo · Shifts

## Data

- [x] The takeover: `events.db` (events, event_types, tasks), Prefs, household, links, Show in other apps, the bin
- [x] Plenty Connect records unchanged (all-day as midnight UTC; 0.20.4's fingerprints carried, so nothing is sent again)
