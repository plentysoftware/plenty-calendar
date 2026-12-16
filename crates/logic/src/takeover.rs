//! 0.20.4's things read once and moved in (handover §9). The old files are only read, never changed:
//!
//! - `databases/events.db` (Room, version 11): copied with its write-ahead log to a scratch folder first (so a
//!   database left mid-write still reads whole), then every calendar, event, task and ticked day;
//! - `shared_prefs/Prefs.xml`: Calendar's settings, the shared settings and App lock;
//! - `plenty_calendar_household.xml`: who calendars are shared with, the server's calendars shown here, what was sent;
//! - `plenty_calendar_links.xml`: linked calendars; `plenty_calendar_android_store.xml`: Show in other apps;
//!   `plenty_calendar_ui.xml`: full month or month with the day;
//! - `files/plenty_recycle_bin.json`: deleted events (kinds `event` and `events`) and calendars (`calendar`), kept in
//!   the new bin with their dates.

use std::fs;
use std::path::Path;

use calendar::household::Household;
use calendar::model::{Attendee, Calendar, Event};
use plenty_store::takeover::{read_left, Pref, MAIN_PREFS};
use serde_json::{json, Map, Value};

use crate::keep::{coll, Kept, Problem};
use crate::phone::Phone;

/// What came across, in counts (nothing personal).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    /// Calendars.
    pub calendars: usize,
    /// Events and tasks.
    pub events: usize,
    /// Ticked days.
    pub ticked: usize,
    /// Settings.
    pub settings: usize,
    /// Linked calendars.
    pub links: usize,
    /// Entries in the bin.
    pub bin: usize,
    /// Rows or files that couldn't be read.
    pub skipped: usize,
    /// Phone accounts' copies left with their accounts.
    pub account_copies: usize,
}

const HOUSEHOLD: &str = "plenty_calendar_household";
const LINKS: &str = "plenty_calendar_links";
const ANDROID_STORE: &str = "plenty_calendar_android_store";
const UI: &str = "plenty_calendar_ui";

fn rows(
    db: &rusqlite::Connection,
    table: &str,
) -> Result<Vec<Map<String, Value>>, rusqlite::Error> {
    let mut st = db.prepare(&format!("SELECT * FROM `{table}`"))?;
    let names: Vec<String> = st.column_names().iter().map(|s| s.to_string()).collect();
    let mut out = Vec::new();
    let mut q = st.query([])?;
    while let Some(r) = q.next()? {
        let mut m = Map::new();
        for (i, n) in names.iter().enumerate() {
            let v = match r.get_ref(i)? {
                rusqlite::types::ValueRef::Null => Value::Null,
                rusqlite::types::ValueRef::Integer(n) => json!(n),
                rusqlite::types::ValueRef::Real(f) => json!(f),
                rusqlite::types::ValueRef::Text(t) => json!(String::from_utf8_lossy(t)),
                rusqlite::types::ValueRef::Blob(_) => Value::Null,
            };
            m.insert(n.clone(), v);
        }
        out.push(m);
    }
    Ok(out)
}

/// A table's rows, column → value.
pub type Rows = Vec<Map<String, Value>>;

/// Reads 0.20.4's database: (events, calendars, tasks, placed widgets) rows.
pub fn read_database(db_file: &Path, scratch: &Path) -> Option<(Rows, Rows, Rows, Rows)> {
    if !db_file.exists() {
        return None;
    }
    fs::create_dir_all(scratch).ok()?;
    let copy = scratch.join("events-takeover.db");
    fs::copy(db_file, &copy).ok()?;
    for ext in ["-wal", "-shm"] {
        let from = db_file.with_file_name(format!("events.db{ext}"));
        let to = scratch.join(format!("events-takeover.db{ext}"));
        let _ = fs::remove_file(&to);
        if from.exists() {
            let _ = fs::copy(&from, &to);
        }
    }
    let db = rusqlite::Connection::open(&copy).ok()?;
    let events = rows(&db, "events").unwrap_or_default();
    let calendars = rows(&db, "event_types").unwrap_or_default();
    let tasks = rows(&db, "tasks").unwrap_or_default();
    let widgets = rows(&db, "widgets").unwrap_or_default();
    drop(db);
    for ext in ["", "-wal", "-shm"] {
        let _ = fs::remove_file(scratch.join(format!("events-takeover.db{ext}")));
    }
    Some((events, calendars, tasks, widgets))
}

fn plain(m: &std::collections::BTreeMap<String, Pref>) -> Map<String, Value> {
    m.iter().map(|(k, v)| (k.clone(), v.plain())).collect()
}

/// An event as 0.20.4's Gson wrote it in the bin (Kotlin's field names).
pub fn gson_event(v: &Value) -> Option<Event> {
    let o = v.as_object()?;
    let i = |k: &str| o.get(k).and_then(Value::as_i64).unwrap_or(0);
    let s = |k: &str| o.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    let mut e = Event::new();
    e.id = i("id");
    e.start_ts = i("startTS");
    e.end_ts = i("endTS");
    e.title = s("title");
    e.location = s("location");
    e.description = s("description");
    for n in 0..3 {
        if let Some(m) = e.reminder_minutes.get_mut(n) {
            *m = o
                .get(&format!("reminder{}Minutes", n + 1))
                .and_then(Value::as_i64)
                .unwrap_or(-1) as i32;
        }
        if let Some(t) = e.reminder_types.get_mut(n) {
            *t = i(&format!("reminder{}Type", n + 1)) as i32;
        }
    }
    e.repeat_interval = i("repeatInterval") as i32;
    e.repeat_rule = i("repeatRule") as i32;
    e.repeat_limit = i("repeatLimit");
    e.repetition_exceptions = calendar::model::string_list(o.get("repetitionExceptions"));
    e.attendees = o
        .get("attendees")
        .and_then(Value::as_array)
        .map(|a| a.iter().map(Attendee::from_json).collect())
        .unwrap_or_default();
    e.import_id = s("importId");
    e.time_zone = s("timeZone");
    e.flags = i("flags") as i32 & !calendar::model::FLAG_IS_IN_PAST;
    e.calendar = o.get("calendarId").and_then(Value::as_i64).unwrap_or(1);
    e.parent_id = i("parentId");
    e.last_updated = i("lastUpdated");
    let src = s("source");
    if !src.is_empty() {
        e.source = src;
    }
    e.availability = i("availability") as i32;
    e.access_level = i("accessLevel") as i32;
    e.color = i("color") as i32;
    e.kind = i("type") as i32;
    e.status = o.get("status").and_then(Value::as_i64).unwrap_or(1) as i32;
    (e.start_ts != 0 || !e.title.is_empty()).then_some(e)
}

/// Takes 0.20.4's things over, once. Returns what came across; the old files stay as they were.
pub fn take_over(kept: &mut Kept, phone: &dyn Phone) -> Result<Report, Problem> {
    let mut r = Report::default();
    if kept.state.taken_over {
        return Ok(r);
    }
    let Some(app) = phone.app_dir() else {
        kept.state.taken_over = true;
        return Ok(r);
    };
    let now = phone.now();
    // the database
    if let Some((events, calendars, tasks, widgets)) =
        read_database(&app.join("databases").join("events.db"), kept.dir())
    {
        // each placed list widget's own set-up (how far ahead, the header)
        for w in widgets {
            let Some(id) = w.get("widget_id").and_then(Value::as_i64) else {
                continue;
            };
            let header = match w.get("header") {
                Some(Value::Bool(b)) => *b,
                Some(v) => v.as_i64() != Some(0),
                None => true,
            };
            kept.state.widgets.insert(
                id.to_string(),
                json!({"period": w.get("period").and_then(Value::as_i64).unwrap_or(-1), "header": header}),
            );
        }
        let t = calendar::takeover::take(&events, &calendars, &tasks);
        r.skipped += t.skipped;
        r.account_copies = t.account_copies;
        for c in t.calendars {
            kept.save_calendar(c, now)?;
            r.calendars += 1;
        }
        for e in t.events {
            kept.save_event(e, now)?;
            r.events += 1;
        }
        for x in t.ticked {
            kept.tick(x.task, x.start_ts, true, now)?;
            r.ticked += 1;
        }
    }
    // settings
    let left = read_left(&app, &[MAIN_PREFS, HOUSEHOLD, LINKS, ANDROID_STORE, UI]);
    r.skipped += left.unreadable.len();
    let empty = Default::default();
    let main = plain(left.prefs.get(MAIN_PREFS).unwrap_or(&empty));
    if !main.is_empty() {
        let s = calendar::takeover::settings_from(&main);
        r.settings = s.len();
        for (k, v) in s {
            // string sets come as lists; display_event_types stays a list of numbers as text
            kept.state.settings.set(&k, v);
        }
        kept.state.shared = plenty_ui::shared::Shared::from_prefs(&main);
        kept.state.lock = plenty_ui::lock::Lock::from_prefs(&main);
    }
    let house = plain(left.prefs.get(HOUSEHOLD).unwrap_or(&empty));
    if !house.is_empty() {
        let text = |k: &str| house.get(k).and_then(Value::as_str).map(str::to_string);
        let set = |k: &str| -> Vec<String> {
            house
                .get(k)
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default()
        };
        let flag = |k: &str| house.get(k).and_then(Value::as_bool).unwrap_or(false);
        kept.state.household = Household::from_prefs(&text, &set, &flag);
    }
    let links = plain(left.prefs.get(LINKS).unwrap_or(&empty));
    if let Some(text) = links.get("links").and_then(Value::as_str) {
        kept.state.links = calendar::links::read_all(text);
        r.links = kept.state.links.len();
    }
    let store = plain(left.prefs.get(ANDROID_STORE).unwrap_or(&empty));
    kept.state.own.mirror_on = store.get("on").and_then(Value::as_bool).unwrap_or(false);
    let ui = plain(left.prefs.get(UI).unwrap_or(&empty));
    if let Some(full) = ui.get("month_full").and_then(Value::as_bool) {
        kept.state.settings.set("month_full", json!(full));
    }
    // the bin
    if let Some(Ok(entries)) = left.bin {
        for b in entries {
            let Ok(v) = serde_json::from_str::<Value>(&b.data) else {
                r.skipped += 1;
                continue;
            };
            match b.kind.as_str() {
                "event" => {
                    if let Some(mut e) = gson_event(&v) {
                        e.id = kept.new_event_id();
                        kept.store
                            .put(coll::EVENT, &e.id.to_string(), e.to_json(), now)?;
                        kept.store.delete(coll::EVENT, &e.id.to_string(), b.at)?;
                        r.bin += 1;
                    }
                }
                "events" => {
                    let list: Vec<Value> = v
                        .as_array()
                        .map(|a| {
                            a.iter()
                                .filter_map(gson_event)
                                .map(|e| e.to_json())
                                .collect()
                        })
                        .unwrap_or_default();
                    let id = format!("all-{}", b.at);
                    kept.store
                        .put(coll::ALL, &id, json!({ "events": list }), now)?;
                    kept.store.delete(coll::ALL, &id, b.at)?;
                    r.bin += 1;
                }
                "calendar" => {
                    // { calendar: {id, title, color, …}, events: [Gson events] }
                    let cal = v.get("calendar").cloned().unwrap_or(Value::Null);
                    let title = cal
                        .get("title")
                        .and_then(Value::as_str)
                        .unwrap_or(&b.title)
                        .to_string();
                    let color = cal.get("color").and_then(Value::as_i64).unwrap_or(0) as i32;
                    let id = kept.new_calendar_id();
                    let mut data = Calendar::new(id, &title, color).to_json();
                    let events: Vec<Value> = v
                        .get("events")
                        .and_then(Value::as_array)
                        .map(|a| {
                            a.iter()
                                .filter_map(gson_event)
                                .map(|mut e| {
                                    e.calendar = id;
                                    e.to_json()
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    if let Value::Object(o) = &mut data {
                        o.insert("_events".into(), Value::Array(events));
                    }
                    kept.store.put(coll::CALENDAR, &id.to_string(), data, now)?;
                    kept.store.delete(coll::CALENDAR, &id.to_string(), b.at)?;
                    r.bin += 1;
                }
                _ => r.skipped += 1,
            }
        }
    }
    kept.state.welcomed = r.events > 0 || r.calendars > 1 || !main.is_empty();
    kept.state.taken_over = true;
    kept.save_state()?;
    phone.log(&format!(
        "takeover: {} calendars, {} events, {} ticked, {} settings, {} links, {} in the bin, {} skipped",
        r.calendars, r.events, r.ticked, r.settings, r.links, r.bin, r.skipped
    ));
    Ok(r)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::phone::fake::Fake;

    #[test]
    fn takes_over_a_database_and_prefs() {
        let dir = tempfile::tempdir().unwrap();
        let app = dir.path();
        fs::create_dir_all(app.join("databases")).unwrap();
        fs::create_dir_all(app.join("shared_prefs")).unwrap();
        let db = rusqlite::Connection::open(app.join("databases/events.db")).unwrap();
        db.execute_batch(
            "CREATE TABLE events (id INTEGER PRIMARY KEY, start_ts INTEGER, end_ts INTEGER, title TEXT, location TEXT, description TEXT, reminder_1_minutes INTEGER, reminder_2_minutes INTEGER, reminder_3_minutes INTEGER, reminder_1_type INTEGER, reminder_2_type INTEGER, reminder_3_type INTEGER, repeat_interval INTEGER, repeat_rule INTEGER, repeat_limit INTEGER, repetition_exceptions TEXT, attendees TEXT, import_id TEXT, time_zone TEXT, flags INTEGER, event_type INTEGER, parent_id INTEGER, last_updated INTEGER, source TEXT, availability INTEGER, access_level INTEGER, color INTEGER, type INTEGER, status INTEGER);
             CREATE TABLE event_types (id INTEGER PRIMARY KEY, title TEXT, color INTEGER, caldav_calendar_id INTEGER, caldav_display_name TEXT, caldav_email TEXT, type INTEGER);
             CREATE TABLE tasks (id INTEGER PRIMARY KEY, task_id INTEGER, start_ts INTEGER, flags INTEGER);
             INSERT INTO event_types VALUES (1, 'Local calendar', -13684885, 0, '', '', 0);
             INSERT INTO events VALUES (5, 1797204600, 1797208200, 'Footy', '', '', 10, -1, -1, 0, 0, 0, 604800, 1, 0, '[\"20261221\"]', '', '', '', 0, 1, 0, 0, 'simple-calendar', 0, 0, 0, 0, 1);",
        )
        .unwrap();
        drop(db);
        fs::write(
            app.join("shared_prefs/Prefs.xml"),
            "<?xml version='1.0' encoding='utf-8' standalone='yes' ?><map><boolean name=\"week_numbers\" value=\"true\" /><int name=\"default_duration\" value=\"30\" /></map>",
        )
        .unwrap();
        let phone = Fake::new(app.to_path_buf());
        let mut k = Kept::open(&phone).unwrap();
        let r = take_over(&mut k, &phone).unwrap();
        assert_eq!((r.calendars, r.events), (1, 1));
        assert!(k.state.settings.on("week_numbers"));
        assert_eq!(k.state.settings.int("default_duration"), 30);
        assert_eq!(k.events[0].repetition_exceptions, vec!["20261221"]);
        assert!(k.state.welcomed && k.state.taken_over);
        // a second time does nothing
        assert_eq!(take_over(&mut k, &phone).unwrap(), Report::default());
    }
}
