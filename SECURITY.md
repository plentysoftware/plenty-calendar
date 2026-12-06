# Security and privacy

Plenty Calendar is built on one rule: **your data is yours.** This page says exactly what that means, so you (or anyone)
can check it against the code.

## What it promises

- **No ads, no analytics, no tracking, no crash reporting, no account.** The app contains no advertising or
  analytics libraries and never talks to Plenty Apps or anyone else on its own.
- **Your data stays on the phone**, in the app's private storage, which other apps can't read.
- **No accidental cloud copies.** Android's cloud backup and device-to-device copy are switched off for the app
  (`allowBackup="false"` and `dataExtractionRules` excluding everything), so nothing ends up in Google's cloud.
  You move data yourself with *Move your data*, or through your own Plenty Connect server.
- **Encrypted when it leaves.** To a Plenty Connect server: every request is signed with a key made in the phone's
  hardware keystore (it can't be copied out), and the content is encrypted (P-256 key agreement, HKDF-SHA256,
  AES-256-GCM) to the server's key, which the phone checks against the fingerprint in the QR code. To another
  phone: encrypted with a one-time key that's only in the QR code, and only to a phone on the same Wi-Fi.
- **No plain http on the internet.** http:// is only used for addresses on your own network (192.168..., 10...,
  .local, Tailscale); anything going out to the internet must be https.
- **App lock**: fingerprint, PIN or pattern (Settings, Privacy and security). PINs and patterns are stored as a
  salted PBKDF2-SHA256 hash, not the PIN itself.
- **Hide from screenshots**: keeps the app out of screenshots, screen recordings and the recent-apps preview.
- **Only the permissions it needs**, each explained when it's asked for.
- **Settings files never hold secrets**: saving your settings to a file leaves out PINs, keys, tokens, passwords
  and server addresses.

## What it can't protect against

- Someone who has your unlocked phone, or a phone that's rooted or has malware with full access.
- What happens to data after you send it somewhere yourself (a file you share, an account you add).
- Your Plenty Connect server can read the household's data (that's how its web page shows it). It's encrypted on
  the server's disk, so a copied disk or backup can't be read without its key. See plenty-connect's SECURITY.md.

Calendar links (like ICSx⁵) are fetched over https only (or http to your own network: a name in an http link is
looked up first, and every address it has must be on your own network), every redirect is checked the same way, and
each calendar is limited to 5 MB.

## Who the app talks to

Only your own Plenty Connect server (if you join one), the calendar links you add yourself, and your other phone on
the same Wi-Fi (if you pair one). Nothing else, and never on its own.

## Your other phone and sync folders

**Sync with your other phone** pairs two phones with a QR code and a six-digit code both people check; every round is
encrypted with fresh keys (P-256, HKDF, AES-256-GCM), only to a phone on your own network, and only after both phones
prove they hold the pairing. **Sync through a folder** writes one file per phone, encrypted with your backup password
(PBKDF2, AES-256-GCM) unless you choose otherwise past a warning. Calendar links, other people's calendars, account
calendars and Home Assistant's are never sent this way.

## Show in other apps

Off unless you turn it on. When it's on, a read-only copy of your calendars is kept in Android's calendar store
(account "Plenty Calendar", on this phone only: Android never syncs it anywhere), so any app you've given the
calendar permission can read them. Other apps can't change them. Turning it off removes every copy.

## Reporting a problem

Found a way to get at someone's data, or anything else that weakens the promises below? Please tell us privately
first: open a [security advisory](https://github.com/plentysoftware/plenty-calendar/security/advisories/new) on this repo
(only the maintainers can see it). Say what you found and how to repeat it. You'll get an answer within a week,
and credit in the release notes if you'd like it.

Please don't open a public issue for security problems until they're fixed.
