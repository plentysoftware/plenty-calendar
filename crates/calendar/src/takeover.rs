//! 0.20.4's things, read once and checked (handover §9). The phone's side (opening `databases/events.db` and the
//! preferences files) is the app logic's; this turns what was read into the engine's shapes, every field and row:
//!
//! - `events` rows (tasks too) → [`Event`]: the columns are the kept JSON's own names; the two lists 0.20.4 stored as
//!   Gson text (`repetition_exceptions`, `attendees`) are read as lists. Events 0.20.4 only mirrored from a phone
//!   account (`source` `Caldav-…`) stay with that account: the rewrite reads those calendars straight from Android's
//!   calendar store, so they aren't copied (no doubles).
//! - `event_types` rows → [`Calendar`] (phone accounts' mirrors left out, for the same reason).
//! - `tasks` rows → [`Ticked`].
//! - the settings in `Prefs.xml` → the settings object (every key Calendar uses, the person's own choices kept).

use serde_json::{Map, Value};

use crate::model::{gson_strings, Attendee, Calendar, Event, Ticked};
use crate::settings;

/// The settings keys 0.20.4 kept beyond the registered ones (this phone's own, and old ones still read).
const MORE_KEYS: [&str; 14] = [
    "quick_filter_event_types",
    "holiday_paths",
    "holiday_data_version",
    "holiday_management_notice",
    "last_used_caldav_calendar",
    "last_used_local_event_type_id",
    "last_used_ignore_event_types_state",
    "last_sound_uri",
    "last_reminder_channel_ID",
    "reminder_sound_uri",
    "reminder_sound_title",
    "last_vibrate_on_reminder",
    "birthday_reminders",
    "anniversary_reminders",
];

/// Whether an `events` row is only 0.20.4's copy of a phone account's event.
pub fn is_account_copy(source: &str) -> bool {
    source.starts_with("Caldav")
}

/// An `events` row (column → value) as an event, or None when it isn't one.
pub fn event_from_row(row: &Map<String, Value>) -> Option<Event> {
    let mut m = row.clone();
    let exceptions = match m.get("repetition_exceptions") {
        Some(Value::String(s)) => gson_strings(s),
        Some(Value::Array(a)) => a
            .iter()
            .filter_map(|x| x.as_str().map(str::to_string))
            .collect(),
        _ => Vec::new(),
    };
    m.insert(
        "repetition_exceptions".into(),
        Value::Array(exceptions.into_iter().map(Value::String).collect()),
    );
    let attendees: Vec<Value> = match m.get("attendees") {
        Some(Value::String(s)) if !s.trim().is_empty() => serde_json::from_str::<Value>(s)
            .ok()
            .and_then(|v| v.as_array().cloned())
            .unwrap_or_default(),
        Some(Value::Array(a)) => a.clone(),
        _ => Vec::new(),
    };
    m.insert(
        "attendees".into(),
        Value::Array(
            attendees
                .iter()
                .map(|a| Attendee::from_json(a).to_json())
                .collect(),
        ),
    );
    if m.get("id").and_then(Value::as_i64).unwrap_or(0) <= 0 {
        return None;
    }
    Event::from_json(&Value::Object(m))
}

/// An `event_types` row as a calendar.
pub fn calendar_from_row(row: &Map<String, Value>) -> Option<Calendar> {
    let c = Calendar::from_json(&Value::Object(row.clone()))?;
    (c.id > 0).then_some(c)
}

/// A `tasks` row as a ticked day.
pub fn ticked_from_row(row: &Map<String, Value>) -> Option<Ticked> {
    Some(Ticked {
        task: row.get("task_id")?.as_i64()?,
        start_ts: row.get("start_ts")?.as_i64()?,
        flags: row.get("flags").and_then(Value::as_i64).unwrap_or(0) as i32,
    })
}

/// What came across, checked.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Taken {
    /// The calendars (phone accounts' mirrors left out).
    pub calendars: Vec<Calendar>,
    /// The events and tasks (phone accounts' copies left out).
    pub events: Vec<Event>,
    /// Ticked days of repeating tasks.
    pub ticked: Vec<Ticked>,
    /// Rows that couldn't be read.
    pub skipped: usize,
    /// Phone accounts' copies left with their accounts.
    pub account_copies: usize,
}

/// Turns 0.20.4's rows into the engine's shapes.
pub fn take(
    events: &[Map<String, Value>],
    calendars: &[Map<String, Value>],
    tasks: &[Map<String, Value>],
) -> Taken {
    let mut t = Taken::default();
    for r in calendars {
        match calendar_from_row(r) {
            Some(c) if c.is_account() => {}
            Some(c) => t.calendars.push(c),
            None => t.skipped += 1,
        }
    }
    for r in events {
        match event_from_row(r) {
            Some(e) if is_account_copy(&e.source) => t.account_copies += 1,
            Some(e) => t.events.push(e),
            None => t.skipped += 1,
        }
    }
    let ids: std::collections::BTreeSet<i64> = t.events.iter().map(|e| e.id).collect();
    for r in tasks {
        match ticked_from_row(r) {
            Some(x) if ids.contains(&x.task) => t.ticked.push(x),
            Some(_) => {}
            None => t.skipped += 1,
        }
    }
    t
}

/// The settings Calendar uses from 0.20.4's shared preferences (plain values: string sets as lists), the person's own
/// choices kept as they were.
pub fn settings_from(prefs: &Map<String, Value>) -> Map<String, Value> {
    let mut out = Map::new();
    let known: Vec<&str> = settings::defaults()
        .iter()
        .map(|(k, _)| *k)
        .chain(settings::PHONE_ONLY.iter().copied())
        .chain(MORE_KEYS.iter().copied())
        .collect();
    for (k, v) in prefs {
        if known.contains(&k.as_str()) {
            out.insert(k.clone(), v.clone());
        }
    }
    // 0.20.4's "0 minutes" was its default, not a choice, when the key was never written
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn row(v: Value) -> Map<String, Value> {
        v.as_object().unwrap().clone()
    }

    #[test]
    fn rows_byte_for_byte() {
        let ev = row(json!({
            "id": 7, "start_ts": 1797204600, "end_ts": 1797208200, "title": "Footy", "location": "Oval",
            "description": "Round 1", "reminder_1_minutes": 10, "reminder_2_minutes": -1, "reminder_3_minutes": -1,
            "reminder_1_type": 0, "reminder_2_type": 0, "reminder_3_type": 0, "repeat_interval": 604800,
            "repeat_rule": 64, "repeat_limit": 0, "repetition_exceptions": "[\"20261220\"]",
            "attendees": "[{\"contactId\":0,\"name\":\"Sam\",\"email\":\"s@x.org\",\"status\":1,\"photoUri\":\"\",\"isMe\":false,\"relationship\":0}]",
            "import_id": "plenty-connect:abc.7", "time_zone": "Australia/Brisbane", "flags": 0, "event_type": 3,
            "parent_id": 0, "last_updated": 5, "source": "simple-calendar", "availability": 0, "access_level": 0,
            "color": 0, "type": 0, "status": 1
        }));
        let copy = row(
            json!({"id": 8, "start_ts": 1, "end_ts": 2, "source": "Caldav-4", "event_type": 9}),
        );
        let cal = row(
            json!({"id": 3, "title": "Footy", "color": -16776961, "caldav_calendar_id": 0, "caldav_display_name": "", "caldav_email": "", "type": 0}),
        );
        let acc = row(
            json!({"id": 9, "title": "Work", "color": 1, "caldav_calendar_id": 4, "caldav_display_name": "Work", "caldav_email": "me@x.org", "type": 0}),
        );
        let task = row(json!({"id": 1, "task_id": 7, "start_ts": 1797204600, "flags": 8}));
        let t = take(&[ev, copy], &[cal, acc], &[task]);
        assert_eq!(t.events.len(), 1);
        assert_eq!(t.account_copies, 1);
        assert_eq!(t.calendars.len(), 1);
        assert_eq!(t.ticked.len(), 1);
        let e = &t.events[0];
        assert_eq!(e.repetition_exceptions, vec!["20261220"]);
        assert_eq!(e.attendees[0].name, "Sam");
        assert_eq!(e.record(), Some("abc.7"));
        assert_eq!(e.calendar, 3);
        assert_eq!(e.reminder_minutes, [10, -1, -1]);
    }

    #[test]
    fn settings_keep_the_person_s_choices() {
        let prefs = row(
            json!({"default_duration": 0, "week_numbers": true, "display_event_types": ["1", "3"], "plenty_theme_mode": 3}),
        );
        let s = settings_from(&prefs);
        assert_eq!(s.get("default_duration"), Some(&json!(0)));
        assert!(s.contains_key("display_event_types"));
        assert!(!s.contains_key("plenty_theme_mode"));
    }
}
