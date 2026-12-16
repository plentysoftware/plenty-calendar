# Plenty Calendar 0.21.0: the rewrite's inventory (design handover 1.0.0 §10)

Ticked when built on branch `rust` (part A and A2, laptop, 16 December 2026). Part B checks each on the Pixel 9a.

## Screens

- [x] Add shifts · the shift form · Settings › Shifts
- [x] Month · Month with the day · Week · Day · Agenda · Year · search results
- [x] Calendars · New calendar (name, colour, where it's kept) · Edit calendar
- [x] Add a linked calendar · Link settings (this phone's; server links show as calendars)
- [x] Link for any calendar app (a calendar's ⋮ menu, for your own calendars on the server: make, copy, send, make a new one, turn off; how long it works when the server can end links)
- [x] Event details · New event / Change event · New task / Change task
- [x] Time zone list (every zone in jiff's bundled database, searchable)
- [x] The Add, View and Menu dialogs · Go to date
- [x] Manage holidays · birthdays and anniversaries
- [x] Print (the view on screen as a PDF through Android's print screen; Plenty Core's print and plenty-pdf, as Notes)
- [x] Bring in calendar files (one or many, into a new calendar or a picked one)
- [x] Snooze (the setting's time from the notification, or the app opens with the picker when Always snooze the same time is off); Plays as and Keep ringing as 0.20.4
- [x] First open (one screen, Join Plenty Connect, Use Plenty Connect?)
- [x] Settings and every page in §6 (Phone accounts, New events and lists, Views, Notifications; Shifts and Calendars open Calendar's own screens)
- [x] Recycle bin (events, calendars with their events, Every event)
- [x] The three widget set-up screens (background see-through; the list widget's how far ahead and header; 0.20.4's configure names; 0.20.4's `widgets` table taken over)

## Features

- [x] The bottom bar: Calendars, the view, +, Today, Menu
- [x] The whole month, swipe, the handle for the smaller month with the day's events
- [x] Every calendar side by side, where it's kept, tick to show or hide, edit, send a copy, delete (to the bin)
- [x] Linked calendars built in; Share with family hands a link to the server
- [x] Household calendars (shares kept; others' shown as their own calendars; view-only can't change)
- [x] Home Assistant calendars, two-way where Home Assistant allows
- [x] Up to three reminders, repeating events, tasks
- [x] .ics in and out, many files at once
- [x] Sync with another device and through a folder (calendars and events in 0.20.4's shapes; shifts and links new); linked calendars over plain http on your own network only
- [x] Show in other apps (off until turned on; the same account and names as 0.20.4)
- [x] Holidays for every country holidays-rs has, with Australia's states; contact birthdays and anniversaries
- [x] Widgets (month, list, date) under 0.20.4's names; shortcuts `new_event`, `new_task`, `add_shifts`
- [x] Opens .ics files, "add event" and "open at a time" from other apps; other Plenty apps' events arrive through the server
- [x] Every Plenty app's shared parts (Plenty Connect, Your data, Backups, Make it yours, App lock, Hide from screenshots)
- [x] New: event details · the "New event" tile · an hour for new events (new installs) · Moved to the bin · Undo · Shifts

## Data

- [x] The takeover: `events.db` (events, event_types, tasks), Prefs, household, links, Show in other apps, the bin
- [x] Plenty Connect records unchanged (all-day as midnight UTC; 0.20.4's fingerprints carried, so nothing is sent again)
