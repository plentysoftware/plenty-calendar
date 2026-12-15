//! An event, a task and a calendar, as 0.20.4 keeps them (its Room database `events.db`, version 11: tables `events`,
//! `event_types`, `tasks`). The fields, units and numbers are the same, so an event goes in and out unchanged: moments
//! in seconds since 1970, colours as Android's signed ARGB, repeat fields as Fossify's, reminders in minutes (-1 off).
//!
//! What's kept in Plenty Core's store is the JSON [`Event::to_json`] writes: the database's own column names, plus the
//! rewrite's `shift` (the saved shift an event was made from), and any field a newer app wrote that this one doesn't
//! know, kept as it is.

use serde_json::{json, Map, Value};

/// A reminder that's off.
pub const REMINDER_OFF: i32 = -1;
/// A notification reminder.
pub const REMINDER_NOTIFICATION: i32 = 0;
/// An email reminder (phone-account calendars).
pub const REMINDER_EMAIL: i32 = 1;

/// An event (`type`).
pub const TYPE_EVENT: i32 = 0;
/// A task.
pub const TYPE_TASK: i32 = 1;

/// All day (`flags`).
pub const FLAG_ALL_DAY: i32 = 1;
/// Past (worked out when shown; not meaningful when kept).
pub const FLAG_IS_IN_PAST: i32 = 2;
/// A birthday or anniversary without a year.
pub const FLAG_MISSING_YEAR: i32 = 4;
/// A ticked task.
pub const FLAG_TASK_COMPLETED: i32 = 8;

/// Seconds in a day, week, month and year as 0.20.4's `repeat_interval` counts them (a month and a year aren't exact:
/// the calendar's own months and years are used).
pub const DAY: i32 = 86_400;
/// A week.
pub const WEEK: i32 = 604_800;
/// A month (0.20.4's marker value).
pub const MONTH: i32 = 2_592_001;
/// A year.
pub const YEAR: i32 = 31_536_000;

/// Monthly and yearly `repeat_rule`: the same day of the month ("the 25th").
pub const REPEAT_SAME_DAY: i32 = 1;
/// The same weekday, the last one when the first was the last ("the last Sunday").
pub const REPEAT_ORDER_WEEKDAY_USE_LAST: i32 = 2;
/// The last day of the month.
pub const REPEAT_LAST_DAY: i32 = 3;
/// The same weekday by its number ("the fourth Sunday").
pub const REPEAT_ORDER_WEEKDAY: i32 = 4;

/// Made in the app (`source`).
pub const SOURCE_SIMPLE_CALENDAR: &str = "simple-calendar";
/// Brought in from a file, a link or the server.
pub const SOURCE_IMPORTED_ICS: &str = "imported-ics";
/// A contact's birthday.
pub const SOURCE_CONTACT_BIRTHDAY: &str = "contact-birthday";
/// A contact's anniversary.
pub const SOURCE_CONTACT_ANNIVERSARY: &str = "contact-anniversary";
/// A holiday made by Manage holidays (0.20.4's prefix, then the holiday's key).
pub const MANAGED_HOLIDAY_PREFIX: &str = "managed-holiday:";

/// Android's event status: tentative.
pub const STATUS_TENTATIVE: i32 = 0;
/// Confirmed (the default).
pub const STATUS_CONFIRMED: i32 = 1;
/// Cancelled.
pub const STATUS_CANCELLED: i32 = 2;

/// A calendar's kind (`event_types.type`): an ordinary one.
pub const CAL_OTHER: i32 = 0;
/// The Birthdays calendar.
pub const CAL_BIRTHDAYS: i32 = 1;
/// The Anniversaries calendar.
pub const CAL_ANNIVERSARIES: i32 = 2;
/// A holidays calendar.
pub const CAL_HOLIDAYS: i32 = 3;

/// The calendar every install starts with ("Local calendar").
pub const LOCAL_CALENDAR_ID: i64 = 1;

/// Longest title, place and description kept (0.20.4's limits on what comes from outside).
pub const MAX_TITLE: usize = 500;
/// Longest description.
pub const MAX_DESCRIPTION: usize = 20_000;

/// Someone invited to an event (phone-account calendars).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Attendee {
    /// The contact's number, or 0.
    pub contact_id: i64,
    /// Their name.
    pub name: String,
    /// Their email.
    pub email: String,
    /// Android's attendee status.
    pub status: i32,
    /// A photo's address (not used by the rewrite; kept).
    pub photo_uri: String,
    /// It's the person using the phone.
    pub is_me: bool,
    /// Android's relationship.
    pub relationship: i32,
}

impl Attendee {
    /// As 0.20.4's Gson wrote it.
    pub fn to_json(&self) -> Value {
        json!({
            "contactId": self.contact_id, "name": self.name, "email": self.email, "status": self.status,
            "photoUri": self.photo_uri, "isMe": self.is_me, "relationship": self.relationship,
        })
    }

    /// From 0.20.4's Gson form (missing fields default).
    pub fn from_json(v: &Value) -> Attendee {
        Attendee {
            contact_id: v.get("contactId").and_then(Value::as_i64).unwrap_or(0),
            name: text(v, "name"),
            email: text(v, "email"),
            status: int(v, "status", 0),
            photo_uri: text(v, "photoUri"),
            is_me: v.get("isMe").and_then(Value::as_bool).unwrap_or(false),
            relationship: int(v, "relationship", 0),
        }
    }

    /// The name shown: their name, else their email.
    pub fn shown(&self) -> &str {
        if self.name.is_empty() {
            &self.email
        } else {
            &self.name
        }
    }
}

/// One reminder: minutes before, and how (notification or email).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reminder {
    /// Minutes before the start (negative: after).
    pub minutes: i32,
    /// [`REMINDER_NOTIFICATION`] or [`REMINDER_EMAIL`].
    pub kind: i32,
}

/// An event or a task.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Event {
    /// Its number on this phone (0.20.4's `id`; the server names this phone's own events `<device>.<id>`).
    pub id: i64,
    /// When it starts (seconds). All day: midnight on the phone's clock on its first day.
    pub start_ts: i64,
    /// When it ends (seconds). All day: noon on its last day. A task: its start.
    pub end_ts: i64,
    /// Its title.
    pub title: String,
    /// Where.
    pub location: String,
    /// Its description.
    pub description: String,
    /// Up to three reminders, minutes before (-1 off).
    pub reminder_minutes: [i32; 3],
    /// How each reminder goes off.
    pub reminder_types: [i32; 3],
    /// 0.20.4's repeat: seconds between (0 doesn't repeat), see [`DAY`], [`WEEK`], [`MONTH`], [`YEAR`].
    pub repeat_interval: i32,
    /// Weekly: the weekdays as bits (Monday 1, Tuesday 2 … Sunday 64). Monthly and yearly: [`REPEAT_SAME_DAY`] etc.
    pub repeat_rule: i32,
    /// 0 forever, a moment (seconds) to repeat until, or minus how many times.
    pub repeat_limit: i64,
    /// Days it doesn't happen on (`YYYYMMDD`).
    pub repetition_exceptions: Vec<String>,
    /// People invited.
    pub attendees: Vec<Attendee>,
    /// Where it came from: `plenty-connect:<record>`, a file's UID, a phone account's event.
    pub import_id: String,
    /// Its own time zone ("" the phone's).
    pub time_zone: String,
    /// [`FLAG_ALL_DAY`] and the others.
    pub flags: i32,
    /// Its calendar (`event_type`).
    pub calendar: i64,
    /// The repeating event this one occurrence was split from, or 0.
    pub parent_id: i64,
    /// When it last changed (ms).
    pub last_updated: i64,
    /// [`SOURCE_SIMPLE_CALENDAR`] and the others.
    pub source: String,
    /// Busy 0, free 1 (Android's).
    pub availability: i32,
    /// Android's access level (0 default, 1 confidential, 2 private, 3 public).
    pub access_level: i32,
    /// Its own colour, or 0 for the calendar's.
    pub color: i32,
    /// [`TYPE_EVENT`] or [`TYPE_TASK`].
    pub kind: i32,
    /// [`STATUS_CONFIRMED`] and the others.
    pub status: i32,
    /// The saved shift it was made from ("" none; new in 0.21.0).
    pub shift: String,
    /// Fields a newer app wrote that this one doesn't know, kept as they are.
    pub extra: Map<String, Value>,
}

/// The keys [`Event::to_json`] writes (anything else goes to `extra`).
const EVENT_KEYS: [&str; 30] = [
    "id",
    "start_ts",
    "end_ts",
    "title",
    "location",
    "description",
    "reminder_1_minutes",
    "reminder_2_minutes",
    "reminder_3_minutes",
    "reminder_1_type",
    "reminder_2_type",
    "reminder_3_type",
    "repeat_interval",
    "repeat_rule",
    "repeat_limit",
    "repetition_exceptions",
    "attendees",
    "import_id",
    "time_zone",
    "flags",
    "event_type",
    "parent_id",
    "last_updated",
    "source",
    "availability",
    "access_level",
    "color",
    "type",
    "status",
    "shift",
];

fn text(v: &Value, k: &str) -> String {
    v.get(k).and_then(Value::as_str).unwrap_or("").to_string()
}

fn int(v: &Value, k: &str, default: i32) -> i32 {
    v.get(k)
        .and_then(Value::as_i64)
        .and_then(|n| i32::try_from(n).ok())
        .unwrap_or(default)
}

fn long(v: &Value, k: &str) -> i64 {
    v.get(k).and_then(Value::as_i64).unwrap_or(0)
}

impl Event {
    /// A new, empty event with 0.20.4's defaults.
    pub fn new() -> Event {
        Event {
            reminder_minutes: [REMINDER_OFF; 3],
            calendar: LOCAL_CALENDAR_ID,
            source: SOURCE_SIMPLE_CALENDAR.into(),
            status: STATUS_CONFIRMED,
            ..Event::default()
        }
    }

    /// It lasts all day.
    pub fn all_day(&self) -> bool {
        self.flags & FLAG_ALL_DAY != 0
    }

    /// Sets or clears all day.
    pub fn set_all_day(&mut self, on: bool) {
        self.flags = if on {
            self.flags | FLAG_ALL_DAY
        } else {
            self.flags & !FLAG_ALL_DAY
        };
    }

    /// It's a task.
    pub fn is_task(&self) -> bool {
        self.kind == TYPE_TASK
    }

    /// A task that's ticked (a one-off one; repeating ones are ticked per day in `tasks`).
    pub fn completed(&self) -> bool {
        self.is_task() && self.flags & FLAG_TASK_COMPLETED != 0
    }

    /// A birthday or anniversary with no year.
    pub fn missing_year(&self) -> bool {
        self.flags & FLAG_MISSING_YEAR != 0
    }

    /// It repeats.
    pub fn repeats(&self) -> bool {
        self.repeat_interval != 0
    }

    /// The reminders that are on.
    pub fn reminders(&self) -> Vec<Reminder> {
        self.reminder_minutes
            .iter()
            .zip(self.reminder_types.iter())
            .filter(|(m, _)| **m != REMINDER_OFF)
            .map(|(m, k)| Reminder {
                minutes: *m,
                kind: *k,
            })
            .collect()
    }

    /// Sets up to three reminders (the rest off).
    pub fn set_reminders(&mut self, list: &[Reminder]) {
        self.reminder_minutes = [REMINDER_OFF; 3];
        self.reminder_types = [REMINDER_NOTIFICATION; 3];
        for (i, r) in list.iter().take(3).enumerate() {
            if let (Some(m), Some(k)) = (
                self.reminder_minutes.get_mut(i),
                self.reminder_types.get_mut(i),
            ) {
                *m = r.minutes;
                *k = r.kind;
            }
        }
    }

    /// The Plenty Connect record it came from (`plenty-connect:<id>`), if it did.
    pub fn record(&self) -> Option<&str> {
        self.import_id.strip_prefix(crate::wire::IMPORT_PREFIX)
    }

    /// The event as kept: the database's column names.
    pub fn to_json(&self) -> Value {
        let mut m = self.extra.clone();
        let mut put = |k: &str, v: Value| {
            m.insert(k.to_string(), v);
        };
        put("id", json!(self.id));
        put("start_ts", json!(self.start_ts));
        put("end_ts", json!(self.end_ts));
        put("title", json!(self.title));
        put("location", json!(self.location));
        put("description", json!(self.description));
        for i in 0..3 {
            put(
                &format!("reminder_{}_minutes", i + 1),
                json!(self
                    .reminder_minutes
                    .get(i)
                    .copied()
                    .unwrap_or(REMINDER_OFF)),
            );
            put(
                &format!("reminder_{}_type", i + 1),
                json!(self.reminder_types.get(i).copied().unwrap_or(0)),
            );
        }
        put("repeat_interval", json!(self.repeat_interval));
        put("repeat_rule", json!(self.repeat_rule));
        put("repeat_limit", json!(self.repeat_limit));
        put("repetition_exceptions", json!(self.repetition_exceptions));
        put(
            "attendees",
            Value::Array(self.attendees.iter().map(Attendee::to_json).collect()),
        );
        put("import_id", json!(self.import_id));
        put("time_zone", json!(self.time_zone));
        put("flags", json!(self.flags & !FLAG_IS_IN_PAST));
        put("event_type", json!(self.calendar));
        put("parent_id", json!(self.parent_id));
        put("last_updated", json!(self.last_updated));
        put("source", json!(self.source));
        put("availability", json!(self.availability));
        put("access_level", json!(self.access_level));
        put("color", json!(self.color));
        put("type", json!(self.kind));
        put("status", json!(self.status));
        if !self.shift.is_empty() {
            put("shift", json!(self.shift));
        } else {
            m.remove("shift");
        }
        Value::Object(m)
    }

    /// An event from what's kept (or None when it isn't one).
    pub fn from_json(v: &Value) -> Option<Event> {
        let o = v.as_object()?;
        let mut e = Event::new();
        e.id = long(v, "id");
        e.start_ts = long(v, "start_ts");
        e.end_ts = long(v, "end_ts");
        e.title = text(v, "title");
        e.location = text(v, "location");
        e.description = text(v, "description");
        for i in 0..3 {
            if let Some(m) = e.reminder_minutes.get_mut(i) {
                *m = int(v, &format!("reminder_{}_minutes", i + 1), REMINDER_OFF);
            }
            if let Some(t) = e.reminder_types.get_mut(i) {
                *t = int(v, &format!("reminder_{}_type", i + 1), 0);
            }
        }
        e.repeat_interval = int(v, "repeat_interval", 0);
        e.repeat_rule = int(v, "repeat_rule", 0);
        e.repeat_limit = long(v, "repeat_limit");
        e.repetition_exceptions = string_list(v.get("repetition_exceptions"));
        e.attendees = v
            .get("attendees")
            .and_then(Value::as_array)
            .map(|a| a.iter().map(Attendee::from_json).collect())
            .unwrap_or_default();
        e.import_id = text(v, "import_id");
        e.time_zone = text(v, "time_zone");
        e.flags = int(v, "flags", 0) & !FLAG_IS_IN_PAST;
        e.calendar = v
            .get("event_type")
            .and_then(Value::as_i64)
            .unwrap_or(LOCAL_CALENDAR_ID);
        e.parent_id = long(v, "parent_id");
        e.last_updated = long(v, "last_updated");
        e.source = o
            .get("source")
            .and_then(Value::as_str)
            .unwrap_or(SOURCE_SIMPLE_CALENDAR)
            .to_string();
        e.availability = int(v, "availability", 0);
        e.access_level = int(v, "access_level", 0);
        e.color = int(v, "color", 0);
        e.kind = int(v, "type", TYPE_EVENT);
        e.status = int(v, "status", STATUS_CONFIRMED);
        e.shift = text(v, "shift");
        e.extra = o
            .iter()
            .filter(|(k, _)| !EVENT_KEYS.contains(&k.as_str()))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        Some(e)
    }
}

/// A list of strings from JSON: a real list, or 0.20.4's Gson text of one (`["20261214"]`, or a bare `20261214`).
pub fn string_list(v: Option<&Value>) -> Vec<String> {
    match v {
        Some(Value::Array(a)) => a
            .iter()
            .filter_map(|x| x.as_str().map(str::to_string))
            .collect(),
        Some(Value::String(s)) => gson_strings(s),
        _ => Vec::new(),
    }
}

/// 0.20.4's `Converters.jsonToStringList`: `["a","b"]`, or a bare value that's wrapped in brackets first; anything
/// unreadable is an empty list.
pub fn gson_strings(s: &str) -> Vec<String> {
    let t = s.trim();
    if t.is_empty() {
        return Vec::new();
    }
    let wrapped = if t.starts_with('[') {
        t.to_string()
    } else {
        format!("[{t}]")
    };
    match serde_json::from_str::<Value>(&wrapped) {
        Ok(Value::Array(a)) => a
            .iter()
            .map(|x| match x {
                Value::String(s) => s.clone(),
                other => other.to_string(),
            })
            .collect(),
        _ => {
            // Gson is lenient: unquoted values inside brackets ([20261214, 20261215])
            wrapped
                .trim_start_matches('[')
                .trim_end_matches(']')
                .split(',')
                .map(|p| p.trim().trim_matches('"').to_string())
                .filter(|p| !p.is_empty())
                .collect()
        }
    }
}

/// A calendar (0.20.4's `event_types`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Calendar {
    /// Its number on this phone.
    pub id: i64,
    /// Its name.
    pub title: String,
    /// Its colour (Android's signed ARGB).
    pub color: i32,
    /// A phone account's calendar mirrored by 0.20.4 (its number in Android's store), or 0.
    pub caldav_calendar_id: i64,
    /// That calendar's name.
    pub caldav_display_name: String,
    /// That calendar's account.
    pub caldav_email: String,
    /// [`CAL_OTHER`], [`CAL_BIRTHDAYS`], [`CAL_ANNIVERSARIES`] or [`CAL_HOLIDAYS`].
    pub kind: i32,
    /// Fields a newer app wrote, kept.
    pub extra: Map<String, Value>,
}

impl Calendar {
    /// A new calendar.
    pub fn new(id: i64, title: &str, color: i32) -> Calendar {
        Calendar {
            id,
            title: title.to_string(),
            color,
            ..Calendar::default()
        }
    }

    /// One of a phone account's calendars, as 0.20.4 mirrored them.
    pub fn is_account(&self) -> bool {
        self.caldav_calendar_id != 0
    }

    /// Its name as shown (0.20.4's `getDisplayTitle`).
    pub fn shown(&self) -> String {
        if self.caldav_calendar_id == 0 {
            self.title.clone()
        } else {
            format!("{} ({})", self.caldav_display_name, self.caldav_email)
        }
    }

    /// As kept: the database's column names.
    pub fn to_json(&self) -> Value {
        let mut m = self.extra.clone();
        m.insert("id".into(), json!(self.id));
        m.insert("title".into(), json!(self.title));
        m.insert("color".into(), json!(self.color));
        m.insert("caldav_calendar_id".into(), json!(self.caldav_calendar_id));
        m.insert(
            "caldav_display_name".into(),
            json!(self.caldav_display_name),
        );
        m.insert("caldav_email".into(), json!(self.caldav_email));
        m.insert("type".into(), json!(self.kind));
        Value::Object(m)
    }

    /// From what's kept.
    pub fn from_json(v: &Value) -> Option<Calendar> {
        let o = v.as_object()?;
        let keys = [
            "id",
            "title",
            "color",
            "caldav_calendar_id",
            "caldav_display_name",
            "caldav_email",
            "type",
        ];
        Some(Calendar {
            id: long(v, "id"),
            title: text(v, "title"),
            color: int(v, "color", 0),
            caldav_calendar_id: long(v, "caldav_calendar_id"),
            caldav_display_name: text(v, "caldav_display_name"),
            caldav_email: text(v, "caldav_email"),
            kind: int(v, "type", CAL_OTHER),
            extra: o
                .iter()
                .filter(|(k, _)| !keys.contains(&k.as_str()))
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect(),
        })
    }
}

/// One day of a repeating task ticked (0.20.4's `tasks` table): the task and the occurrence's start.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Ticked {
    /// The task's id.
    pub task: i64,
    /// That occurrence's start (seconds).
    pub start_ts: i64,
    /// Its flags ([`FLAG_TASK_COMPLETED`] when ticked).
    pub flags: i32,
}

/// An Android colour (signed ARGB) as `#RRGGBB`.
pub fn hex(color: i32) -> String {
    format!("#{:06X}", (color as u32) & 0xFF_FFFF)
}

/// `#RRGGBB` (or `#AARRGGBB`, or a CSS name 0.20.4's files used) as an Android colour, or None.
pub fn parse_hex(s: &str) -> Option<i32> {
    let t = s.trim().trim_start_matches('#');
    let n = u32::from_str_radix(t, 16).ok()?;
    match t.len() {
        6 => Some((0xFF00_0000 | n) as i32),
        8 => Some(n as i32),
        _ => None,
    }
}

/// The colour as `0xRRGGBB`.
pub fn rgb(color: i32) -> u32 {
    (color as u32) & 0xFF_FFFF
}

/// Dark or light text on a colour, whichever reads better (black on light colours, white on dark ones).
pub fn text_on(color: i32) -> u32 {
    let c = rgb(color);
    let lin = |x: u32| {
        let v = f64::from(x & 0xFF) / 255.0;
        if v <= 0.039_28 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    let l = 0.2126 * lin(c >> 16) + 0.7152 * lin(c >> 8) + 0.0722 * lin(c);
    // contrast with white vs with black
    if (1.05) / (l + 0.05) >= (l + 0.05) / 0.05 {
        0xFF_FFFF
    } else {
        0x00_0000
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_event_round_trips_with_unknown_fields() {
        let mut e = Event::new();
        e.id = 42;
        e.title = "Footy".into();
        e.start_ts = 1_797_204_600;
        e.end_ts = e.start_ts + 3600;
        e.repetition_exceptions = vec!["20261221".into()];
        e.attendees = vec![Attendee {
            name: "Sam".into(),
            email: "sam@example.org".into(),
            ..Attendee::default()
        }];
        e.shift = "s1".into();
        let mut v = e.to_json();
        v.as_object_mut()
            .unwrap()
            .insert("newer".into(), json!({"a": 1}));
        let back = Event::from_json(&v).unwrap();
        assert_eq!(back.title, "Footy");
        assert_eq!(back.extra.get("newer"), Some(&json!({"a": 1})));
        assert_eq!(back.to_json(), v);
    }

    #[test]
    fn gson_lists() {
        assert_eq!(gson_strings("[\"20261214\",\"20261215\"]").len(), 2);
        assert_eq!(gson_strings("20261214"), vec!["20261214"]);
        assert_eq!(gson_strings("[20261214, 20261215]").len(), 2);
        assert!(gson_strings("").is_empty());
    }

    #[test]
    fn colours() {
        assert_eq!(hex(0xFF2E_2A6Bu32 as i32), "#2E2A6B");
        assert_eq!(parse_hex("#2E2A6B"), Some(0xFF2E_2A6Bu32 as i32));
        assert_eq!(text_on(0xFF2E_2A6Bu32 as i32), 0xFF_FFFF);
        assert_eq!(text_on(0xFFFF_EB3Bu32 as i32), 0);
    }

    #[test]
    fn reminders() {
        let mut e = Event::new();
        e.set_reminders(&[Reminder {
            minutes: 10,
            kind: REMINDER_NOTIFICATION,
        }]);
        assert_eq!(e.reminders().len(), 1);
        assert_eq!(e.reminder_minutes, [10, -1, -1]);
    }
}
