# Plenty Calendar: status

**Released:** 0.22.0 (beta), 19 Dec 2026, on Plenty Core 0.33.0. Signed with the family key (`1a5e1a45…d83b`), on F-Droid and the website. The longer history is in git and in the inbox's Calendar card.

## Working on: 0.23.0 (UI round, outcome letter 1.1.0), branch `ui-0230`

**Paused 20 Dec (laptop heat):** 7a6ddd8 ran Build 50560223269 (red: only Clippy for Android's type-complexity, fixed in 32efa53), Screens 50560225799 and Household 50560228218 (still running when paused). Next: read those two, fix anything they find, then dispatch Build, Screens and Household once on the new head (pushes to `ui-0230` don't start them).

**Part one (Core 0.33.0, done on the branch):**
- **Calendars screen rebuilt:** each row is the calendar's colour square (a tick when shown; tapping it shows or hides), the name, and "Plenty Connect · Synced 20 minutes ago", "Local · Not synced", "Web address · this phone only" and so on. Rows grow with their words (no more text over text, CAL-01). Groups: Plenty Connect, Shared, Linked calendars, Home Assistant, Phone accounts, Local. "Yours, from another of your phones" is gone (CAL-07's words).
- **The colour square's crash (CAL-02):** the tapped row flips at once. The choice is kept, and reminders, widgets and sync are updated once, 0.7 s after the last tap. Nothing waits on the lock a sync round holds over the network, and the list is no longer swapped from inside the tapped row.
- **Only ⋮ opens a calendar's options** (CAL-03). **"Share a public link"** (was "Link for any calendar app") and **"Change web address"** (was "Link settings", only on linked calendars), whose page now changes the address (CAL-04).
- **Show in other apps** moved to Settings › Phone accounts, under "Your phone's calendar" (CAL-08). Other apps' calendars on the phone were already there (Show calendars from phone accounts).
- **Send a copy:** by QR code to another Plenty Calendar nearby (the other phone uses Calendars › ⋮ › Scan a calendar's code), or as an .ics file (CAL-10).
- **Deleting a calendar** asks first and says how many events go with it.
- **Family-wide sweeps:**
  - W1: Settings card "Calendar", no full stop.
  - W4: the short name inside the app.
  - W5: GPL-3.0-or-later.
  - W6: version read from Cargo, with a test against `VERSION_NAME`.
  - W10: release workflow pinned by commit.
  - W11: deletes reviewed.
  - H1: grep clean.
  - DOC-03: README.
- **Small screens:** the date title switches to its short form earlier, so it doesn't wrap on a narrow phone (Pixel 3a).

**Waits for Core 0.34.0 (part two):** menus centred with the blurred backdrop; the top bar's family order; the loading bar; one permission at a time; the join runner (no flash back to the setup screen), honest "Synced" from Core's status and the 15-minute default in Core (Calendar's own default is already 15); Add to calendar; CAL-01/06 on Core's `ListRow` and tick square; the layout check.

**Still to check on the Pixel 3a (asked for after Camera):** the Calendars rows and quick taps on the square; Send by QR between two phones; Change web address; whether Settings' last rows clear the gesture bar (Core's list keeps the inset; the 3a's report came from layout bounds only); long holiday names in the month (chips elide; the full name is in the day's list and is read out).

## Decisions made for Declan
- **20 Dec, deletes (Standard §6.5):**
  - A whole calendar, a shift pattern or a linked calendar asks first.
  - One event goes straight to the bin with Undo.
  - A phone account's event still asks, because it can't come back from the bin (family answer 36).
  - "Delete all events" asks.
- **20 Dec, Calendars row:** the colour square with its tick takes the dot's place, so there's one colour mark per row: the outcome letter's "colour square (with a tick when shown)". The tick is white on dark colours and near-black on light ones.
- **20 Dec, Send by QR:** the calendar travels as an .ics file over the Wi-Fi, through the same offer as Transfer between devices. The other phone brings it in as Bring in does (a new calendar, never written over).
- **20 Dec, screenshots:** Calendar still starts with screenshots blocked until "Allow screenshots?" is answered (Core's privacy default; it's why the 3a's screenshots were black). Kept as the private default; Privacy and security can turn it off.
- Earlier decisions (16 to 17 Dec: jiff, holidays, shifts collection, links over plain http at home only, Keep ringing, the bin in backups) are in git history and the inbox card; none changed.
