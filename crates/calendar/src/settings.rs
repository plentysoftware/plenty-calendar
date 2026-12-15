//! Calendar's settings: every key and default as 0.20.4 kept them in the shared settings file (Fossify's `Config`
//! keys, registered in 0.20.4's `App.kt` so each reaches a new phone), the ones that stay on this phone, and the
//! rewrite's new ones (Shifts, and 1 hour for new events on new installs, handover §2).
//!
//! Settings are kept as a JSON object (key → value), exactly the settings file's form, so a settings file from
//! 0.20.4 or another phone goes in as it is. [`Settings`] reads it with the defaults.

use serde_json::{json, Map, Value};

/// Month (`view`).
pub const MONTHLY_VIEW: i64 = 1;
/// Year.
pub const YEARLY_VIEW: i64 = 2;
/// Agenda (0.20.4's "events list").
pub const EVENTS_LIST_VIEW: i64 = 3;
/// Week.
pub const WEEKLY_VIEW: i64 = 4;
/// Day.
pub const DAILY_VIEW: i64 = 5;
/// The last view (the list widget's choice).
pub const LAST_VIEW: i64 = 6;
/// Month with the day.
pub const MONTHLY_DAILY_VIEW: i64 = 7;

/// New events start now.
pub const START_NOW: i64 = -2;
/// New events start at the next full hour.
pub const START_NEXT_HOUR: i64 = -1;

/// Android's notification stream (the default for reminders).
pub const STREAM_NOTIFICATION: i64 = 5;
/// The alarm stream.
pub const STREAM_ALARM: i64 = 4;
/// The ringtone stream.
pub const STREAM_RING: i64 = 2;
/// The system stream.
pub const STREAM_SYSTEM: i64 = 1;

/// The weekend colour to start with (0.20.4's `red_text`).
pub const WEEKEND_RED: i64 = 0xFFF4_4336u32 as i32 as i64;

/// The keys and defaults 0.20.4 registered (and the rewrite's).
pub fn defaults() -> Vec<(&'static str, Value)> {
    vec![
        ("week_numbers", json!(false)),
        ("start_weekly_at", json!(7)),
        ("start_week_with_current_day", json!(false)),
        ("show_midnight_spanning_events_at_top", json!(true)),
        ("allow_customise_day_count", json!(true)),
        ("vibrate", json!(false)),
        ("view", json!(MONTHLY_VIEW)),
        ("display_past_events", json!(1440)),
        ("list_widget_view_to_open", json!(DAILY_VIEW)),
        ("reminder_audio_stream", json!(STREAM_NOTIFICATION)),
        ("replace_description", json!(false)),
        ("display_description", json!(true)),
        ("show_grid", json!(false)),
        ("loop_reminders", json!(false)),
        ("dim_past_events", json!(true)),
        ("dim_completed_tasks", json!(true)),
        ("use_previous_event_reminders", json!(true)),
        ("default_reminder_1", json!(10)),
        ("default_reminder_2", json!(-1)),
        ("default_reminder_3", json!(-1)),
        ("pull_to_refresh", json!(false)),
        ("default_start_time", json!(START_NEXT_HOUR)),
        // new installs: an hour (handover §2); a person's own choice carries over
        ("default_duration", json!(60)),
        ("allow_changing_time_zones", json!(false)),
        ("highlight_weekends", json!(false)),
        ("highlight_weekends_color", json!(WEEKEND_RED)),
        ("allow_creating_tasks", json!(true)),
        ("weekly_view_days", json!(7)),
        ("font_size", json!(1)),
        ("use_same_snooze", json!(true)),
        ("snooze_delay", json!(10)),
        ("reminder_minutes", json!(10)),
        ("reminder_minutes_2", json!(-1)),
        ("reminder_minutes_3", json!(-1)),
        ("caldav_sync", json!(false)),
        ("caldav_synced_calendar_ids", json!("")),
        ("default_event_type_id", json!(-1)),
        ("display_event_types", json!([])),
        ("holiday_reminders", json!("-1,-1,-1")),
        ("shift_calendar", json!(-1)),
        ("shift_reminder", json!(-1)),
        ("month_full", json!(true)),
    ]
}

/// Kept on this phone only: they name this phone's calendars by number, files and sounds here, or when it last
/// backed up (0.20.4's list, plus the shift calendar and the view open, handover §6.4 and §6.5).
pub const PHONE_ONLY: [&str; 20] = [
    "display_event_types",
    "quick_filter_event_types",
    "holiday_paths",
    "caldav_sync",
    "caldav_synced_calendar_ids",
    "last_used_caldav_calendar",
    "last_used_local_event_type_id",
    "last_used_ignore_event_types_state",
    "default_event_type_id",
    "last_sound_uri",
    "last_export_path",
    "auto_backup_event_types",
    "auto_backup_folder",
    "last_auto_backup_time",
    "reminder_sound_uri",
    "reminder_sound_title",
    "last_reminder_channel_ID",
    "shift_calendar",
    "view",
    "month_full",
];

/// Every word key the settings use (checked by a test).
pub const KEYS: [&str; 4] = ["co_font_size", "co_week_numbers", "co_grid", "co_tasks"];

/// The settings, read with their defaults.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Settings {
    /// Every value set (the settings file's object).
    pub values: Map<String, Value>,
}

impl Settings {
    /// From the kept object.
    pub fn from(values: Map<String, Value>) -> Settings {
        Settings { values }
    }

    fn default_of(key: &str) -> Value {
        defaults()
            .into_iter()
            .find(|(k, _)| *k == key)
            .map(|(_, v)| v)
            .unwrap_or(Value::Null)
    }

    /// A value, or its default.
    pub fn get(&self, key: &str) -> Value {
        self.values
            .get(key)
            .cloned()
            .unwrap_or_else(|| Settings::default_of(key))
    }

    /// A switch.
    pub fn on(&self, key: &str) -> bool {
        self.get(key).as_bool().unwrap_or(false)
    }

    /// A number.
    pub fn int(&self, key: &str) -> i64 {
        let v = self.get(key);
        v.as_i64()
            .or_else(|| v.as_f64().map(|f| f as i64))
            .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
            .unwrap_or(0)
    }

    /// Some words.
    pub fn text(&self, key: &str) -> String {
        match self.get(key) {
            Value::String(s) => s,
            Value::Null => String::new(),
            other => other.to_string(),
        }
    }

    /// Sets a value.
    pub fn set(&mut self, key: &str, v: Value) {
        self.values.insert(key.to_string(), v);
    }

    /// The calendars shown in the views (ids). An empty list on a phone that never chose shows every calendar.
    pub fn shown(&self) -> Vec<i64> {
        match self.get("display_event_types") {
            Value::Array(a) => a
                .iter()
                .filter_map(|x| {
                    x.as_i64()
                        .or_else(|| x.as_str().and_then(|s| s.parse().ok()))
                })
                .collect(),
            Value::String(s) => s.split(',').filter_map(|p| p.trim().parse().ok()).collect(),
            _ => Vec::new(),
        }
    }

    /// Shows or hides a calendar.
    pub fn set_shown(&mut self, id: i64, on: bool) {
        let mut list = self.shown();
        list.retain(|x| *x != id);
        if on {
            list.push(id);
        }
        list.sort_unstable();
        self.set(
            "display_event_types",
            Value::Array(list.iter().map(|x| json!(x.to_string())).collect()),
        );
    }

    /// The phone-account calendars shown (Android's ids).
    pub fn account_calendars(&self) -> Vec<i64> {
        self.text("caldav_synced_calendar_ids")
            .split(',')
            .filter_map(|p| p.trim().parse().ok())
            .collect()
    }

    /// The default reminders for a new event: the last event's (when "Same as the last event" is on) or the three
    /// chosen ones.
    pub fn new_reminders(&self) -> [i32; 3] {
        let keys = if self.on("use_previous_event_reminders") {
            [
                "reminder_minutes",
                "reminder_minutes_2",
                "reminder_minutes_3",
            ]
        } else {
            [
                "default_reminder_1",
                "default_reminder_2",
                "default_reminder_3",
            ]
        };
        keys.map(|k| self.int(k) as i32)
    }

    /// Remembers the last event's reminders.
    pub fn remember_reminders(&mut self, r: [i32; 3]) {
        self.set("reminder_minutes", json!(r[0]));
        self.set("reminder_minutes_2", json!(r[1]));
        self.set("reminder_minutes_3", json!(r[2]));
    }

    /// Only what goes to another phone (the phone-only ones left out).
    pub fn shareable(&self) -> Map<String, Value> {
        self.values
            .iter()
            .filter(|(k, _)| !PHONE_ONLY.contains(&k.as_str()))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect()
    }

    /// Takes in a settings file from another phone: never the phone-only ones (which calendars show, Show in other
    /// apps; handover §8.4).
    pub fn take_in(&mut self, other: &Map<String, Value>) {
        for (k, v) in other {
            if !PHONE_ONLY.contains(&k.as_str()) {
                self.values.insert(k.clone(), v.clone());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_and_values() {
        let mut s = Settings::default();
        assert_eq!(s.int("default_duration"), 60);
        assert_eq!(s.int("start_weekly_at"), 7);
        assert!(s.on("allow_creating_tasks"));
        s.set_shown(3, true);
        s.set_shown(1, true);
        assert_eq!(s.shown(), vec![1, 3]);
        s.set_shown(3, false);
        assert_eq!(s.shown(), vec![1]);
        assert_eq!(s.new_reminders(), [10, -1, -1]);
    }

    #[test]
    fn a_settings_file_never_changes_which_calendars_show() {
        let mut s = Settings::default();
        s.set_shown(1, true);
        let mut other = Map::new();
        other.insert("display_event_types".into(), json!(["9"]));
        other.insert("week_numbers".into(), json!(true));
        s.take_in(&other);
        assert_eq!(s.shown(), vec![1]);
        assert!(s.on("week_numbers"));
        assert!(!s.shareable().contains_key("display_event_types"));
    }
}
