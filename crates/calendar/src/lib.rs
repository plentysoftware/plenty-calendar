//! Plenty Calendar's engine, with no screens and no phone (design handover 1.0.0, §7, §9, §11 and §14). Everything
//! here runs and is tested on a computer.
//!
//! - [`model`]: an event, a task and a calendar, every field 0.20.4's database keeps (`events`, `event_types`,
//!   `tasks`), in the same units (seconds since 1970, Android's colours), so nothing is lost on the way in or out.
//! - [`time`]: days and times on the phone's clock (day codes `YYYYMMDD`, midnight, noon, the week's first day).
//! - [`repeat`]: when a repeating event happens, by 0.20.4's own rules (Fossify's `addIntervalTime` and its two loops),
//!   only for the range asked (never a forever list); exceptions; ticked tasks; birthdays' ages.
//! - [`rrule`]: an RFC 5545 RRULE to 0.20.4's repeat fields and back (0.20.4's `Parser`).
//! - [`ics`]: .ics files in and out (VEVENT, VTODO, VALARM, RRULE, EXDATE, TZID, all-day dates), many at once.
//! - [`wire`]: Plenty Connect's record shapes (protocol v1, unchanged): an event's data, all-day days as midnight UTC,
//!   the fingerprints 0.20.4 kept (`EventPrint`), record ids.
//! - [`household`]: what 0.20.4 kept about calendars on Plenty Connect (`plenty_calendar_household`): who each is shared
//!   with, which are kept on this phone only, the server's calendars shown here and what each lets you do.
//! - [`links`]: linked calendars (`plenty_calendar_links`): the address, how often, the last fetch.
//! - [`status`]: where a calendar is kept, in words, and which group it's listed in.
//! - [`shifts`]: saved shifts and Add shifts (new in 0.21.0).
//! - [`holidays`]: public holidays worked out on the phone, every country `holidays-rs` has, with Australia's states.
//! - [`birthdays`]: contacts' birthdays and anniversaries as yearly all-day events.
//! - [`settings`]: every setting's key and default as 0.20.4 kept it, and which stay on this phone.
//! - [`takeover`]: 0.20.4's database rows and settings, checked and turned into the above.
//! - [`format`]: the title ("Monday 14 December 2026"), times, reminders and repeats in words.
//! - [`words`]: 0.20.4's words by their names, the handover's changed ones and the new ones.

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

pub mod birthdays;
pub mod format;
pub mod holidays;
pub mod household;
pub mod ics;
pub mod links;
pub mod model;
pub mod repeat;
pub mod rrule;
pub mod settings;
pub mod shifts;
pub mod status;
pub mod takeover;
pub mod time;
pub mod wire;
pub mod words;
