//! Plenty Connect's record shapes for calendars and events (protocol v1, unchanged, handover §7.5), as 0.20.4 wrote
//! and read them (`CalendarSync.eventData`, `HouseholdCalendars.toEvent`, `AllDay`, `EventPrint`).
//!
//! An event record: `{ calendar, title, start, end, allDay, tz, location, notes, repeatInterval, repeatRule,
//! repeatLimit, reminders }`, times in ms. **All-day days go to the server as midnight UTC** (the last day
//! included), so the server's .ics and other phones see the right days in any time zone.
//!
//! ```
//! use calendar::wire::{all_day_to_wire, all_day_from_wire};
//! let tz = calendar::time::zone("Australia/Brisbane");
//! // midnight on Monday 14 December 2026 in Brisbane
//! let local = 1_797_170_400;
//! assert_eq!(all_day_to_wire(local, &tz), 1_797_206_400_000);
//! assert_eq!(all_day_from_wire(1_797_206_400_000, "", false, &tz), local);
//! ```

use base64::Engine as _;
use jiff::tz::TimeZone;
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

use crate::model::{
    hex, parse_hex, Event, FLAG_ALL_DAY, MAX_DESCRIPTION, MAX_TITLE, REMINDER_OFF,
    SOURCE_IMPORTED_ICS,
};
use crate::time;

/// The import id an event from the server carries: this, then its record id.
pub const IMPORT_PREFIX: &str = "plenty-connect:";
/// The calendars collection.
pub const CALENDARS: &str = "calendars";
/// The events collection.
pub const EVENTS: &str = "events";
/// The saved shifts' own private collection (family answer 51; offered by servers that list it in hello).
pub const SHIFTS: &str = "shifts";
/// The server fetches calendar links (`hello.features`).
pub const FEATURE_LINKS: &str = "links";
/// The server's view-only links can expire (`hello.features`).
pub const FEATURE_FEED_EXPIRY: &str = "feed-expiry";

const DAY_MS: i64 = 86_400_000;

/// This phone's prefix for its own records: the device id's first 12 characters and a dot.
pub fn prefix_of(device: &str) -> String {
    format!("{}.", device.chars().take(12).collect::<String>())
}

/// A day (an all-day event's start or end, seconds on the phone's clock) as the server keeps it: midnight UTC that
/// day, in ms.
pub fn all_day_to_wire(ts: i64, phone: &TimeZone) -> i64 {
    let d = time::date_of(ts, phone);
    time::start_of_day(d, &TimeZone::UTC) * 1000
}

/// The server's day (ms) as the phone keeps it: its midnight (the first day) or noon (`end`: the last day), in
/// seconds. A time that isn't midnight UTC (an older phone's) is read in the event's own zone.
pub fn all_day_from_wire(ms: i64, tz: &str, end: bool, phone: &TimeZone) -> i64 {
    let d = if ms.rem_euclid(DAY_MS) == 0 {
        time::date_of(ms.div_euclid(1000), &TimeZone::UTC)
    } else {
        let zone = if time::known_zone(tz) {
            time::zone(tz)
        } else {
            phone.clone()
        };
        time::date_of(ms.div_euclid(1000), &zone)
    };
    if end {
        time::noon(d, phone)
    } else {
        time::start_of_day(d, phone)
    }
}

/// An event as the server keeps it (`calendar`: its calendar's record id).
pub fn event_data(e: &Event, calendar: &str, phone: &TimeZone) -> Value {
    let all_day = e.all_day();
    let (start, end) = if all_day {
        let s = all_day_to_wire(e.start_ts, phone);
        (s, all_day_to_wire(e.end_ts, phone).max(s))
    } else {
        (e.start_ts * 1000, e.end_ts * 1000)
    };
    let reminders: Vec<i32> = e
        .reminder_minutes
        .iter()
        .copied()
        .filter(|m| *m != REMINDER_OFF)
        .collect();
    let mut m = Map::new();
    m.insert("calendar".into(), json!(calendar));
    m.insert("title".into(), json!(e.title));
    m.insert("start".into(), json!(start));
    m.insert("end".into(), json!(end));
    m.insert("allDay".into(), json!(all_day));
    m.insert("tz".into(), json!(e.time_zone));
    m.insert("location".into(), json!(e.location));
    m.insert("notes".into(), json!(e.description));
    m.insert("repeatInterval".into(), json!(e.repeat_interval));
    m.insert("repeatRule".into(), json!(e.repeat_rule));
    m.insert("repeatLimit".into(), json!(e.repeat_limit));
    m.insert("reminders".into(), json!(reminders));
    if !e.shift.is_empty() {
        // kept by the server like any field it doesn't know (handover §5.13)
        m.insert("shift".into(), json!(e.shift));
    }
    Value::Object(m)
}

fn s(d: &Value, k: &str) -> String {
    d.get(k).and_then(Value::as_str).unwrap_or("").to_string()
}

/// A time from a record (`key`), as this phone keeps it (seconds).
pub fn time_from(d: &Value, key: &str, end: bool, phone: &TimeZone) -> i64 {
    let ms = d.get(key).and_then(Value::as_i64).unwrap_or(0);
    if d.get("allDay").and_then(Value::as_bool) != Some(true) {
        return ms.div_euclid(1000);
    }
    all_day_from_wire(ms, &s(d, "tz"), end, phone)
}

/// An event from its record, in `calendar` here (0.20.4's `toEvent`).
pub fn event_from(
    d: &Value,
    calendar: i64,
    import_id: &str,
    now_ms: i64,
    phone: &TimeZone,
) -> Event {
    let mut e = Event::new();
    let all_day = d.get("allDay").and_then(Value::as_bool) == Some(true);
    e.start_ts = time_from(d, "start", false, phone);
    e.end_ts = time_from(d, "end", true, phone);
    if all_day {
        e.end_ts = e.end_ts.max(e.start_ts);
        e.flags |= FLAG_ALL_DAY;
    }
    e.title = s(d, "title").chars().take(MAX_TITLE).collect();
    e.location = s(d, "location").chars().take(MAX_TITLE).collect();
    e.description = s(d, "notes").chars().take(MAX_DESCRIPTION).collect();
    let reminders: Vec<i32> = d
        .get("reminders")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_i64().and_then(|n| i32::try_from(n).ok()))
                .collect()
        })
        .unwrap_or_default();
    for (i, m) in e.reminder_minutes.iter_mut().enumerate() {
        *m = reminders.get(i).copied().unwrap_or(REMINDER_OFF);
    }
    let int = |k: &str| {
        d.get(k)
            .and_then(Value::as_i64)
            .and_then(|n| i32::try_from(n).ok())
            .unwrap_or(0)
    };
    e.repeat_interval = int("repeatInterval");
    e.repeat_rule = int("repeatRule");
    e.repeat_limit = d.get("repeatLimit").and_then(Value::as_i64).unwrap_or(0);
    e.import_id = import_id.to_string();
    e.time_zone = s(d, "tz");
    e.calendar = calendar;
    e.last_updated = now_ms;
    e.source = SOURCE_IMPORTED_ICS.into();
    e.shift = s(d, "shift");
    e
}

/// A calendar of this phone's as the server keeps it.
pub fn calendar_data(name: &str, color: i32) -> Value {
    json!({ "name": name, "color": hex(color), "kind": "own" })
}

/// A server calendar's colour (`#RRGGBB`), or the app colour.
pub fn colour_from(d: &Value) -> i32 {
    d.get("color")
        .and_then(Value::as_str)
        .and_then(parse_hex)
        .unwrap_or(0xFF2E_2A6Bu32 as i32)
}

/// An event as Home Assistant's calendar call takes it (0.20.4's `/api/v1/ha/calendar` body's `event`).
pub fn ha_event(e: &Event, phone: &TimeZone) -> Value {
    let all_day = e.all_day();
    let start = if all_day {
        all_day_to_wire(e.start_ts, phone)
    } else {
        e.start_ts * 1000
    };
    let end = if all_day {
        all_day_to_wire(e.end_ts, phone).max(start)
    } else {
        e.end_ts * 1000
    };
    json!({ "title": e.title, "start": start, "end": end, "allDay": all_day, "location": e.location, "notes": e.description })
}

/// 0.20.4's `EventPrint`: parts joined with NUL, 96 bits of SHA-256 as `2:<base64url>`.
pub fn print_of(parts: &[String]) -> String {
    let joined = parts.join("\u{0}");
    let d = Sha256::digest(joined.as_bytes());
    format!(
        "2:{}",
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(d.get(..12).unwrap_or(&[]))
    )
}

/// Java's `String.hashCode` (what fingerprints were before 0.8.2).
fn java_hash(s: &str) -> i32 {
    s.encode_utf16()
        .fold(0i32, |h, c| h.wrapping_mul(31).wrapping_add(i32::from(c)))
}

/// Whether a stored fingerprint (now's, or the shorter one before 0.8.2) is what `parts` make.
pub fn print_matches(stored: &str, parts: &[String]) -> bool {
    if stored.is_empty() {
        false
    } else if stored.starts_with("2:") {
        stored == print_of(parts)
    } else {
        stored == java_hash(&parts.join("\u{0}")).to_string()
    }
}

/// Everything about an event that's synced (0.20.4's `fpParts`), as Kotlin wrote each part.
pub fn sync_parts(e: &Event) -> Vec<String> {
    let mut p = vec![
        e.start_ts.to_string(),
        e.end_ts.to_string(),
        e.all_day().to_string(),
        e.title.clone(),
        e.location.clone(),
        e.description.clone(),
        e.time_zone.clone(),
        e.repeat_interval.to_string(),
        e.repeat_rule.to_string(),
        e.repeat_limit.to_string(),
    ];
    p.extend(e.reminder_minutes.iter().map(|m| m.to_string()));
    p
}

/// What Home Assistant can change of an event (0.20.4's `haParts`).
pub fn ha_parts(e: &Event) -> Vec<String> {
    vec![
        e.start_ts.to_string(),
        e.end_ts.to_string(),
        e.all_day().to_string(),
        e.title.clone(),
        e.location.clone(),
        e.description.clone(),
    ]
}

/// An event's sync fingerprint.
pub fn sync_print(e: &Event) -> String {
    print_of(&sync_parts(e))
}

/// A new id for an event someone adds in a calendar shared with them (`ev_` and 18 hex characters).
pub fn new_event_id(random: &[u8]) -> String {
    let h = Sha256::digest(random);
    let hexed: String = h.iter().map(|b| format!("{b:02x}")).collect();
    format!("ev_{}", hexed.get(..18).unwrap_or(""))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tz() -> TimeZone {
        time::zone("Australia/Brisbane")
    }

    #[test]
    fn all_day_both_ways() {
        let start = 1_797_170_400; // Monday 14 December 2026, midnight in Brisbane
        let end = start + 2 * 86_400 + 12 * 3600; // noon on Wednesday
        let mut e = Event::new();
        e.start_ts = start;
        e.end_ts = end;
        e.set_all_day(true);
        let d = event_data(&e, "abc.1", &tz());
        assert_eq!(d["start"], json!(1_797_206_400_000i64));
        assert_eq!(d["end"], json!(1_797_206_400_000i64 + 2 * 86_400_000));
        let back = event_from(&d, 1, "", 0, &tz());
        assert_eq!((back.start_ts, back.end_ts), (start, end));
        // the same day read on a phone in London
        let london = time::zone("Europe/London");
        let there = event_from(&d, 1, "", 0, &london);
        assert_eq!(time::day_code(there.start_ts, &london), "20261214");
    }

    #[test]
    fn an_older_phone_s_all_day_time_is_read_in_its_zone() {
        // 0.9 sent the phone's midnight: 14:00 UTC the day before, for Brisbane
        let ms = 1_797_170_400_000;
        assert_eq!(
            time::day_code(
                all_day_from_wire(ms, "Australia/Brisbane", false, &tz()),
                &tz()
            ),
            "20261214"
        );
    }

    #[test]
    fn a_timed_event_round_trips() {
        let mut e = Event::new();
        e.title = "Dentist".into();
        e.start_ts = 1_797_204_600;
        e.end_ts = e.start_ts + 1800;
        e.reminder_minutes = [10, 60, -1];
        e.repeat_interval = 604_800;
        e.repeat_rule = 1;
        e.shift = "s9".into();
        let d = event_data(&e, "abc.1", &tz());
        assert_eq!(d["reminders"], json!([10, 60]));
        let b = event_from(&d, 3, "plenty-connect:x", 5, &tz());
        assert_eq!(sync_print(&b), sync_print(&e));
        assert_eq!(b.shift, "s9");
    }

    #[test]
    fn fingerprints() {
        let parts = vec!["1".to_string(), "two".to_string()];
        let p = print_of(&parts);
        assert!(p.starts_with("2:") && p.len() == 18);
        assert!(print_matches(&p, &parts));
        assert!(print_matches(&java_hash("1\u{0}two").to_string(), &parts));
        assert!(!print_matches("", &parts));
        assert_eq!(java_hash("hello"), 99_162_322);
        assert_eq!(prefix_of("0123456789abcdef"), "0123456789ab.");
    }
}
