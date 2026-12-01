<p align="center"><img src="docs/icon.svg" width="112" height="112" alt="Plenty Calendar icon"></p>
<h1 align="center">Plenty Calendar</h1>
<p align="center"><b>All your calendars, in one place.</b></p>
<p align="center">Free · Open source · No ads · No account · No tracking</p>
<p align="center"><a href="https://github.com/d-plenty/plenty-calendar/releases"><img alt="Latest version" src="https://img.shields.io/github/v/release/d-plenty/plenty-calendar?include_prereleases&label=version&color=0B6E4F"></a> <img alt="Licence GPL-3.0" src="https://img.shields.io/badge/licence-GPL--3.0-0F1F3A"> <img alt="Android 8 and newer" src="https://img.shields.io/badge/Android-8%2B-0F1F3A"></p>

---

Plenty Calendar brings together the calendars on your phone, the ones you share with your household and calendar links you subscribe to, with no account and nothing sent anywhere you didn't choose.

> **Testing.** Plenty Calendar is at version 0.2.0. It works, but expect rough edges, and back up anything important. Releases marked "(testing)" may not have been tried on a phone yet.

## What it does

- **Five views**: Month, Week, Day, Agenda and Year, one tap away at the top.
- **Every calendar**: This phone, DAVx⁵ and other accounts, side by side in their own colours.
- **Calendar links**: Subscribe to read-only calendar links (school terms, sport, public holidays), built in, no extra app needed.
- **Household calendars**: Share calendars with your household through Plenty Connect.
- **Reminders**: Up to three reminders per event, and repeating events.
- **Import and export**: Standard .ics files, to move calendars in or out.
- **Plenty Connect**: sync and back up with your household's own server, joined by scanning its QR code, over an encrypted link.
- **Move your data**: back up to a folder you pick, or send it to another phone by QR code over Wi-Fi.
- **Make it yours** and **Accessibility**: your colours, light, dark or true black, text size, contrast and more, the same in every Plenty app.

## Install

| | |
|---|---|
| **F-Droid** (recommended) | Add the Plenty Apps repo: on your phone, open [https://d-plenty.github.io/plenty-fdroid/calendar/](https://d-plenty.github.io/plenty-fdroid/calendar/) and tap **Add the Plenty Apps repo**, or in F-Droid go to Settings → Repositories → + and paste the link below. Then search for Plenty Calendar. |
| **Obtainium** | [Add Plenty Calendar to Obtainium](https://apps.obtainium.imranr.dev/redirect?r=obtainium://add/https://github.com/d-plenty/plenty-calendar), or add `https://github.com/d-plenty/plenty-calendar`. |
| **APK** | Download it from [Releases](https://github.com/d-plenty/plenty-calendar/releases/latest). |

```
https://d-plenty.github.io/plenty-fdroid/repo?fingerprint=DA44D65827E471D60B6237021C0DF362D208F990466E1C71A360FDCD469E2A87
```

Every Plenty app is signed with the same key, so all three give you exactly the same app. To check you have the
real thing (SHA-256):

- App signing certificate: `1A:5E:1A:45:D5:A3:11:F2:80:6E:65:D2:73:CE:D9:68:AE:A7:37:F7:D7:0C:9C:5C:8E:B4:BF:E6:2A:45:D8:3B`
- F-Droid repo key: `DA:44:D6:58:27:E4:71:D6:0B:62:37:02:1C:0D:F3:62:D2:08:F9:90:46:6E:1C:71:A3:60:FD:CD:46:9E:2A:87`

## Build

```
git clone --recurse-submodules https://github.com/d-plenty/plenty-calendar
cd plenty-calendar
./gradlew :app:assembleFossDebug
```

## Credits

Built on [Fossify Calendar](https://github.com/FossifyOrg/Calendar) (GPL-3.0). Thank you to the Fossify team and everyone who worked on Simple Mobile Tools before them.

## Privacy

No ads, no account, no analytics, no tracking. Your data stays on your phone, and on your own Plenty Connect server if you join one.

## Part of Plenty Apps

<img src="https://d-plenty.github.io/plenty-fdroid/brand/plenty-apps-icon.svg" width="56" align="left" alt="Plenty Apps logo">

**[Plenty Apps](https://d-plenty.github.io/plenty-fdroid/)** is a family of free, open-source, local-first Android apps. Private by design, open for
anyone to check, and built to keep working for years without anyone's cloud.
<br clear="left">

| | App | |
|---|---|---|
| <img src="https://d-plenty.github.io/plenty-fdroid/brand/icons/talk.svg" width="40" alt=""> | [**Plenty Talk**](https://d-plenty.github.io/plenty-fdroid/talk/) | Calls, texts and contacts in one app. |
| <img src="https://d-plenty.github.io/plenty-fdroid/brand/icons/phone.svg" width="40" alt=""> | [**Plenty Phone**](https://d-plenty.github.io/plenty-fdroid/phone/) | Your calls and contacts, simply. |
| <img src="https://d-plenty.github.io/plenty-fdroid/brand/icons/messages.svg" width="40" alt=""> | [**Plenty Messages**](https://d-plenty.github.io/plenty-fdroid/messages/) | Texts and picture messages, kept private. |
| <img src="https://d-plenty.github.io/plenty-fdroid/brand/icons/contacts.svg" width="40" alt=""> | [**Plenty Contacts**](https://d-plenty.github.io/plenty-fdroid/contacts/) | Everyone you know, in one place. |
| <img src="https://d-plenty.github.io/plenty-fdroid/brand/icons/notes.svg" width="40" alt=""> | [**Plenty Notes**](https://d-plenty.github.io/plenty-fdroid/notes/) | Notes that are just files. |
| <img src="https://d-plenty.github.io/plenty-fdroid/brand/icons/to-do.svg" width="40" alt=""> | [**Plenty To Do**](https://d-plenty.github.io/plenty-fdroid/to-do/) | To-do lists that stay on your phone. |
| <img src="https://d-plenty.github.io/plenty-fdroid/brand/icons/maps.svg" width="40" alt=""> | [**Plenty Maps**](https://d-plenty.github.io/plenty-fdroid/maps/) | Plenty to explore. |
| <img src="https://d-plenty.github.io/plenty-fdroid/brand/icons/connect.svg" width="40" alt=""> | [**Plenty Connect**](https://d-plenty.github.io/plenty-fdroid/connect/) | The household server they can all sync with (optional). |

All built on [plenty-apps](https://github.com/d-plenty/plenty-apps), the shared code that gives them one look, the same settings and
Plenty Connect sync.

## Licence

GPL-3.0. See [LICENSE](LICENSE).
