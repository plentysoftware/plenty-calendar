//! Plenty Calendar's app logic, with no screens: what the Slint app (`crates/app`) and the shell's hooks (reminders
//! and their buttons, the widgets, background work) use, all testable on a computer through the Phone trait.
//!
//! - [`phone::Phone`]: everything the logic asks of the phone (the shell on Android, a fake in tests).
//! - [`keep`]: what's kept: calendars, events and tasks in Plenty Core's store under 0.20.4's own numbers (the server
//!   names this phone's records by them), ticked days, links, shifts, the settings, the household's bookkeeping and
//!   the app's state beside it (`calendar-app.json`).
//! - [`takeover`]: 0.20.4's database and preferences read once and moved in; the old files are only read.
//! - [`act`]: the changes people make: save (this time, this and the ones after, every one), delete to the bin with
//!   Undo, duplicate, tick a task, calendars, shifts, holidays, birthdays.
//! - [`views`]: what Month, Week, Day, Agenda, Year and search show.
//! - [`remind`]: the reminders' plan (Plenty Core's reminders), Snooze and Mark as done.
//! - [`connect`]: one round with Plenty Connect (0.20.4's `CalendarSync` and `HouseholdCalendars`).
//! - [`accounts`]: phone accounts (DAVx⁵ and others) and Show in other apps, through Android's calendar store.
//! - [`data`]: Your data (the app's own export, .ics in and out), the settings file, What's stored.
//! - [`pages`]: Calendar's own Settings pages and what the shared ones need.
//! - [`widgets`]: the three widgets, the shortcuts and the tile.
//! - [`devices`]: Sync with another device and through a folder (0.20.4's `CalendarPhoneSync`), on Plenty Core's runner.
//! - [`fetch`]: fetching a linked calendar: https anywhere, plain http only on your own network, every hop checked.
//! - [`print`]: the view on screen as a PDF for Android's print screen.

#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

pub mod accounts;
pub mod act;
pub mod connect;
pub mod data;
pub mod devices;
pub mod fetch;
pub mod keep;
pub mod pages;
pub mod phone;
pub mod print;
pub mod remind;
pub mod takeover;
pub mod views;
pub mod widgets;

/// The app colour (handover §3).
pub const BAR: u32 = 0x2E2A6B;
/// The accent.
pub const ACCENT: u32 = 0xFF6B5B;
/// The app's name in backups and the Keystore key.
pub const APP: &str = "calendar";
/// The app's ID.
pub const APP_ID: &str = "org.plentysoftware.calendar";
/// The version.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// A word: Calendar's own (0.20.4's and the rewrite's), else Plenty Core's.
pub fn w(key: &str) -> String {
    match key {
        "app_name" | "app_launcher_name" => "Plenty Calendar".into(),
        "app_home_name" => "Calendar".into(),
        _ if calendar::words::has(key) => calendar::words::w(key),
        _ => plenty_ui::words::word(key).to_string(),
    }
}

/// A word with its blanks filled (`%s`, `%1$s`, `%d`).
pub fn fill(key: &str, args: &[&str]) -> String {
    calendar::words::fill_text(&w(key), args)
}

/// A counted word (`key#one` / `key#other`).
pub fn count(key: &str, n: i64) -> String {
    let k = if n == 1 {
        format!("{key}#one")
    } else {
        format!("{key}#other")
    };
    fill(&k, &[&n.to_string()])
}

/// Sets a field of a JSON object (nothing when it isn't one).
pub(crate) fn put(v: &mut serde_json::Value, key: &str, x: serde_json::Value) {
    if let Some(o) = v.as_object_mut() {
        o.insert(key.to_string(), x);
    }
}
