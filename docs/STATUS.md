# Plenty Calendar: status

**Released:** 0.22.0 (beta), 19 Dec 2026, on Plenty Core 0.33.0. Signed with the family key (`1a5e1a45…d83b`), on F-Droid and the website. The longer history is in git and in the inbox's Calendar card.

## Working on: 0.23.0 (UI round, outcome letter 1.1.0), branch `ui-0230`

**Checks:**
- 7a6ddd8: Screens 50560225799 green; Household 50560228218 running. Build 50560223269 was red only on Clippy's type-complexity.
- 1b969a3: Build 50564425239 green, with that fix.
- Next: one Build, Screens and Household on the head after the phone round's fixes.

**Part one (Core 0.33.0):**
- **Calendars screen:**
  - each row is the colour square (a tick when shown; tapping it shows or hides), the name, then "Plenty Connect · Synced 20 minutes ago", "Local · Not synced" and so on;
  - rows grow with their words (CAL-01, CAL-06, CAL-07's words);
  - groups: Plenty Connect, Shared, Linked, Home Assistant, Phone accounts, Local.
- **Quick taps on the square (CAL-02):** the row flips at once; the choice, reminders, widgets and sync are done once, 0.7 s after the last tap, never waiting on a sync's lock.
- **Calendar options:**
  - only ⋮ opens them (CAL-03);
  - "Share a public link" and "Change web address" (linked calendars only, and it can change the address now; CAL-04);
  - Show in other apps on Settings › Phone accounts (CAL-08);
  - Send a copy by QR to a nearby Plenty Calendar, or as an .ics file (CAL-10);
  - deleting a calendar asks, with its event count.
- **Fixed from the Pixel 3a:** New calendar and Edit calendar never finished (the colour dialog shut the next one; in 0.22.0 too); the code dialog's two close buttons are now one.
- **Sweeps:** W1, W4, W5 (GPL-3.0-or-later), W6 (version from Cargo, tested), W10 (pins), W11, H1, DOC-03. The date title takes its short form before it would wrap.

**Pixel 3a check (20 Dec, debug build of 1b969a3, not joined, uninstalled after):**
- **Working:** rows and ticks; 35 quick taps (no crash, kept over a force-stop); the QR code; the delete question; Show in other apps both ways; Change web address; Settings' last rows clear the gesture bar (that fault is withdrawn); About; the short title.
- **Not checked:** receiving by QR (needs a second phone); the Plenty Connect line on a joined phone (unit-tested).
- **To re-check on the next build:** New calendar.

**Waits for Core 0.34.0 (part two):**
- menus centred with the blur; the top bar's order; the loading bar;
- one permission at a time (after allowing, Show in other apps still needs a second tap);
- the join runner and honest "Synced", with Core's 15-minute default (Calendar's is already 15);
- Add to calendar; Core's `ListRow` and tick; the layout check.
- **Core matter:** "⋮" draws as a blank box in the font, likely in other apps too; 0.34.0's TopBar draws it as an icon. Calendar's words say "the three dots" meanwhile.
- Also: Back from Phone accounts (opened from the Calendars menu) lands on Settings, not Calendars. Month chips cut long holiday names; the full name is in the day's list.

## Decisions made for Declan
- **20 Dec, deletes (§6.5):** a whole calendar, a shift pattern, a linked calendar and "Delete all events" ask first. One event goes to the bin with Undo. A phone account's event still asks: it can't come back (family answer 36).
- **20 Dec, Calendars row:** the colour square with its tick takes the dot's place (one colour mark, as the outcome letter says). The tick is white on dark colours, near-black on light ones.
- **20 Dec, Send by QR:** the calendar goes as an .ics file through Transfer's Wi-Fi offer. The other phone brings it in as a new calendar.
- **20 Dec, screenshots:** Calendar still starts with screenshots blocked until asked (Core's private default); Privacy and security turns it off.
- Earlier decisions (16 and 17 Dec) are in git and the inbox card; none changed.
