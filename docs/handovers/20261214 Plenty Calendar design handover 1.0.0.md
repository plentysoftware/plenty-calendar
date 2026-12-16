20261214 · Plenty Calendar design handover · 1.0.0

# Plenty Calendar: design handover for the Rust rewrite

**For:** Claude Code, building Plenty Calendar again in Rust on Plenty Core. **From:** the Plenty Calendar design chat, 14 December 2026, after reading the repo (`main` at ffdb1da, 0.20.4, and `ci-results`: `screens-p3-calendar-0204/` and `walkthrough-p3-calendar-0204/`), the shared code it uses (`plenty-apps` 3c7eaa8), the Standard 2.4.0, the app layout sheet 1.0.0, the new-app starter 2.4.0, the Plenty Calculator design handover 1.0.0, Plenty Core's look changes 1.2.0 (`plenty-core/docs/UI-CHANGES.md`), Plenty Core's `plenty-ui` (Settings and icons), the rewrite handover 1.1.0 and the app's card. **Replaces:** `20261212 Plenty Calendar rewrite handover 1.1.0.md`; move that one to `9-Old/`.

Calendar is turn 9 of 14. Every app before it on Plenty Core set patterns this one copies (Calculator's Settings, tool screens and first open; To Do's and Warranty's full-screen form with one pinned Save; Weather's title exception). Where this handover and `plenty-ui` disagree, fix `plenty-ui` first (Standard §17 rule 9), not the app.

## Contents

1. Read this first
2. Decisions Declan made (14 December 2026)
3. The app: what stays the same
4. Today's app against the Standard: every difference and its fix
5. The screens
6. Settings
7. Calendars, sharing, links and sync: the rules
8. Notifications, widgets, tile, shortcuts and other apps
9. Data: what's kept, the takeover, import and export
10. Inventory: the definition of done
11. Crates
12. For Plenty Core and the Plenty Connect chat
13. Order of work
14. Checks
15. Still open
16. Pictures and where the files go

---

## 1. Read this first

- **Rules that never bend:** no Claude credit anywhere (no `Co-Authored-By`, no `Claude-Session`, nothing in commits, PRs, notes, files or comments); commits as `Declan Plenty <support@plentysoftware.org>`; hold new ideas and bugs in `docs/STATUS.md` under Held until Declan says "go"; plain Australian English, "people" never "users"; every document for Declan named `YYYYMMDD Title X.Y.Z` with the same as its first line; exact copy-paste commands with real values.
- **Outline first.** Before writing code, give Declan the rewrite outline (Standard §17 rule 7): what you'll build, in what order, the crates (§11), how long. Wait for his go. This handover is what the outline is built from.
- **Our own code.** Today's Kotlin (Fossify Calendar plus Plenty's layer) is a guide to what the app does. Don't copy it, or any other project's code, or Fossify's generated holiday files (§2). The RFC 5545 rules and the data on disk are facts, not code: the takeover must read today's database exactly (§9).
- **Android first.** No iPhone work, designs or documents.
- **Click-testing** is Declan's, on his Pixel 9a. Run every code check yourself, fully.
- **Pictures:** the mock-ups are in `4-Apps/Calendar/Designs/` (list in §16), drawn in the true black theme, the default, with Plenty Core's own Settings icons and Calendar's own icons (today's `cal_ic_*` drawables, converted with `plenty-core/tools/icons/convert.py --from <res/drawable> cal_ic_ <icons folder>`). Where a screen has no picture, today's app is the design, as §5 describes. Today's screenshots: `ci-results` › `screens-p3-calendar-0204/shots/` and `walkthrough-p3-calendar-0204/shots/`.

## 2. Decisions Declan made (14 December 2026)

| Decision | Why |
|---|---|
| **One Calendars screen.** The bar's Calendars button and Settings › Calendars both open the same full screen: back arrow, "Calendars", search, the five groups with tick boxes and ⋮, Show in other apps at the foot, **+ New calendar** (§5.6) | Today there's a slide-up panel over the month *and* a Settings page listing the same calendars. One screen is simpler, and it's built from pieces `plenty-ui` already has (Calculator's History is the same kind of screen); no slide-up sheet piece is needed. |
| **Five extras go into the rewrite release itself:** an **event details screen** (§5.8), a **Quick Settings tile "New event"** (§8.3), **new events last 1 hour** for new installs (§6.3), **"Moved to the bin · Undo"** after deleting (§5.8), and **Shifts** (§5.13, §6.4) | Declan's call, the same exception he made for Calculator, To Do, Weather and Warranty (Standard §19.6). Build and check everything today's app does first, then add these before release. The release note says both. |
| **Shifts** (Declan, 14 December 2026): save the hours you work often (a morning, afternoon, evening or night shift, or a roster block) and add them quickly | People on rosters add the same hours over and over. A saved shift is a named start and finish (overnight allowed) with its calendar, colour and reminder; **Add shifts** puts one or several on as many days as you tap, in one go. They become normal events, so everything else (sync, sharing, widgets, Show in other apps) works unchanged. |
| **The title is the date written the Standard's way, with the day:** "Monday 14 December 2026" (was "14th of December 2026") | Standard §6 writes dates as "9 December 2026". The title stays the date (not the view's name): Calendar's exception to the tab-name rule, like Weather's place name. |
| **Public holidays come from a published Rust crate**, worked out on the phone, not from Fossify's 208 generated files | Standard §17 "Our own code". Queensland's own days must be there (§11, test first). |
| The outline go covers the crates in §11 once they're tested on a real phone | Standard §17 "Our own code". |
| **Standing from earlier chats** (5 December 2026 and since) | Feels like Google Calendar, friendly the first time; top bar: the date, search, the cog (no "Calendar" title, filter or ⋮); bottom bar Calendars · the view (named after the view you're on) · + · Today · Menu; pop-up menus centred on screen; no side-sliding menus; calendar groups account, shared, linked, local, each calendar showing where it's kept; "Local calendars", never "Phone calendars"; a clear way to delete a calendar; bring in many .ics files at once; calendar links fetched by the server and shared with everyone by default, with a per-person choice; a view-only link for any calendar app; Home Assistant optional, one-way calendars explained with an ⓘ. |
| **Superseded by the layout sheet** | "Settings icons on rounded-square tiles" (5 December): the Standard's Settings rows now have plain icons tinted in the accent (layout sheet page 4, Plenty Core 14 December), so Calendar's rows look like every other app's. The centred header card keeps its accent tile. |

## 3. The app: what stays the same

- **Name:** Plenty Calendar · home screen "Calendar" · Quick Settings tile "New event"
- **App ID:** `org.plentysoftware.calendar` (debug `.debug`), the same release key (alias `plenty-maps`), so it updates in place.
- **Colours:** app #2E2A6B · accent #FF6B5B. **Icon:** `Designs/Plenty Calendar.svg`, unchanged (cream calendar, coral top, a "1" and a gold dot, on the app colour); keep the themed one-colour icon.
- **Version:** next after 0.20.4. Use **0.21.0 (beta)** unless Declan says otherwise. `VERSION_CODE` must go up.
- **Plenty Connect syncs:** calendars, events, calendar links (`calendars`, `events`, `links` on the server, unchanged: Standard §19.1).
- **Internet:** only the person's Plenty Connect server, and calendar links the person adds (https, or http on their own network; every address checked by Plenty Core's equivalent of `PlentyNet.safeToConnect`). Holidays are worked out on the phone. Nothing else.
- **Launcher:** opens as the phone's calendar app (`APP_CALENDAR` category); takes `text/calendar` files from other apps; opens at a time from other apps (`time/epoch`); takes "add event" and "edit event" from other apps (`INSERT`/`EDIT` on `vnd.android.cursor.item/event` and `.dir/event`).

## 4. Today's app against the Standard: every difference and its fix

| # | Where | Today | The rewrite |
|---|---|---|---|
| 1 | Top bar title | "9th of December 2026" | "Monday 14 December 2026" (§2). When it doesn't fit (small phone, largest text) it shortens to "Mon 14 Dec 2026", never cut off. Always today's date. |
| 2 | Search bar | "Search" | **"Search events"** (it says what it searches, layout sheet page 2). |
| 3 | Bottom bar | Five buttons, + raised in the middle; no button marked | The same five (Standard §18). The **view button carries the filled pill** (it's where you are), so the bar reads without colour. Labels wrap, never cut off. Needs a `plenty-ui` bar of actions with a centre + (§12). |
| 4 | Dates and times in views | US order: "December 9 (Wed)", "November 29 (Sun)", "04:00 PM", "08:00 AM" | Region format from Format: "Wednesday 9 December", "4:00 pm", "8 am" in the week's hour column. The first day of the week from Format (Monday in Australia). |
| 5 | Empty screens | "No items found." and "No upcoming events." in italics, an underlined link | One line and one accent button (layout sheet page 7): Month's day list "Nothing on this day." · **Add an event**; Agenda "Nothing coming up." · **Add an event**; search "No events match that." (no button). |
| 6 | Calendars panel | A slide-up panel, Show all / Hide all buttons, its own ⋮ dialog | The Calendars screen (§5.6). |
| 7 | A calendar's ⋮ | A centred dialog: Edit, Send a copy, Delete calendar, Cancel | The shared ⋮ menu (`PlentyMenu`: a card under the ⋮, Delete in red), then the shared delete dialog. |
| 8 | Event screen | Fossify's form: underlined boxes, a ✓ in the top bar, US dates | Tap an event: **event details** (§5.8). New and edit: the full-screen form with one **pinned Save** at the foot (§5.9), the shared text boxes, pickers and switches. Leaving with changes unsaved asks once. |
| 9 | Deleting an event | To the bin with no message | "Moved to the bin · Undo" (§2, Standard §5.3). |
| 10 | First open | Five steps: splash, Welcome, a privacy page ("I agree, carry on"), Bring in a backup?, Join your household server? | **One screen** (§5.11), as Calculator's, plus **Join Plenty Connect**. "Use Plenty Connect?" instead when the phone has already joined through another Plenty app. |
| 11 | Settings main page | A big "⚙ Settings" title on the plain background with its own search box; rows on filled accent tiles; no header card | Top bar "Settings" with the search bar in it, then the centred header card, then rows with plain accent icons (§6.1). |
| 12 | Settings sub-pages | Top bar has only a back arrow; header card, then the search box under it | The page's name and the search bar in the top bar; the header card under it (layout sheet page 5). |
| 13 | Settings › Calendars | Its own page listing every calendar, plus New calendar and Delete a calendar | Opens the Calendars screen (§2). Delete a calendar is each calendar's ⋮ › Delete calendar. |
| 14 | Settings › Views | Has a "Calendars" row (the same page again) | Gone (the Calendars row on the main page opens it). Nothing is lost. |
| 15 | Make it yours | "Light or dark: Follow phone" plus "True black in dark mode"; "Theme colour", "Accent colour", "Use the Plenty Apps colours"; "Widget colours" (Fossify's screen); "Style", "Corners", "Spacing"; Home Assistant colour | Plenty Core's page (look changes 1.2.0): **Widgets** at the top (Widget style, plus Calendar's "The list widget opens"), Theme (Light / Dark / True black; Follow phone shown only while carried over), App colour, Accent, Same colours in every Plenty app, Style, Corners, Spacing, Names under the tabs; then Calendar's **Home Assistant colour**. Each widget keeps its own see-through background (§8.2), as Weather did. On takeover, keep what the person had chosen. |
| 16 | Notifications | Its own rows plus "Notification sound and style" | The same rows; Android's notification settings last, as the shared page does. |
| 17 | Your data | Calendar files (.ics) section; "Delete every event" | Kept, on the shared page (§6.7). "Move to a new phone" becomes **"Transfer between devices"** with **Take a copy** and **Bring in a copy**; "Sync with your other phone" becomes **"Sync with another device"** (Plenty Core's words, 14 December). |
| 18 | Recycle bin | The shared Kotlin page | Plenty Core's: the sub-page style, **Bring it back** on each item, **Empty bin** in red at the bottom behind a dialog. |
| 19 | About | Fossify credited; credits ICSx⁵ and DAVx⁵ | Version (tap to copy) · Made by Plenty Software · GPL-3.0 · Source code · What's new · Credits · **Privacy last**. Credits: ICSx⁵ (the idea behind calendar links), DAVx⁵ (calendars from your own server), each crate (§11). No Fossify: none of its code or files are in the rewrite. |
| 20 | Bar menus | Centred cards with a small coloured "ADD" / "MENU" heading and icons on filled tiles | Centred, as Declan chose, but the shared list dialog: a title ("Add", "Menu", "View"), rows with accent icons and a short line where needed, **Cancel** outlined (§5.5). |
| 21 | Launcher icon colours | 20 coloured launcher aliases (`SplashActivity.Red` … `.Grey_black`) from Fossify's icon colours | The home-screen icon follows App colour through Plenty Core's shell. **Keep whichever alias is on at takeover working** so the icon and pinned shortcuts don't vanish (look changes 1.2.0: a rewritten app keeps its home-screen icon). |
| 22 | Words | "All-day", "Add another reminder", "No repetition", Fossify's toasts | "All day", "Add a reminder", "Doesn't repeat"; every message in plain words through `plenty-ui` (no raw errors). |

## 5. The screens

**The frame every screen shares:** the top bar in the app colour, edge to edge, curved bottom corners, behind the status bar; rounded cards on the plain background; the bottom bar on the five main views only; no light/dark toggle anywhere. Everything comes from `plenty-ui`. Nothing is typed into the app.

**The main views** (Month, Week, Day, Agenda, Year) share:
- **Top bar:** "Monday 14 December 2026" · Settings cog. **Search bar** "Search events".
- **Bottom bar** (§4 #3): **Calendars** (opens the Calendars screen) · **the view** (named and drawn for the view you're on; tap: the View menu; pill) · **+** (the Add menu) · **Today** (back to today in the view you're in) · **Menu**.
- Swipe left and right for the next and last month, week, day or year. Tap a day to see it; hold a time or a day to start a new event there.
- Events show in their calendar's colour (or their own), with dark or light text picked for contrast; tasks show with a tick box; past events and ticked tasks dimmed when those settings are on.

### 5.1 Month (`Designs/20261214 Plenty Calendar Month.png`)
- "December" (with the year when it isn't this year) between ‹ and ›; the weekday row (today's weekday in the accent); every day of the month with up to three event chips, "+2" when more; today filled in the accent; days of the next and last month muted.
- Week numbers and grid lines when those settings are on; weekends tinted when Highlight weekends is on.
- **The handle** at the bottom: drag or tap it for **Month with the day** (§5.2). Which of the two Month shows is remembered (today's `MONTHLY_VIEW` / `MONTHLY_DAILY_VIEW`).

### 5.2 Month with the day (`…Month with the day.png`)
- A smaller month (dots under days with events), the handle, then the chosen day: a small grey label "Today · Monday 14 December", then the day's events as cards (colour stripe, time or "All day", title, place or calendar). Tap a card: event details. Empty: §4 #5.

### 5.3 Week (`…Week.png`) and Day
- **Week:** the days across the top (today in the accent), an all-day row, then hours from **Start the day at**, events as coloured blocks, a line at the time now in the accent. When **Change how many days show** is on: pinch, or the slider at the foot ("7 days"), from 1 to 14 days. **Start the week with today** puts today first.
- **Day:** "Wednesday 9 December" between ‹ and ›, an all-day row, then the hours, the same blocks. (No picture: the Week picture with one column.)
- **All-night events at the top:** events that go past midnight show in the all-day row.

### 5.4 Agenda (`…Agenda.png`) and Year
- **Agenda:** from today on (plus past events from **Show past events from**), grouped under small grey labels ("Today · Monday 14 December", "Tomorrow · Tuesday 15 December", then "Thursday 17 December"), each event a card as in §5.2. Descriptions show when **Show descriptions** is on (in place of the place when **Description instead of place** is on).
- **Year:** "2026" between ‹ and ›, twelve small months three across, today marked; tap a month to open it in Month. (No picture: today's layout in the frame.)

### 5.5 The bar menus (`…Add menu.png`)
Centred shared list dialogs, over the dimmed view, each with Cancel:
- **Add:** New event · New task (only when **Tasks** is on) · **Add shifts** ("Your saved shifts, on as many days as you like") · New calendar ("On your account, shared, or on this phone") · Add a linked calendar ("A web link (.ics or webcal) kept up to date") · Bring in calendar files ("One .ics file or many at once").
- **View:** Day · Week · Month · Agenda · Year, each with its icon, the current one ticked.
- **Menu:** Go to date (not in Agenda) · Sync now (when there's a server, a phone account or a link) · Print (not in Month with the day) · Manage holidays · Add contact birthdays · Add contact anniversaries.

### 5.6 Calendars (`…Calendars.png`)
Opens from the bar and from Settings › Calendars.
- **Top bar:** back arrow · "Calendars" · ⋮ (**Show all** · **Hide all** · **Refresh linked calendars** · **Phone accounts**) · search bar "Search calendars".
- **Groups**, each a small grey label (with a grey note on the right where it helps) and a card: **Account calendars** (on your Plenty Connect account, and phone accounts such as DAVx⁵) · **Shared calendars** (yours you share, and others' shared with you) · **Linked calendars** ("Read only") · **Home Assistant** (only when there are any) · **Local calendars** ("On this phone only").
- **Each calendar:** its colour dot, name, where it's kept (today's words, `CalendarStatus`: "Synced", "Synced · shared with %1$s", "Not synced yet", "On this phone · not connected to a server", "On this phone only · not backed up", "Yours, from another of your phones", "%1$s's · you can edit", "%1$s's · view only", "Home Assistant · you can edit / view only", "Link · this phone only", "Link · shared by %1$s", "Synced with %1$s"), a **tick box** (show or hide it in the views; 48dp) and **⋮** (`PlentyMenu`): **Edit** (name, colour and sharing) · **Link settings** (linked ones) · **Send a copy** (every event in it, once, to someone: QR code, Wi-Fi or another app) · **Delete calendar** (red).
- **Delete:** the shared dialog "Delete Footy?" · "The calendar and every event in it go to the recycle bin for 30 days, so you can bring them back. If it's on your server, it goes from every phone it syncs to." · **Delete calendar** / Cancel. Then "Moved to the bin · Undo".
- **Notes** under groups where they help (today's words): no calendars shared yet; join Plenty Connect first (with a Plenty Connect row); linked calendars are read only; local calendars stay on this phone.
- **Other apps** (label) · **Show in other apps** (switch, ⓘ; line "A read-only copy for Plenty Clock, widgets and other apps"; off by default) (§8.4).
- **+ New calendar** at the bottom right in the accent (the screen's one main action; labelled, because Declan asked for a more visible New calendar).
- **Search** matches names and where they're kept. "No calendars match that."

### 5.7 New calendar and Edit (dialogs, as today)
- **New calendar:** Title · Colour (the shared colour picker with a colour wheel) · **Where it's kept and who sees it**: **On your account** (default; "Backed up to your Plenty Connect server once you join one. Only you see it.") · **Shared with family** ("On your account, and shared with the people you pick. You stay the owner.") · **This phone only** (in red words: "Not backed up or synced, and can't be shared. If you lose this phone, it's gone. Not recommended."). Add / Cancel.
- **Edit:** the same, plus sharing (the household, or chosen people, each **can edit** or **view only**, with the ⓘ saying edit means add, change and delete) and **Link for any calendar app** (§7.3).
- **Add a linked calendar:** Calendar link ("https://… or webcal://…") · Name (optional) · Next; then, when the server takes links, **Share with family** (recommended) or **Just this phone**; on this phone, its colour. Today's words (`cl_*`).

### 5.8 Event details (new) (`…Event details.png`)
Tapping an event (in any view, search or a widget) opens it, as Google Calendar does:
- **Top bar:** back arrow · the event's name · **Edit** (pencil) · ⋮ (**Duplicate** · **Send a copy** · **Delete**, red). Read-only events (linked, view-only shared, read-only Home Assistant) show no pencil and no Delete; an ⓘ line says why ("Shared with you to view. Ask Sam if something needs changing.").
- A colour stripe beside the date and time ("Tuesday 15 December 2026", "4:00 – 5:00 pm", or "All day"; time zone when it's not the phone's).
- Cards, each only when there's something: **Place** (tap: open in a maps app through the share/open chooser) · **Repeat** ("Every week on Tuesday", "Doesn't repeat") · **Reminders** · **People invited** (phone-account calendars) · **Calendar** (dot, name, where it's kept) · **Description** (links tappable).
- **Tasks** show a big **Mark as done** / **Mark as not done** button in the accent at the foot.
- **Delete** of a repeating event asks: **This event** · **This and the ones after** · **Every one**. Then "Moved to the bin · Undo".

### 5.9 New event and edit (`…New event.png`)
A full screen with one pinned **Save** at the foot (the To Do and Warranty pattern).
- **Top bar:** back arrow · "New event" (or "Change event", "New task", "Change task").
- **Title** box at the top (keyboard up on open).
- **When:** All day (switch) · start date and time · end date and time (region formats; the shared date and time pickers) · **Time zone** (only when the setting is on; a searchable list).
- **Repeat:** "Doesn't repeat" › the shared picker: Doesn't repeat · Every day · Every week · Every month · Every year · Custom (every N days, weeks, months or years; on chosen weekdays; monthly on the same day, the same weekday ("the second Tuesday") or the last day; until a date, a number of times, or forever).
- **Reminders:** up to three ("10 minutes before" with ×), **Add a reminder**; on phone-account calendars each can be a notification or an email.
- **Calendar** (dot, name, where it's kept ›; writable calendars only) · **Colour** ("Calendar's", or its own).
- **Place** (typed; the app never uses the phone's location) · **Description**.
- **Phone-account calendars only:** People invited · Status (Confirmed / Tentative / Cancelled) · Show me as (Busy / Free) · Privacy (Default / Private / Public).
- **Tasks:** title, description, all day, date and time, reminders, repeat, colour (no end, place or people).
- Save checks: a title or a place; the end after the start ("The end is before the start. Change one of them."). Saved: "Saved". Back with changes: "Leave without saving?" · **Leave** / Keep editing.

### 5.10 Search
Typing in "Search events" turns the screen into results (the bottom bar hides with the keyboard): cards grouped by day, as Agenda, newest first after today. Matches title, place and description. "No events match that." Back or clearing the box returns to the view.

### 5.11 First open (one screen) (`…First open.png`)
- The icon, "Plenty Calendar", and: "Your calendars stay on this phone. Nothing is sent anywhere unless you choose Plenty Connect, a phone account or a calendar link, and there are no ads or tracking."
- **Start fresh** (main, accent) · **Bring in a backup** (outlined) · **Join Plenty Connect** (outlined, with the one-colour Plenty Connect logo) · "Read the privacy policy" (opens https://apps.plentysoftware.org/privacy/ in the browser and stays here).
- Already joined through another Plenty app: **Use Plenty Connect?** with the household's name instead of Join.
- Then straight to Month. Nothing else is asked: notifications are asked for at the first reminder; calendars and contacts permissions when Phone accounts, Show in other apps or birthdays are first used.

### 5.12 Other screens (no pictures; the frame and today's content)
- **Snooze** (from a reminder): the shared picker of snooze times.
- **Manage holidays:** a sub-screen: search "Search countries", the country list (the phone's region first), then for the chosen country **Public holidays** · **Regional holidays** (pick the state or region: Queensland, …) · **Other days** (Mother's Day, Father's Day…) with tick boxes, and **Holiday reminders**. Saved as local calendars ("Holidays · Queensland"). The first time, today's short notice of what it does.
- **Add contact birthdays / anniversaries:** asks for contacts permission with a plain reason; adds them to the local "Birthdays" / "Anniversaries" calendars; "Added 12 birthdays" / "No new birthdays" / "No birthdays in your contacts".
- **Go to date:** the shared date picker.
- **Print:** prints the view on screen through Android's print screen (§12).
- **Bring in calendar files:** pick one or many; for each file, what will come in ("Footy fixtures.ics · 38 events") and which calendar it goes to (a new one named after the file, or one you pick); a password when the file is locked.

### 5.13 Add shifts (new) (`…Add shifts.png`)
Opens from + › Add shifts, the "Add shifts" icon shortcut, and holding a day › Add a shift.
- **Top bar:** back arrow · "Add shifts".
- "Pick a shift, then tap the days" (small grey label), then the saved shifts as tiles two across (colour dot, name, hours "10:00 pm – 6:30 am"); the picked one outlined in the accent with a tick. **+ New shift** under them (the shift form, below). "Goes in: Work roster" on the right (tap: pick another writable calendar for this time).
- **The month** (‹ ›, the region's first day of the week): tap a day to put the picked shift on it (the day fills in the shift's colour with its name); tap again to take it off; pick another shift and tap other days. Several months can be filled before adding. Days that already have a shift in the shift calendar show it, muted, so doubles are easy to see.
- **Add 6 shifts** (pinned at the foot, the count live; "Add 1 shift"). Adds them as events, then "Added 6 shifts · Undo" and back to the view on the first day added.
- **Empty (no shifts yet):** "Save the hours you work often, then add them to many days at once." · **New shift**, and a second button **Start with the usual four**, which saves Morning 6:00 am – 2:30 pm, Afternoon 2:00 – 10:30 pm, Evening 5:00 – 11:00 pm and Night 10:00 pm – 6:30 am for the person to change.
- **The shift form** (full screen, pinned Save, as §5.9): Name · Starts · Finishes (a finish before the start means the next day: "Finishes the next day") · Unpaid break (minutes, optional, shown in the event's description as "30 min break") · Calendar (default: Settings › Shifts › Calendar for shifts) · Colour (own, or the calendar's) · Reminder (default: Settings › Shifts › Reminder for shifts) · Place (optional). Delete is in the shift's ⋮ on the Shifts page (deleting a shift never touches events already added).
- **What gets added:** one event per day, titled with the shift's name, from the start to the finish (the next day for overnight ones), in the chosen calendar and colour, with the reminder and place; marked as made from that shift (a `shift` id in the event, kept by the server like any field it doesn't know) so the Shifts page can say "Used 24 times" and a later "change every future Morning shift" is possible. Changing a saved shift doesn't change events already added.

## 6. Settings

### 6.1 The main page (`Designs/20261214 Plenty Calendar Settings main page.png`)
Built by `plenty-ui`'s shared main page, in the fixed order. Top bar: back arrow, "Settings", search bar "Search settings". Header card: the calendar icon on the accent tile, **Plenty Calendar**, "Your calendars, where they're kept in step, and how Plenty Calendar looks and works". No words under rows; plain accent icons; › on rows that open a page.

1. **Plenty Connect** · **Other ways to sync**
2. **Your data · Backups · Recycle bin**
3. **Calendar** (label): **Calendars** (opens the Calendars screen) · **Phone accounts** · **New events and lists** · **Shifts** (new) · **Views**
4. **Notifications**
5. **Permissions**
6. **Look and feel** (label): **Make it yours · Accessibility · Language and region · Format**
7. **Privacy and security**
8. ~~Advanced~~: none
9. **Help and About** (label): **Help · Send feedback · About**

Icons: Plenty Core's for the shared rows (plenty-connect, sync, data, backup, bin, bell, shield, palette, accessibility, language, format, lock, help, feedback, about); Calendar's own converted ones for its rows (calendars, person for Phone accounts, event_new, view_month), and Plenty Core's clock for Shifts.

### 6.2 Phone accounts
Header: person icon · "Phone accounts" · "Calendars from DAVx⁵, Google and other accounts on this phone. They sync through their own apps; Plenty Calendar shows them and changes them, and never sends them anywhere else."

| Section | Row | Values · default | Key |
|---|---|---|---|
| — | Show calendars from phone accounts | switch · **off** · ⓘ (today's) | `caldav_sync` |
| | Which calendars | the shared picker with tick boxes; shown when on | `caldav_synced_calendar_ids` (`phoneOnly`) |
| | Pull down to refresh | switch · **off**; shown when on | `pull_to_refresh` |
| DAVx⁵ | note (today's) · **Open DAVx⁵** or **Get DAVx⁵ (free on F-Droid)** | — | — |
| Other accounts | **Add an account** (Android's add-account screen) | — | — |

### 6.3 New events and lists (`…Settings New events and lists.png`)
Header: event_new · "New events and lists" · "What a new event starts with, and how lists of events look".

| Section | Row | Values · default | Key |
|---|---|---|---|
| New events | Calendar for new events | Last used one, or any writable calendar · **Last used one** | `default_event_type_id` (−1 = last used; `phoneOnly`) |
| | Starts at | Now / Next full hour / a time · **Next full hour** | `default_start_time` |
| | Lasts | a duration · **1 hour** for new installs (was 0 minutes; §2); a person's own choice carries over | `default_duration` (minutes) |
| | Time zone for each event | switch · **off** · ⓘ | `allow_changing_time_zones` |
| | Tasks | switch · **on** · ⓘ | `allow_creating_tasks` |
| Lists of events | Show past events from | Never, or a time back · **1 day** | `display_past_events` (minutes) |
| | Dim past events | switch · **on** | `dim_past_events` |
| | Dim ticked tasks | switch · **on** | `dim_completed_tasks` |
| | Show descriptions | switch · **on** | `display_description` |
| | Description instead of place | switch · **off** · ⓘ; shown when Show descriptions is on | `replace_description` |

### 6.4 Shifts (new) (`…Settings Shifts.png`)
Header: clock · "Shifts" · "Hours you work often, saved so you can add them to many days at once".
- The saved shifts in a card (colour dot, name, hours; ⋮: Change · Delete (red, behind a dialog: "Delete the Morning shift? Shifts already on your calendar stay.")). Hold to reorder.
- **Calendar for shifts** (a writable calendar · default: the last one used for shifts, otherwise the calendar for new events; key `shift_calendar`, `phoneOnly` like the other calendar ids) · **Reminder for shifts** (Off or a time before · **Off**; key `shift_reminder`).
- **+ New shift** at the bottom right in the accent.
- The saved shifts themselves are the person's things, not settings: kept as `shifts` (JSON list `[{id, name, start "HH:MM", end "HH:MM", breakMinutes, calendar, colour, reminder, place}]`), up to 30.

### 6.5 Views (`…Settings Views.png`)
Header: view_month · "Views" · "The day, week and month views, and the text size in them".

| Section | Row | Values · default | Key |
|---|---|---|---|
| — | Text size in views | Small / Medium / Large / Extra large · **Medium** | `font_size` |
| | Highlight weekends | switch · **off** | `highlight_weekends` |
| | Weekend colour | the shared colour picker; shown when on | `highlight_weekends_color` |
| Week and day views | Start the day at | midnight to 4 pm · **7 am** | `start_weekly_at` |
| | Start the week with today | switch · **off** | `start_week_with_current_day` |
| | Change how many days show | switch · **on** · ⓘ | `allow_customise_day_count` (and `weekly_view_days`, default 7) |
| | All-night events at the top | switch · **on** · ⓘ | `show_midnight_spanning_events_at_top` |
| Month view | Week numbers | switch · **off** | `week_numbers` |
| | Grid lines | switch · **off** | `show_grid` |

The view open (`view`) and Month's choice of full month or month with the day are remembered, on this phone (`phoneOnly`).

### 6.6 Notifications
Header: bell · "Notifications" · "The reminders new events get, and how a reminder goes off".

| Section | Row | Values · default | Key |
|---|---|---|---|
| New events | Same as the last event | switch · **on** · ⓘ | `use_previous_event_reminders` |
| | First reminder · Second reminder · Third reminder | Off or a time before · **10 minutes** · Off · Off; shown when Same as the last event is off | `default_reminder_1/2/3` |
| When a reminder goes off | Plays as | Alarm / Ringtone / Notifications / System · **Notifications** · ⓘ | `reminder_audio_stream` |
| | Vibrate | switch · **off** | `vibrate` |
| | Keep ringing | switch · **off** · ⓘ | `loop_reminders` |
| | Always snooze the same time | switch · **on** · ⓘ | `use_same_snooze` |
| | Snooze for | a time · **10 minutes**; shown when on | `snooze_time` |
| Android | Notification sound and style | opens Android's settings for the app (last) | — |

The Plenty Connect admin's household defaults apply (Standard §8); each person's changes are their own.

### 6.7 The shared pages, as they apply here
- **Plenty Connect:** the shared page. What syncs: "Calendars and events on this phone"; the sync problems list names a calendar or event the server didn't keep and says why, plus how many more (today's 0.20.1 behaviour).
- **Other ways to sync:** **Sync with another device** (pair by QR code; calendars, events and links; files none) and **Sync through a folder**.
- **Your data:** Choose what to export (tick boxes: **Calendars and events · Linked calendars · Shifts · Settings · Plenty Connect details**) · Choose what to import · **Transfer between devices** · **Calendar files (.ics):** Save events to a file (pick calendars, events and/or tasks, past ones or not; offer a password) · Bring in calendar files (one or many) · **On this phone:** What's stored · Reset all settings (red) · **Delete every event** (red; to the bin; today's words).
- **Backups:** Plenty Core's scheduled backups: daily or weekly to a folder the person picks, locked with the backup password, the newest 8 kept, an optional locked copy on Plenty Connect. Today's "Back up events automatically" and its folder carry across.
- **Recycle bin:** deleted events (one, or "Every event" as one entry), deleted calendars with their events, each brought back whole. 30 days.
- **Permissions:** Notifications · Alarms and reminders (exact alarms, for reminders on time) · Calendar (phone accounts, Show in other apps) · Contacts (birthdays, anniversaries, inviting people) · Camera (scanning a code to pair or join). Each with today's plain reason (`cp_why_*`); Android's app settings last.
- **Make it yours:** §4 #15.
- **Accessibility, Language and region, Format:** shared. Format's date format, 12/24-hour and first day of the week drive every view.
- **Privacy and security:** App lock · Hide from screenshots · **Going online:** what the app talks to (your server, the links you add) · Our promise.
- **Help:** the repo's `#help`. **Send feedback:** shared. **About:** §4 #19.

## 7. Calendars, sharing, links and sync: the rules

These are today's behaviours; keep every one.

### 7.1 Where a calendar is kept
- **On your account** (default once joined): synced to Plenty Connect, private to you until shared. **Shared**: household, or chosen people each **can edit** or **view only**. **This phone only** (local): never sent, not backed up.
- Others' calendars shared with you show as their own calendars, named "Work · Sam". Edits on a can-edit calendar go to everyone it's shared with. Calendars from your other phones show as "Yours, from another of your phones".
- **Deleting a calendar takes its events to the recycle bin too**; on the server it goes from every phone.
- Not joined: every calendar is local, with the note to join.

### 7.2 Linked calendars
- **On this phone:** fetched by the phone every hour, day (default) or week ("Fetch it"); Last fetched ("38 events · fetched 2 h ago", "Not fetched yet", "Couldn't fetch: …"); Refresh now; Share with family (when the server takes links; moves it to the server); Remove this link (red; its calendar and events go).
- **On the server** (the `links` feature): the server fetches it for everyone (view only); added for the household by an admin (`owner: household`), otherwise yours; Refresh now; Fetch it (hourly/daily/weekly); Who sees it (Everyone / Just me) for your own; Remove (red). Only whoever added it, or an admin for the household's, can change it.
- **Non-admins can't link to private addresses** (the server says so); **every fetch from the phone goes through the safe-address check**; .ics or webcal only ("That doesn't look like a web address. It should start with https:// or webcal://"; "That address didn't give a calendar. Check the link is an .ics or webcal link.").

### 7.3 Link for any calendar app
From a calendar's Edit: **Make a link** (view only, for Google Calendar, Apple Calendar or any app); Copy the link · Send the link · Make a new link (the old one stops) · Turn the link off; the words when the server has no away-from-home address (`cs_link_home_only`). Through the server's public view-only link feature.

### 7.4 Home Assistant
Through Plenty Connect only. Each Home Assistant calendar shows **Two-way** or **View only** (decided by Home Assistant, explained in the ⓘ, today's `ch_ha_info` / `ch_ha_read_only`). Home Assistant calendars have their own colour (Make it yours › Home Assistant colour).

### 7.5 The server records (unchanged, Standard §19.1)
- `calendars` and `events` collections, `links` for server links; `hello.features` names: `links`, `feed-expiry` (check features, never version numbers).
- An event record: `{ calendar, title, start, end, allDay, tz, location, notes, reminders, repeatRule, repeatInterval, repeatLimit, … }`. **All-day events go to the server as midnight UTC**, the last day included (the shared calendar bridge writes the same). Keep fields you don't understand; `null` clears.
- **Other Plenty apps add events straight to the person's own private calendar on the server** (Wallet, Warranty, Recipes, Clock, through the shared calendar bridge); Calendar picks them up on its next sync. This must keep working unchanged.

### 7.6 Phone accounts (DAVx⁵, Google and others)
Read and written through Android's calendar store (the shell, §12): both ways, through their own account's sync; never sent anywhere else. Reminders on these calendars can be notification or email; attendees, status, availability and access level are kept.

## 8. Notifications, widgets, tile, shortcuts and other apps

### 8.1 Notifications
- **Reminder:** the event's title, time and place; tap opens event details; **Snooze** (the same time, or asks, per the setting); tasks add **Mark as done**. Plays on the chosen stream, vibrates and keeps ringing per the settings. On time through exact alarms; set again after a restart, an update, a time or time zone change.
- **Syncing** problems show on the Plenty Connect page, not as notifications.

### 8.2 Widgets (shell, Kotlin)
Keep all three, their ids and every placed widget (look changes 1.2.0: a rewritten app keeps its widgets):
- **Month** (`MyWidgetMonthlyProvider`): the month with events; tap a day to open it.
- **List** (`MyWidgetListProvider`): upcoming events; tap opens the event; the header opens the view chosen in **The list widget opens** (Day / Week / Month / Month with the day / Year / List / The last view · default **Day**; key `list_widget_view_to_open`).
- **Date** (`MyWidgetDateProvider`): today's date.
- Each follows **Widget style** (Match the app / Light / Dark), and keeps its own see-through background from its set-up screen (as Weather).

### 8.3 Tile and shortcuts
- **Quick Settings tile (new):** "New event", opens the new event form.
- **Icon shortcuts:** **New event** · **New task** (when Tasks is on) · **Add shifts** (new; when at least one shift is saved; id `add_shifts`). Keep the ids `new_event` and `new_task` so pinned shortcuts keep working.

### 8.4 Show in other apps (the calendar bridge for other apps)
- **Off until turned on.** When on: a read-only copy of every calendar (holidays as all-day events too) in Android's calendar store, under its own account, so Plenty Clock, widgets and other apps can see them. Asks for the calendar permission first ("Turned on" / "Needs the calendar permission").
- Off: the copy is removed from Android's store.
- A settings file from another phone never changes which calendars show or turns this on (today's click-test: "A settings file from another phone doesn't change which calendars show").

### 8.5 From other apps
- An .ics file opened from another app: **Bring in calendar files** for that file.
- "Add event" / "Edit event" from another app (title, times, place, description filled in): the new event form.
- "Open at a time": the view at that time.

## 9. Data: what's kept, the takeover, import and export

**What today's app keeps** (the takeover reads these once, checks them, and moves them into Plenty Core's store):

| Where | Holds | Kept? |
|---|---|---|
| Room database `events.db` (version 11), table `events` | `id, start_ts, end_ts, title, location, description, reminder_1/2/3_minutes, reminder_1/2/3_type, repeat_interval, repeat_rule, repeat_limit, repetition_exceptions, attendees, import_id, time_zone, flags, event_type (the calendar), parent_id, last_updated, source, availability, access_level, color, type (event or task), status` | Yes, every field, every row (tasks too). Exceptions to repeats, all-day flags and time zones exactly. |
| table `event_types` (the calendars) | `id, title, color, caldav_calendar_id, caldav_display_name, caldav_email, type` | Yes |
| table `tasks` | ticked state of tasks (per day for repeating ones) | Yes |
| table `widgets` | each placed widget's settings | This phone's own; carried across |
| Fossify's shared Prefs file (`MAIN_FILE`) | the settings in §6 (keys as listed) and Make it yours | Settings: yes. This phone's calendar numbers, paths, sound and backup times stay `phoneOnly` (today's 0.20.1 list) |
| `plenty_calendar_household` prefs | shares, local-only calendars, mirrors, Home Assistant capabilities, server colours, what's been seen, server features, `all_day_utc_v10` | Yes (they keep sync and sharing right without a full resync) |
| `CalendarLinks` | this phone's links: id, name, url, colour, every, fetched, problem, events | Yes |
| `AndroidCalendars` | Show in other apps: on or off, and the account and calendar ids in Android's store | Yes: take over the same account, don't make a second copy |
| Shared bin entries | kinds `event` (one event), `events` (every event) and the calendar delete kinds | Plenty Core's bin takeover; keep these kinds so old entries can be brought back |
| Holiday calendars | local calendars made by Manage holidays (`source` marks them) | Kept as they are; refreshed later by the crate (§11), matched by date and name so nothing doubles up |

- **The takeover must not resync from scratch** or make doubles: Plenty Connect record ids and the mirror maps carry across, so the first sync after the update changes nothing.
- **Shifts sync:** the saved shifts travel to the person's other phones and come back on a new phone: as private records on Plenty Connect (§12, Plenty Connect chat item 6), through Sync with another device and the folder, in backups and Transfer between devices. They're new, so the takeover has none to read.
- **Formats:** .ics in and out (RFC 5545: VEVENT and VTODO, RRULE, EXDATE, VALARM, VTIMEZONE; many files at once; locked with a password when chosen); the app's own full export (Plenty Core's, with the tick boxes above); the settings file (shared readable JSON).
- **Import checks every entry,** never crashes on a bad file, and says what it added ("Added 38 events to Footy fixtures"). Old exports must import into the new app, and new .ics files into 0.20.4.
- **Limits:** a link's file up to 10 MB; repeats expanded only for the range on screen (never a forever list).

## 10. Inventory: the definition of done

Copy this into `docs/REWRITE.md` and tick each one off against the new app.

**Screens:** Add shifts · the shift form · Settings › Shifts · Month · Month with the day · Week · Day · Agenda · Year · search results · Calendars · New calendar · Edit calendar · Add a linked calendar · Link settings (phone and server) · Link for any calendar app · event details · New event / Change event · New task / Change task · Time zone list · the Add, View and Menu dialogs · Go to date · Manage holidays · birthdays and anniversaries · Print · Bring in calendar files · Snooze · First open · Settings and every page in §6 · Recycle bin · the three widget set-up screens.

**Features (from the website listing, checked against the code):**
- [ ] The bottom bar: Calendars, the view (Day, Week, Month, Agenda, Year), + (event, task, calendar, linked calendar, files), Today, Menu (go to date, sync now, print, holidays, contact birthdays and anniversaries)
- [ ] The whole month, swipe to the next, the handle for the smaller month with the day's events
- [ ] Every calendar: your server, this phone, DAVx⁵ and other phone accounts, side by side in their colours, each saying where it's kept; tick to show or hide; edit, share, send a copy, delete (to the bin for 30 days)
- [ ] Linked calendars (school terms, sport, holidays), built in; Share with family hands a link to the server
- [ ] Household calendars: share with the household or chosen people (edit or view only); others' in your colour; a view-only link for any calendar app
- [ ] Home Assistant calendars, two-way where Home Assistant allows
- [ ] Up to three reminders per event, repeating events, tasks
- [ ] Import and export .ics, many files at once, password-protected if you like
- [ ] Sync with another device (QR, Wi-Fi, encrypted, no server) or through a folder
- [ ] Show in other apps (off until turned on)
- [ ] Holidays for every country the crate has, with regions; contact birthdays and anniversaries
- [ ] Widgets (month, list, date) and two shortcuts
- [ ] Opens .ics files, "add event" and "open at a time" from other apps; other Plenty apps' events arrive through the server
- [ ] Every Plenty app's shared parts: connect, data, look, privacy, tinker (Standard §8 to §11)
- [ ] **New:** event details · Quick Settings tile "New event" · new events last 1 hour (new installs) · "Moved to the bin · Undo" · Shifts (save, Add shifts, Settings › Shifts, the shortcut)

**Permissions:** notifications; exact alarms; boot completed; vibrate; wake lock; internet and network state; calendar (read, write); contacts (read); the camera only to scan a code. Nothing else.

**Notifications:** reminders (with Snooze; Mark as done for tasks).

## 11. Crates

Candidates. Test each on the Pixel 9a, run `cargo deny`, credit each in About and the README, and name them in the outline.

| Job | Crate | Licence | Notes |
|---|---|---|---|
| Reading and writing .ics (and webcal links) | `icalendar` with its `parser` feature | MIT or Apache-2.0 | Builder and parser for RFC 5545; brings `rrule`. Check it reads every file in today's test fixtures, Google and Apple exports, and Radicale backups (Declan's old calendars). If parsing falls short, `ical` (Apache-2.0) as the reader and `icalendar` as the writer. Pure Rust. |
| Repeat rules | `rrule` | MIT or Apache-2.0 | RRULE, RDATE, EXDATE, time zones (chrono-tz, the IANA list). Expand only the range on screen; its validation limits on. Test vectors: every repeat Fossify's form can make, and today's stored `repeat_rule` / `repeat_interval` / `repeat_limit` combinations, against 0.20.4's own expansion. |
| Dates and time zones | `chrono` and `chrono-tz` (what `rrule` uses) | MIT or Apache-2.0 | Calculator uses `jiff`. One date library in the app is better: if `rrule` and `icalendar` need chrono, use chrono here and convert at the edges; say which in the outline. |
| Public holidays | a holiday crate: first try spatie's `holidays-rust` port (MIT); otherwise one built from python-holidays data | MIT | Worked out on the phone, every year, every country it has, with regions. **Check Queensland's days** (including the Show holidays it has, the Boxing Day extra day in 2026, and the Royal Queen's Birthday in October) against the Queensland Government's list before choosing; note any country Fossify had that the crate lacks. |
| Fetching links over https | Plenty Core's network piece (`ureq` with `rustls`) | MIT or Apache-2.0 | Redirects followed safely; 10 MB cap; the safe-address check; webcal:// becomes https://. |
| JSON (settings, takeover, export) | `serde`, `serde_json` | MIT or Apache-2.0 | Already in Plenty Core. |
| Reading today's database | Plenty Core's SQLite piece (`rusqlite`) | MIT | For the takeover only. |

## 12. For Plenty Core and the Plenty Connect chat

**Plenty Core first (Standard §17 rule 9), because other apps need them too:**
1. `plenty-ui` **bar of actions**: a bottom bar whose items are buttons (not tabs), with a raised **+** in the centre and one item carrying the pill (Calendar's view button). Files' action bars may share it.
2. `plenty-ui` **calendar pieces**: month grid, week/day time grid with blocks and the now line, agenda list, year grid; the date and time pickers in the region's formats; a repeat picker (also for To Do and Clock); the colour picker with a colour wheel.
3. **Shell: Android's calendar store** (`CalendarContract`): read and write phone-account calendars both ways, and keep Calendar's own read-only account for Show in other apps; one bridge, as the Standard's shell list allows (content providers, system roles). Clock reads it too.
4. **Shell: contacts read** for birthdays and anniversaries (Talk needs contacts too).
5. **Shell: print** (Android's print screen) for a rendered view. Not on the Standard's shell list: **needs Declan's yes** (it's Android's own screen, like the share sheet).
6. **Shell: reminders**: exact alarms set again after restart, update and time or time-zone changes; notification actions Snooze and Mark as done (Clock's alarms likely built most of this: reuse, don't copy).
7. **Widgets** with list content (the List widget) through `plenty_shell::widget`.
8. **Takeover:** read a Room database and Fossify's Prefs file, and keep a launcher alias on (§4 #21).

**For the Plenty Connect chat** (it owns the Standard, the layout sheet and the listings):
1. Standard §5.1: Calendar's title is the date ("Monday 14 December 2026"), an exception to "the tab's name", like Weather's place name.
2. Standard §5.1 and layout sheet pages 2 and 3: a bottom bar of actions with + in the centre (Calendar), the view button with the pill; add Calendar to the sheet's family table.
3. Standard §17 shell list: print, if Declan says yes (§12 item 5).
4. Standard §19.6: note Declan's exception for Plenty Calendar (five extras in the rewrite release).
5. `apps.py` and the website listing: event details, Shifts, the "New event" tile, and the new holiday source when 0.21.0 is released; "Sync with another device" and "Transfer between devices" in the listing's words.
6. **Server:** the saved shifts need a home. Recommended: a private `shifts` record kind inside the existing `calendars` collection (`kind: "shift"`, one record per shift, id `<personId>.shift.<id>`, owner-only, never shared), so no new collection is needed and old phones ignore it (records keep fields and kinds they don't understand). If the server refuses unknown kinds in `calendars`, add a `hello.features` name `shifts` and the kind on the server; until then shifts stay on the phone and travel only through backups, Sync with another device and Transfer between devices, with the usual "Your Plenty Connect server needs an update" line on the Shifts page. Nothing else changes: protocol v1, `calendars`, `events`, `links`, `feed-expiry` and the public link feature stay as they are. Protocol v1, `calendars`, `events`, `links`, `feed-expiry` and the public link feature stay as they are.

## 13. Order of work

1. **Outline** to Declan (crates tested, order, time); wait for go.
2. **Plenty Core gaps** in §12 first, each with tests, in a new Plenty Core release.
3. **The engine:** events, calendars, tasks, repeats (`rrule`), time zones, all-day rules (midnight UTC on the server), reminders' times; test vectors against 0.20.4.
4. **.ics in and out**, many files, passwords; links (phone and server).
5. **The views:** Month, Month with the day, Week, Day, Agenda, Year, search; the bar and its menus.
6. **Calendars screen**, New calendar, Edit, sharing, Link for any calendar app.
7. **New event / task form** and **event details**.
8. **Sync:** Plenty Connect (records, shares, links, Home Assistant, the problems list), Sync with another device, folder sync; the household check.
9. **Phone accounts** and **Show in other apps** (shell); birthdays and anniversaries; holidays (crate).
10. **Settings**, every page in §6.
11. **Data:** the takeover (§9), export and import both ways, Backups, Transfer between devices.
12. **Shell:** reminders and notifications, widgets, shortcuts, print, the ways in from other apps.
13. **Check against the inventory (§10)** with every check green, before any extra.
14. **The extras:** event details is part of step 7 but its Duplicate and the three-choice delete are checked here; the tile; 1 hour for new installs; Undo after deleting; **Shifts** (the form, Add shifts, Settings › Shifts, the shortcut, sync).
15. **Release 0.21.0 (beta)** when every check passes. Release note: "Rewritten in Rust on Plenty Core. Everything is where it was. Tap an event to see it before changing it, add an event from the Quick Settings tile, undo a delete straight away, and save your shifts to add a whole roster in a few taps. New events now last an hour to start with." Then the wrap-up, STATUS and the card.

## 14. Checks

- **Unit tests** for the engine: shifts (overnight shifts end the next day; a shift added across a daylight-saving change in another zone keeps its local times; Add shifts makes exactly one event per tapped day; Undo takes them all away), repeats (every rule the form makes, exceptions, time zones, daylight saving in other zones), all-day across time zones, reminders' times, .ics round trips (in, out, in again: nothing lost), link fetching (bad addresses, private addresses refused, too big), holidays (Queensland 2026 and 2027 against the government list), the takeover, import and export (old files in, new files read by 0.20.4's rules).
- **Build, screens** (all six: phone, small phone, tablet, sideways, large text, dim dark); read every screenshot (a whole app rewritten). The title shortens, never cuts off (§4 #1).
- **Household check**, debug and release: an old phone's calendars and events come back; shared calendars arrive in their owners' names; a view-only one can't be changed; a server link shows on every phone; a work phone's stay its own; an event another Plenty app adds through the bridge appears.
- **Takeover test:** install 0.20.4, join a test server, add calendars of every kind (account, shared both ways, linked on the phone and on the server, Home Assistant, local, a phone account, holidays, birthdays), events with repeats and exceptions and three reminders, tasks ticked on some days, a widget of each kind, a pinned shortcut, Show in other apps on, items in the bin; update to the new app; everything is there, the first sync changes nothing, reminders still go off, the widgets and shortcut still work, Plenty Clock still sees the holidays.
- **Today's click-tests stay true:** Show in other apps, then Clock sees holidays; a settings file from another phone doesn't change which calendars show.
- **Accessibility:** every day cell, event block, tick box and icon spoken ("Monday 14 December, 2 events"); 48dp targets (the tick boxes included); event colours with readable text in all three themes; largest text with nothing cut off; swiping between months can be done with the ‹ › buttons too.

## 15. Still open

- **Print** needs Declan's yes as shell code (§12 item 5). Until then it stays in the inventory; if he says no, it's held (nothing is dropped without his say).
- **The holiday crate:** if no crate covers Queensland's regional days well, ask Declan before falling back (a regional list we keep ourselves, or the python-holidays data with credit).
- **Make it yours extras:** Style, Corners and Spacing are kept, as Plenty Core decided for every app.
- **Shifts:** the four starter shifts' times (Morning 6:00 am – 2:30 pm, Afternoon 2:00 – 10:30 pm, Evening 5:00 – 11:00 pm, Night 10:00 pm – 6:30 am) are a starting point Declan can change; and the server home for saved shifts is the Plenty Connect chat's call (§12).
- **"Phone" or "device"** in the pairing and Transfer steps: Plenty Core's open question, family-wide; follow whatever it settles.

## 16. Pictures and where the files go

**Declan puts these in the inbox:**
- This handover → `/srv/plenty-inbox/4-Apps/Calendar/Handovers/`
- The pictures → `/srv/plenty-inbox/4-Apps/Calendar/Designs/`
- `20261212 Plenty Calendar rewrite handover 1.1.0.md` → `/srv/plenty-inbox/9-Old/`
- The card (`README.md`) is updated by the Claude Code session that builds from this handover (it adds this handover to "In this folder" and a line to `Inbox-log.md`).

**The pictures** (390 px wide at 2×, true black theme):

| Picture | Shows |
|---|---|
| `20261214 Plenty Calendar Month.png` | Month, the new title, "Search events", the view button with the pill (§5.1) |
| `20261214 Plenty Calendar Month with the day.png` | The smaller month and the day's events (§5.2) |
| `20261214 Plenty Calendar Week.png` | Week, region times, the now line (§5.3) |
| `20261214 Plenty Calendar Agenda.png` | Agenda grouped by day (§5.4) |
| `20261214 Plenty Calendar Add menu.png` | The Add menu as the shared centred list dialog, with Add shifts (§5.5) |
| `20261214 Plenty Calendar Calendars.png` | The one Calendars screen (§5.6) |
| `20261214 Plenty Calendar Event details.png` | New: event details (§5.8) |
| `20261214 Plenty Calendar New event.png` | The form with the pinned Save (§5.9) |
| `20261214 Plenty Calendar First open.png` | First open, one screen (§5.11) |
| `20261214 Plenty Calendar Settings main page.png` | The main page in its fixed order, Plenty Core's icons, with Shifts (§6.1) |
| `20261214 Plenty Calendar Settings New events and lists.png` | A sub-page: header card, values, switches; Lasts 1 hour (§6.3) |
| `20261214 Plenty Calendar Add shifts.png` | New: Add shifts, a roster filled in on the month (§5.13) |
| `20261214 Plenty Calendar Settings Shifts.png` | New: Settings › Shifts (§6.4) |
| `20261214 Plenty Calendar Settings Views.png` | Views without the doubled Calendars row (§6.5) |
