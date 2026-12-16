//! What's kept (handover §9). Plenty Core's store holds every calendar, event, task and saved shift (the engine's
//! JSON: 0.20.4's own column names, unknown fields kept), under 0.20.4's own numbers so Plenty Connect's records
//! (`<device>.<number>`) and the mirror maps still find them. Deleting goes to the store's 30-day bin (family answer
//! 36): one event, a calendar with every event in it, or "Every event" as one entry. Beside the store,
//! `calendar-app.json` keeps the settings, the household's bookkeeping, linked calendars, Show in other apps, the
//! shared settings, App lock, Backups and Plenty Connect's place.
//!
//! The lists are loaded once and kept in memory; each change writes only what changed.

use std::fs;
use std::path::{Path, PathBuf};

use calendar::household::Household;
use calendar::links::Link;
use calendar::model::{Calendar, Event, Ticked};
use calendar::settings::Settings;
use calendar::shifts::Shift;
use plenty_store::{Store, StoreError};
use plenty_ui::lock::Lock;
use plenty_ui::shared::Shared;
use serde_json::{json, Map, Value};

use crate::phone::Phone;

/// The app's state file, beside the store.
pub const STATE_FILE: &str = "calendar-app.json";

/// The store's collections.
pub mod coll {
    /// Calendars (with the bin: a binned calendar carries its events).
    pub const CALENDAR: &str = "calendar";
    /// Events and tasks (with the bin).
    pub const EVENT: &str = "event";
    /// Ticked days of repeating tasks.
    pub const TICKED: &str = "ticked";
    /// Saved shifts.
    pub const SHIFT: &str = "shift";
    /// "Every event" deleted at once (one bin entry).
    pub const ALL: &str = "events_all";
}

/// Something that stopped keeping, in plain words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem(pub String);

impl std::fmt::Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<StoreError> for Problem {
    fn from(e: StoreError) -> Problem {
        Problem(e.to_string())
    }
}

impl From<std::io::Error> for Problem {
    fn from(_: std::io::Error) -> Problem {
        Problem("The phone's storage couldn't be written. Is it full?".into())
    }
}

/// This phone's own bookkeeping: Plenty Connect's place, Backups, Show in other apps. Never exported, never sent.
#[derive(Debug, Clone, PartialEq)]
pub struct Own {
    /// When the last sync finished (ms), or 0.
    pub last_sync: i64,
    /// The last sync's problem, in plain words.
    pub last_problem: Option<String>,
    /// How often to sync in the background (minutes).
    pub sync_minutes: i64,
    /// What this app sends: calendars and events.
    pub send_events: bool,
    /// What this app sends: its settings.
    pub send_settings: bool,
    /// Where the household pull got to (0.20.4's `calendar_household` place).
    pub since: i64,
    /// This phone's own calendars as last sent: record → (rev, hash).
    pub sent: Map<String, Value>,
    /// Backups: OFF, DAILY or WEEKLY.
    pub backup_every: String,
    /// The folder backups go to.
    pub backup_folder: Option<String>,
    /// A locked copy on Plenty Connect too.
    pub backup_to_connect: bool,
    /// When the last backup was made (ms).
    pub backup_last: i64,
    /// The last backup's problem.
    pub backup_problem: Option<String>,
    /// How many backups stay in the folder.
    pub backup_keep: Option<usize>,
    /// Show in other apps is on (0.20.4's `plenty_calendar_android_store` `on`).
    pub mirror_on: bool,
}

impl Default for Own {
    fn default() -> Self {
        Own {
            last_sync: 0,
            last_problem: None,
            sync_minutes: 15,
            send_events: true,
            send_settings: true,
            since: 0,
            sent: Map::new(),
            backup_every: "OFF".into(),
            backup_folder: None,
            backup_to_connect: false,
            backup_last: 0,
            backup_problem: None,
            backup_keep: None,
            mirror_on: false,
        }
    }
}

impl Own {
    fn to_json(&self) -> Value {
        json!({
            "last_sync": self.last_sync, "last_problem": self.last_problem, "sync_minutes": self.sync_minutes,
            "send_events": self.send_events, "send_settings": self.send_settings, "since": self.since,
            "sent": self.sent, "backup_every": self.backup_every, "backup_folder": self.backup_folder,
            "backup_to_connect": self.backup_to_connect, "backup_last": self.backup_last,
            "backup_problem": self.backup_problem, "backup_keep": self.backup_keep, "mirror_on": self.mirror_on,
        })
    }

    fn from_json(p: &Value) -> Own {
        let b = |k: &str, v: bool| p.get(k).and_then(Value::as_bool).unwrap_or(v);
        let i = |k: &str, v: i64| p.get(k).and_then(Value::as_i64).unwrap_or(v);
        let s = |k: &str| {
            p.get(k)
                .and_then(Value::as_str)
                .filter(|v| !v.is_empty())
                .map(str::to_string)
        };
        Own {
            last_sync: i("last_sync", 0),
            last_problem: s("last_problem"),
            sync_minutes: i("sync_minutes", 15),
            send_events: b("send_events", true),
            send_settings: b("send_settings", true),
            since: i("since", 0),
            sent: p
                .get("sent")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default(),
            backup_every: s("backup_every").unwrap_or_else(|| "OFF".into()),
            backup_folder: s("backup_folder"),
            backup_to_connect: b("backup_to_connect", false),
            backup_last: i("backup_last", 0),
            backup_problem: s("backup_problem"),
            backup_keep: p
                .get("backup_keep")
                .and_then(Value::as_u64)
                .map(|n| n as usize),
            mirror_on: b("mirror_on", false),
        }
    }
}

/// This phone's own state, beside the store.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct State {
    /// Calendar's settings (the shared settings file's keys).
    pub settings: Settings,
    /// Calendars on Plenty Connect (0.20.4's `plenty_calendar_household`).
    pub household: Household,
    /// Linked calendars on this phone.
    pub links: Vec<Link>,
    /// The shared settings (look, accessibility, region, screenshots, the bin): Plenty Core's.
    pub shared: Shared,
    /// App lock.
    pub lock: Lock,
    /// This phone's own bookkeeping.
    pub own: Own,
    /// 0.20.4's things have been taken over (or there were none).
    pub taken_over: bool,
    /// First open is done (or 0.20.4 had events).
    pub welcomed: bool,
    /// The first time something went in the bin was explained.
    pub bin_explained: bool,
    /// Holidays chosen: place keys ("Australia/QLD"), with whether the other days are on.
    pub holidays: Vec<(String, bool)>,
    /// The next number for a new event, and for a new calendar.
    pub next_event: i64,
    /// The next calendar number.
    pub next_calendar: i64,
    /// Snoozed reminders: (event id, occurrence start, when it goes off again, ms).
    pub snoozed: Vec<(i64, i64, i64)>,
    /// Reminders already shown: (event id, occurrence start, minutes) as a key, so none goes off twice.
    pub shown: Vec<String>,
    /// Each placed widget's own set-up, by its number: `alpha` (its background, 0 to 100), and for the list widget
    /// `period` (seconds ahead, -1 today) and `header`.
    pub widgets: Map<String, Value>,
}

impl State {
    fn read(text: &str) -> State {
        let Ok(Value::Object(o)) = serde_json::from_str::<Value>(text) else {
            return State::default();
        };
        let objv = |k: &str| {
            o.get(k)
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default()
        };
        let b = |k: &str| o.get(k).and_then(Value::as_bool).unwrap_or(false);
        State {
            settings: Settings::from(objv("settings")),
            household: Household::from_json(o.get("household").unwrap_or(&Value::Null)),
            links: o
                .get("links")
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Link::from_json).collect())
                .unwrap_or_default(),
            shared: if o.contains_key("Prefs") {
                Shared::from_prefs(&objv("Prefs"))
            } else {
                Shared::default()
            },
            lock: Lock::from_prefs(&objv("lock")),
            own: Own::from_json(o.get("phone").unwrap_or(&Value::Null)),
            taken_over: b("takenOver"),
            welcomed: b("welcomed"),
            bin_explained: b("binExplained"),
            holidays: o
                .get("holidays")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(|x| {
                            Some((
                                x.get(0)?.as_str()?.to_string(),
                                x.get(1).and_then(Value::as_bool).unwrap_or(false),
                            ))
                        })
                        .collect()
                })
                .unwrap_or_default(),
            next_event: o.get("nextEvent").and_then(Value::as_i64).unwrap_or(0),
            next_calendar: o.get("nextCalendar").and_then(Value::as_i64).unwrap_or(0),
            snoozed: o
                .get("snoozed")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(|x| {
                            Some((
                                x.get(0)?.as_i64()?,
                                x.get(1)?.as_i64()?,
                                x.get(2)?.as_i64()?,
                            ))
                        })
                        .collect()
                })
                .unwrap_or_default(),
            shown: o
                .get("shown")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default(),
            widgets: objv("widgets"),
        }
    }

    fn write(&self) -> String {
        json!({
            "settings": Value::Object(self.settings.values.clone()),
            "household": self.household.to_json(),
            "links": self.links.iter().map(Link::to_json).collect::<Vec<_>>(),
            "Prefs": Value::Object(self.shared.to_prefs()),
            "lock": Value::Object(self.lock.to_prefs()),
            "phone": self.own.to_json(),
            "takenOver": self.taken_over,
            "welcomed": self.welcomed,
            "binExplained": self.bin_explained,
            "holidays": self.holidays.iter().map(|(k, o)| json!([k, o])).collect::<Vec<_>>(),
            "nextEvent": self.next_event,
            "nextCalendar": self.next_calendar,
            "snoozed": self.snoozed.iter().map(|(a, b, c)| json!([a, b, c])).collect::<Vec<_>>(),
            "shown": self.shown,
            "widgets": Value::Object(self.widgets.clone()),
        })
        .to_string()
    }
}

/// Everything kept, open.
pub struct Kept {
    /// The store.
    pub store: Store,
    dir: PathBuf,
    /// Calendars (this phone's own, the server's shown here, links, holidays, birthdays).
    pub calendars: Vec<Calendar>,
    /// Events and tasks.
    pub events: Vec<Event>,
    /// Ticked days of repeating tasks.
    pub ticked: Vec<Ticked>,
    /// Saved shifts, in their order.
    pub shifts: Vec<Shift>,
    /// This phone's own state.
    pub state: State,
}

fn ticked_id(t: &Ticked) -> String {
    format!("{}:{}", t.task, t.start_ts)
}

impl Kept {
    /// Opens (or makes) what's kept in `dir`.
    pub fn open_in(dir: &Path) -> Result<Kept, Problem> {
        fs::create_dir_all(dir)?;
        let store = Store::open(dir)?;
        let calendars = store
            .list(coll::CALENDAR)?
            .iter()
            .filter_map(|s| Calendar::from_json(&s.data))
            .collect();
        let events = store
            .list(coll::EVENT)?
            .iter()
            .filter_map(|s| Event::from_json(&s.data))
            .collect();
        let ticked = store
            .list(coll::TICKED)?
            .iter()
            .filter_map(|s| {
                Some(Ticked {
                    task: s.data.get("task")?.as_i64()?,
                    start_ts: s.data.get("start_ts")?.as_i64()?,
                    flags: s.data.get("flags").and_then(Value::as_i64).unwrap_or(0) as i32,
                })
            })
            .collect();
        let mut shifts: Vec<(i64, Shift)> = store
            .list(coll::SHIFT)?
            .iter()
            .filter_map(|s| {
                Some((
                    s.data.get("order").and_then(Value::as_i64).unwrap_or(0),
                    Shift::from_json(&s.data)?,
                ))
            })
            .collect();
        shifts.sort_by_key(|(o, _)| *o);
        let state = fs::read_to_string(dir.join(STATE_FILE))
            .map(|t| State::read(&t))
            .unwrap_or_default();
        Ok(Kept {
            store,
            dir: dir.to_path_buf(),
            calendars,
            events,
            ticked,
            shifts: shifts.into_iter().map(|(_, s)| s).collect(),
            state,
        })
    }

    /// Opens what's kept on the phone.
    pub fn open(phone: &dyn Phone) -> Result<Kept, Problem> {
        let dir = phone
            .data_dir()
            .ok_or_else(|| Problem("The app's folder couldn't be found.".into()))?;
        Kept::open_in(&dir)
    }

    /// The store's folder.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Writes the state file (atomically: a new file, then renamed over the old).
    pub fn save_state(&self) -> Result<(), Problem> {
        let tmp = self.dir.join(format!("{STATE_FILE}.tmp"));
        fs::write(&tmp, self.state.write())?;
        fs::rename(&tmp, self.dir.join(STATE_FILE))?;
        Ok(())
    }

    /// A new event number (never one in use, the bin included).
    pub fn new_event_id(&mut self) -> i64 {
        let used = self.events.iter().map(|e| e.id).max().unwrap_or(0);
        let binned = self
            .store
            .bin(coll::EVENT)
            .unwrap_or_default()
            .iter()
            .filter_map(|s| s.id.parse::<i64>().ok())
            .max()
            .unwrap_or(0);
        let n = used.max(binned).max(self.state.next_event - 1) + 1;
        self.state.next_event = n + 1;
        n
    }

    /// A new calendar number.
    pub fn new_calendar_id(&mut self) -> i64 {
        let used = self.calendars.iter().map(|c| c.id).max().unwrap_or(0);
        let binned = self
            .store
            .bin(coll::CALENDAR)
            .unwrap_or_default()
            .iter()
            .filter_map(|s| s.id.parse::<i64>().ok())
            .max()
            .unwrap_or(0);
        let n = used.max(binned).max(self.state.next_calendar - 1) + 1;
        self.state.next_calendar = n + 1;
        n
    }

    /// One event.
    pub fn event(&self, id: i64) -> Option<&Event> {
        self.events.iter().find(|e| e.id == id)
    }

    /// One calendar.
    pub fn calendar(&self, id: i64) -> Option<&Calendar> {
        self.calendars.iter().find(|c| c.id == id)
    }

    /// Saves an event (added or changed).
    pub fn save_event(&mut self, e: Event, now: i64) -> Result<(), Problem> {
        self.store
            .put(coll::EVENT, &e.id.to_string(), e.to_json(), now)?;
        match self.events.iter_mut().find(|x| x.id == e.id) {
            Some(x) => *x = e,
            None => self.events.push(e),
        }
        Ok(())
    }

    /// Saves many events at once.
    pub fn save_events(&mut self, list: Vec<Event>, now: i64) -> Result<(), Problem> {
        for e in list {
            self.save_event(e, now)?;
        }
        Ok(())
    }

    /// Forgets an event without the bin (replaced by a link's or the server's copy).
    pub fn forget_event(&mut self, id: i64) -> Result<(), Problem> {
        self.store.forget(coll::EVENT, &id.to_string())?;
        self.events.retain(|e| e.id != id);
        self.ticked.retain(|t| t.task != id);
        Ok(())
    }

    /// Deletes an event: to the bin (30 days), or straight away when the bin is off. Events split from it go too.
    pub fn delete_event(&mut self, id: i64, now: i64) -> Result<Vec<i64>, Problem> {
        let mut gone = vec![id];
        gone.extend(
            self.events
                .iter()
                .filter(|e| e.parent_id == id)
                .map(|e| e.id),
        );
        for g in &gone {
            if let Some(e) = self.event(*g).cloned() {
                self.store
                    .put(coll::EVENT, &g.to_string(), e.to_json(), now)?;
                if self.state.shared.use_bin {
                    self.store.delete(coll::EVENT, &g.to_string(), now)?;
                } else {
                    self.store.forget(coll::EVENT, &g.to_string())?;
                }
            }
        }
        self.events.retain(|e| !gone.contains(&e.id));
        Ok(gone)
    }

    /// Saves a calendar.
    pub fn save_calendar(&mut self, c: Calendar, now: i64) -> Result<(), Problem> {
        self.store
            .put(coll::CALENDAR, &c.id.to_string(), c.to_json(), now)?;
        match self.calendars.iter_mut().find(|x| x.id == c.id) {
            Some(x) => *x = c,
            None => self.calendars.push(c),
        }
        Ok(())
    }

    /// Deletes a calendar and every event in it: one bin entry holding them all (0.20.4: deleting a calendar takes
    /// its events to the bin too). The events leave the store's list; they come back with the calendar.
    pub fn delete_calendar(&mut self, id: i64, now: i64) -> Result<(), Problem> {
        let Some(c) = self.calendar(id).cloned() else {
            return Ok(());
        };
        let inside: Vec<Event> = self
            .events
            .iter()
            .filter(|e| e.calendar == id)
            .cloned()
            .collect();
        let mut data = c.to_json();
        if let Value::Object(o) = &mut data {
            o.insert(
                "_events".into(),
                Value::Array(inside.iter().map(Event::to_json).collect()),
            );
        }
        self.store.put(coll::CALENDAR, &id.to_string(), data, now)?;
        if self.state.shared.use_bin {
            self.store.delete(coll::CALENDAR, &id.to_string(), now)?;
        } else {
            self.store.forget(coll::CALENDAR, &id.to_string())?;
        }
        for e in &inside {
            self.store.forget(coll::EVENT, &e.id.to_string())?;
        }
        self.events.retain(|e| e.calendar != id);
        self.calendars.retain(|x| x.id != id);
        self.state.household.forget_calendar(id);
        self.set_calendar_shown(id, false);
        Ok(())
    }

    /// Takes a calendar and its events away without the bin (a server calendar that's gone, a link removed).
    pub fn forget_calendar(&mut self, id: i64) -> Result<(), Problem> {
        let inside: Vec<i64> = self
            .events
            .iter()
            .filter(|e| e.calendar == id)
            .map(|e| e.id)
            .collect();
        for e in inside {
            self.forget_event(e)?;
        }
        self.store.forget(coll::CALENDAR, &id.to_string())?;
        self.calendars.retain(|c| c.id != id);
        Ok(())
    }

    /// Deletes every event (Your data's "Delete every event"): one bin entry.
    pub fn delete_all_events(&mut self, now: i64) -> Result<usize, Problem> {
        let all: Vec<Value> = self.events.iter().map(Event::to_json).collect();
        let n = all.len();
        let id = format!("all-{now}");
        self.store
            .put(coll::ALL, &id, json!({ "events": all }), now)?;
        if self.state.shared.use_bin {
            self.store.delete(coll::ALL, &id, now)?;
        } else {
            self.store.forget(coll::ALL, &id)?;
        }
        for e in std::mem::take(&mut self.events) {
            self.store.forget(coll::EVENT, &e.id.to_string())?;
        }
        Ok(n)
    }

    /// Puts something back from the bin (an event, a calendar with its events, every event).
    pub fn put_back(&mut self, collection: &str, id: &str, now: i64) -> Result<bool, Problem> {
        let Some(s) = self.store.bin(collection)?.into_iter().find(|s| s.id == id) else {
            return Ok(false);
        };
        match collection {
            coll::EVENT => {
                let Some(e) = Event::from_json(&s.data) else {
                    return Ok(false);
                };
                self.store.put_back(coll::EVENT, id)?;
                self.save_event(e, now)?;
            }
            coll::CALENDAR => {
                let mut data = s.data.clone();
                let inside = data
                    .as_object_mut()
                    .and_then(|o| o.remove("_events"))
                    .and_then(|v| v.as_array().cloned())
                    .unwrap_or_default();
                let Some(c) = Calendar::from_json(&data) else {
                    return Ok(false);
                };
                self.store.put_back(coll::CALENDAR, id)?;
                let cid = c.id;
                self.save_calendar(c, now)?;
                self.set_calendar_shown(cid, true);
                for v in inside {
                    if let Some(e) = Event::from_json(&v) {
                        self.save_event(e, now)?;
                    }
                }
            }
            coll::ALL => {
                let list = s
                    .data
                    .get("events")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                self.store.forget(coll::ALL, id)?;
                for v in list {
                    if let Some(e) = Event::from_json(&v) {
                        if self.event(e.id).is_none() {
                            self.save_event(e, now)?;
                        }
                    }
                }
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// Ticks or unticks one time of a task.
    pub fn tick(&mut self, task: i64, start: i64, on: bool, now: i64) -> Result<(), Problem> {
        let Some(mut e) = self.event(task).cloned() else {
            return Ok(());
        };
        if e.repeats() {
            let t = Ticked {
                task,
                start_ts: start,
                flags: if on {
                    calendar::model::FLAG_TASK_COMPLETED
                } else {
                    0
                },
            };
            self.ticked
                .retain(|x| !(x.task == task && x.start_ts == start));
            if on {
                self.store.put(
                    coll::TICKED,
                    &ticked_id(&t),
                    json!({"task": t.task, "start_ts": t.start_ts, "flags": t.flags}),
                    now,
                )?;
                self.ticked.push(t);
            } else {
                self.store.forget(coll::TICKED, &ticked_id(&t))?;
            }
        } else {
            e.flags = if on {
                e.flags | calendar::model::FLAG_TASK_COMPLETED
            } else {
                e.flags & !calendar::model::FLAG_TASK_COMPLETED
            };
            self.save_event(e, now)?;
        }
        Ok(())
    }

    /// Saves every shift in its order.
    pub fn save_shifts(&mut self, list: Vec<Shift>, now: i64) -> Result<(), Problem> {
        let keep: Vec<String> = list.iter().map(|s| s.id.clone()).collect();
        for old in self.store.list(coll::SHIFT)? {
            if !keep.contains(&old.id) {
                self.store.forget(coll::SHIFT, &old.id)?;
            }
        }
        for (i, s) in list.iter().enumerate() {
            let mut v = s.to_json();
            if let Value::Object(o) = &mut v {
                o.insert("order".into(), json!(i));
            }
            self.store.put(coll::SHIFT, &s.id, v, now)?;
        }
        self.shifts = list;
        Ok(())
    }

    /// Shows or hides a calendar in the views. A phone that never chose shows every calendar, so the first choice
    /// starts from "every calendar" (it used to leave only the one just made: Manage holidays hid everything else).
    pub fn set_calendar_shown(&mut self, id: i64, on: bool) {
        if !self
            .state
            .settings
            .values
            .contains_key("display_event_types")
        {
            let all: Vec<i64> = self.calendars.iter().map(|c| c.id).collect();
            for c in all {
                self.state.settings.set_shown(c, true);
            }
        }
        self.state.settings.set_shown(id, on);
    }

    /// Calendars shown in the views. A phone that never chose shows every calendar.
    pub fn shown_calendars(&self) -> Vec<i64> {
        if self
            .state
            .settings
            .values
            .contains_key("display_event_types")
        {
            self.state.settings.shown()
        } else {
            self.calendars.iter().map(|c| c.id).collect()
        }
    }

    /// The calendars a new event can go in (not view-only ones, links or read-only Home Assistant ones).
    pub fn writable(&self) -> Vec<&Calendar> {
        let links: Vec<i64> = self.state.links.iter().map(|l| l.calendar_id).collect();
        let f = calendar::status::Facts {
            joined: true,
            synced: true,
            house: Some(&self.state.household),
            links,
            ..calendar::status::Facts::default()
        };
        self.calendars
            .iter()
            .filter(|c| calendar::status::can_add(&f, c))
            .collect()
    }

    /// The calendar a new event goes in: the one chosen in Settings, else the last used, else the first writable.
    pub fn default_calendar(&self) -> i64 {
        let s = &self.state.settings;
        let chosen = s.int("default_event_type_id");
        let writable: Vec<i64> = self.writable().iter().map(|c| c.id).collect();
        if chosen > 0 && writable.contains(&chosen) {
            return chosen;
        }
        let last = s.int("last_used_local_event_type_id");
        if writable.contains(&last) {
            return last;
        }
        writable
            .first()
            .copied()
            .unwrap_or(calendar::model::LOCAL_CALENDAR_ID)
    }

    /// Makes sure the first calendar exists (a new install's "Local calendar").
    pub fn ensure_first_calendar(&mut self, now: i64) -> Result<(), Problem> {
        if self.calendars.is_empty() {
            let c = Calendar::new(
                calendar::model::LOCAL_CALENDAR_ID,
                &crate::w("regular_event"),
                0xFF2E_2A6Bu32 as i32,
            );
            self.save_calendar(c, now)?;
            self.set_calendar_shown(calendar::model::LOCAL_CALENDAR_ID, true);
            self.save_state()?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_and_bins() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::open_in(dir.path()).unwrap();
        k.ensure_first_calendar(1).unwrap();
        let mut e = Event::new();
        e.id = k.new_event_id();
        e.title = "Footy".into();
        k.save_event(e.clone(), 1).unwrap();
        k.delete_event(e.id, 2).unwrap();
        assert!(k.events.is_empty());
        assert!(k.put_back(coll::EVENT, &e.id.to_string(), 3).unwrap());
        assert_eq!(k.events.len(), 1);
        k.delete_calendar(1, 4).unwrap();
        assert!(k.events.is_empty() && k.calendars.is_empty());
        assert!(k.put_back(coll::CALENDAR, "1", 5).unwrap());
        assert_eq!(k.events.len(), 1);
        let again = Kept::open_in(dir.path()).unwrap();
        assert_eq!(again.events.len(), 1);
        assert!(k.new_event_id() > e.id);
    }
}
