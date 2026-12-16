//! Sync with another device and through a folder (0.20.4's `CalendarPhoneSync`, handover §6.7), through Plenty
//! Core's runner (`plenty_sync::phone::runner`): collection `calendars` holds your own calendars, `events` their
//! events and tasks, in 0.20.4's record shapes exactly (an event as Plenty Connect keeps it, plus its type, flags,
//! colour, skipped days and when it changed), so a phone still on 0.20.4 keeps pairing both ways. New in 0.21.0:
//! `shifts` (your saved shifts) and `links` (your linked calendars' addresses, each fetched on the other device
//! itself); a 0.20.4 phone leaves both alone.
//!
//! Only what doesn't reach the other device another way: link events come from their website, Home Assistant's and
//! other people's calendars from the server, phone accounts' from their account, holidays and birthdays are made on
//! each device. On a device joined to Plenty Connect only "this phone only" calendars go device to device; on one
//! that isn't, all of yours do. Deleting on one device puts it in the other's bin.

use std::sync::{Mutex, MutexGuard};

use calendar::links::Link;
use calendar::model::{Calendar, Event, CAL_OTHER, LOCAL_CALENDAR_ID, SOURCE_SIMPLE_CALENDAR};
use calendar::shifts::Shift;
use calendar::wire;
use plenty_sync::phone::core::{Records, Store as SyncStore};
use serde_json::{json, Map, Value};

use crate::keep::Kept;
use crate::phone::{tz, Phone};

/// The app's key, as other devices know it.
pub const APP: &str = "calendar";
/// The background job that syncs with your other devices and the folder.
pub const JOB: &str = crate::phone::jobs::OTHER;
/// Your calendars.
pub const CALENDARS: &str = "calendars";
/// Their events and tasks.
pub const EVENTS: &str = "events";
/// Saved shifts (new in 0.21.0).
pub const SHIFTS: &str = "shifts";
/// Linked calendars' addresses (new in 0.21.0).
pub const LINKS: &str = "links";
/// Both devices' first calendar ("Local calendar", where new events fall back to) is one calendar, not two.
pub const FIRST: &str = "local-calendar";

/// Calendar's records for the runner.
pub struct CalendarRecords<'a> {
    kept: &'a Mutex<Kept>,
    now: i64,
    zone: jiff::tz::TimeZone,
    joined: bool,
    changed: Mutex<bool>,
}

impl<'a> CalendarRecords<'a> {
    /// Calendar's records now; `joined`: this device is joined to Plenty Connect.
    pub fn new(kept: &'a Mutex<Kept>, phone: &dyn Phone, joined: bool) -> CalendarRecords<'a> {
        CalendarRecords {
            kept,
            now: phone.now(),
            zone: tz(phone),
            joined,
            changed: Mutex::new(false),
        }
    }

    fn t(&self) -> MutexGuard<'_, Kept> {
        self.kept.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn mark(&self) {
        *self.changed.lock().unwrap_or_else(|e| e.into_inner()) = true;
    }

    /// Whether anything changed here.
    pub fn did_change(&self) -> bool {
        *self.changed.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// The calendars that go device to device (see the top).
pub fn included(k: &Kept, joined: bool) -> Vec<Calendar> {
    let links: Vec<i64> = k.state.links.iter().map(|l| l.calendar_id).collect();
    let mirrors = k.state.household.mirror_ids();
    k.calendars
        .iter()
        .filter(|c| {
            !c.is_account()
                && c.kind == CAL_OTHER
                && !links.contains(&c.id)
                && !mirrors.contains(&c.id)
                && (!joined || k.state.household.local_only.contains(&c.id))
        })
        .cloned()
        .collect()
}

/// An event as another device takes it: Plenty Connect's record with what only devices use.
pub fn event_record(e: &Event, zone: &jiff::tz::TimeZone) -> Map<String, Value> {
    let mut m = match wire::event_data(e, &e.calendar.to_string(), zone) {
        Value::Object(m) => m,
        _ => Map::new(),
    };
    m.insert("type".into(), json!(e.kind));
    m.insert("flags".into(), json!(e.flags));
    m.insert("color".into(), json!(e.color));
    m.insert("exceptions".into(), json!(e.repetition_exceptions));
    m.insert("changed".into(), json!(e.last_updated));
    m
}

fn link_record(l: &Link) -> Map<String, Value> {
    let mut m = Map::new();
    m.insert("kind".into(), json!("link"));
    m.insert("name".into(), json!(l.name));
    m.insert("url".into(), json!(l.url));
    m.insert("color".into(), json!(l.color));
    m.insert("every".into(), json!(l.every));
    m
}

fn obj(v: Value) -> Map<String, Value> {
    match v {
        Value::Object(m) => m,
        _ => Map::new(),
    }
}

fn s(d: &Map<String, Value>, k: &str) -> String {
    d.get(k).and_then(Value::as_str).unwrap_or("").to_string()
}

fn int(d: &Map<String, Value>, k: &str) -> Option<i32> {
    d.get(k)
        .and_then(Value::as_i64)
        .and_then(|n| i32::try_from(n).ok())
}

impl SyncStore for CalendarRecords<'_> {
    fn records(&self, collection: &str) -> Result<Records, String> {
        let t = self.t();
        let mut out = Vec::new();
        match collection {
            CALENDARS => {
                for c in included(&t, self.joined) {
                    let mut m = obj(wire::calendar_data(&c.title, c.color));
                    m.insert(
                        "phoneOnly".into(),
                        json!(t.state.household.local_only.contains(&c.id)),
                    );
                    out.push((c.id.to_string(), m));
                }
            }
            EVENTS => {
                let ids: Vec<i64> = included(&t, self.joined).iter().map(|c| c.id).collect();
                for e in t.events.iter().filter(|e| ids.contains(&e.calendar)) {
                    out.push((e.id.to_string(), event_record(e, &self.zone)));
                }
            }
            SHIFTS => {
                for (i, sh) in t.shifts.iter().enumerate() {
                    let mut m = obj(sh.to_json());
                    m.insert("order".into(), json!(i));
                    out.push((sh.id.clone(), m));
                }
            }
            LINKS => {
                for l in &t.state.links {
                    out.push((l.id.clone(), link_record(l)));
                }
            }
            _ => {}
        }
        Ok(out)
    }

    fn shared_id_of(
        &self,
        collection: &str,
        local: &str,
        _data: &Map<String, Value>,
    ) -> Option<String> {
        match collection {
            CALENDARS if local == LOCAL_CALENDAR_ID.to_string() => Some(FIRST.into()),
            SHIFTS => Some(local.to_string()),
            _ => None,
        }
    }

    fn write(
        &self,
        collection: &str,
        local: Option<&str>,
        data: &Map<String, Value>,
    ) -> Result<Option<String>, String> {
        let now = self.now;
        let mut t = self.t();
        let written = match collection {
            CALENDARS => write_calendar(&mut t, local, data, self.joined, now)?,
            EVENTS => write_event(&mut t, local, data, self.joined, now, &self.zone)?,
            SHIFTS => {
                let Some(sh) = Shift::from_json(&Value::Object(data.clone())) else {
                    return Ok(None);
                };
                let mut list: Vec<Shift> = t.shifts.clone();
                let id = sh.id.clone();
                match list.iter().position(|x| x.id == id) {
                    Some(i) => {
                        if let Some(x) = list.get_mut(i) {
                            *x = sh;
                        }
                    }
                    None if list.len() < calendar::shifts::MAX => list.push(sh),
                    None => return Ok(None),
                }
                t.save_shifts(list, now).map_err(|p| p.0)?;
                Some(id)
            }
            LINKS => write_link(&mut t, local, data, now)?,
            _ => None,
        };
        if written.is_some() {
            self.mark();
        }
        Ok(written)
    }

    fn delete(&self, collection: &str, local: &str) -> Result<(), String> {
        let now = self.now;
        let mut t = self.t();
        match collection {
            CALENDARS => {
                let Ok(id) = local.parse::<i64>() else {
                    return Ok(());
                };
                // the first calendar stays (new events fall back to it)
                if id == LOCAL_CALENDAR_ID || t.calendar(id).is_none() {
                    return Ok(());
                }
                t.delete_calendar(id, now).map_err(|p| p.0)?;
                t.save_state().map_err(|p| p.0)?;
            }
            EVENTS => {
                let Ok(id) = local.parse::<i64>() else {
                    return Ok(());
                };
                if t.event(id).is_none() {
                    return Ok(());
                }
                t.delete_event(id, now).map_err(|p| p.0)?;
            }
            SHIFTS => {
                if !t.shifts.iter().any(|x| x.id == local) {
                    return Ok(());
                }
                let list = t.shifts.iter().filter(|x| x.id != local).cloned().collect();
                t.save_shifts(list, now).map_err(|p| p.0)?;
            }
            LINKS => {
                let Some(l) = t.state.links.iter().find(|l| l.id == local).cloned() else {
                    return Ok(());
                };
                t.state.links.retain(|x| x.id != local);
                t.forget_calendar(l.calendar_id).map_err(|p| p.0)?;
                t.save_state().map_err(|p| p.0)?;
            }
            _ => return Ok(()),
        }
        self.mark();
        Ok(())
    }
}

fn colour_of(d: &Map<String, Value>, fallback: i32) -> i32 {
    d.get("color")
        .and_then(Value::as_str)
        .and_then(calendar::model::parse_hex)
        .unwrap_or(fallback)
}

fn write_calendar(
    t: &mut Kept,
    local: Option<&str>,
    d: &Map<String, Value>,
    joined: bool,
    now: i64,
) -> Result<Option<String>, String> {
    let name: String = {
        let n = s(d, "name");
        let n = if n.trim().is_empty() {
            "Calendar".to_string()
        } else {
            n
        };
        n.chars().take(200).collect()
    };
    let existing = local
        .and_then(|l| l.parse::<i64>().ok())
        .and_then(|id| t.calendar(id).cloned());
    if existing
        .as_ref()
        .is_some_and(|c| c.is_account() || c.kind != CAL_OTHER)
    {
        return Ok(None);
    }
    // a name already taken here: the same calendar (two devices made "Work"), not a second one
    let same = existing.or_else(|| {
        t.calendars
            .iter()
            .find(|c| c.title == name && !c.is_account() && c.kind == CAL_OTHER)
            .cloned()
    });
    let mut c = match same {
        Some(c) => c,
        None => {
            let id = t.new_calendar_id();
            t.state.settings.set_shown(id, true);
            Calendar::new(id, &name, 0xFF2E_2A6Bu32 as i32)
        }
    };
    c.title = name;
    c.color = colour_of(d, c.color);
    let id = c.id;
    t.save_calendar(c, now).map_err(|p| p.0)?;
    // kept on its phone only there: the same here when this device is joined (it isn't sent to the server)
    if joined {
        if d.get("phoneOnly").and_then(Value::as_bool) != Some(false) {
            t.state.household.local_only.insert(id);
        } else {
            t.state.household.local_only.remove(&id);
        }
    }
    t.save_state().map_err(|p| p.0)?;
    Ok(Some(id.to_string()))
}

fn write_event(
    t: &mut Kept,
    local: Option<&str>,
    d: &Map<String, Value>,
    joined: bool,
    now: i64,
    zone: &jiff::tz::TimeZone,
) -> Result<Option<String>, String> {
    let Some(calendar) = d.get("calendar").and_then(|v| match v {
        Value::String(x) => x.parse::<i64>().ok(),
        Value::Number(n) => n.as_i64(),
        _ => None,
    }) else {
        return Ok(None);
    };
    if !included(t, joined).iter().any(|c| c.id == calendar) {
        return Ok(None);
    }
    let old = local
        .and_then(|l| l.parse::<i64>().ok())
        .and_then(|id| t.event(id).cloned());
    let v = Value::Object(d.clone());
    let import = old
        .as_ref()
        .map(|o| o.import_id.clone())
        .unwrap_or_default();
    let mut e = wire::event_from(&v, calendar, &import, now, zone);
    if let Some(n) = int(d, "type") {
        e.kind = n;
    }
    if let Some(n) = int(d, "flags") {
        e.flags = n;
    }
    e.color = int(d, "color").unwrap_or(0);
    e.repetition_exceptions = d
        .get("exceptions")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .filter(|x| x.len() == 8 && x.chars().all(|c| c.is_ascii_digit()))
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    e.last_updated = d.get("changed").and_then(Value::as_i64).unwrap_or(now);
    match &old {
        Some(o) => {
            e.id = o.id;
            e.source = o.source.clone();
            e.reminder_types = o.reminder_types;
            e.attendees = o.attendees.clone();
            e.extra = o.extra.clone();
        }
        None => {
            e.id = t.new_event_id();
            e.source = SOURCE_SIMPLE_CALENDAR.into();
        }
    }
    if e.start_ts > e.end_ts {
        e.end_ts = e.start_ts;
    }
    let id = e.id;
    t.save_event(e, now).map_err(|p| p.0)?;
    t.save_state().map_err(|p| p.0)?;
    Ok(Some(id.to_string()))
}

fn write_link(
    t: &mut Kept,
    local: Option<&str>,
    d: &Map<String, Value>,
    now: i64,
) -> Result<Option<String>, String> {
    let url = s(d, "url");
    if !calendar::links::looks_like_link(&url) {
        return Ok(None);
    }
    let name: String = s(d, "name").chars().take(200).collect();
    let color = d
        .get("color")
        .and_then(Value::as_i64)
        .map_or(0xFF2E_2A6Bu32 as i32, |c| c as i32);
    let every = d
        .get("every")
        .and_then(Value::as_i64)
        .unwrap_or(24)
        .clamp(1, 168);
    let here = local
        .and_then(|l| t.state.links.iter().position(|x| x.id == l))
        .or_else(|| t.state.links.iter().position(|x| x.url == url));
    if let Some(i) = here {
        let mut cal = None;
        if let Some(l) = t.state.links.get_mut(i) {
            let moved = l.url != url;
            l.name = name.clone();
            l.url = url;
            l.color = color;
            l.every = every;
            if moved {
                l.fetched = 0;
            }
            cal = Some((l.id.clone(), l.calendar_id));
        }
        let Some((id, cal_id)) = cal else {
            return Ok(None);
        };
        if let Some(mut c) = t.calendar(cal_id).cloned() {
            c.title = name;
            c.color = color;
            t.save_calendar(c, now).map_err(|p| p.0)?;
        }
        t.save_state().map_err(|p| p.0)?;
        return Ok(Some(id));
    }
    let cal_id = t.new_calendar_id();
    let title = if name.trim().is_empty() {
        calendar::links::shown(&url)
    } else {
        name.clone()
    };
    t.save_calendar(Calendar::new(cal_id, &title, color), now)
        .map_err(|p| p.0)?;
    t.state.settings.set_shown(cal_id, true);
    t.state.household.local_only.insert(cal_id);
    let id = local
        .map(str::to_string)
        .unwrap_or_else(|| format!("l{now}{cal_id}"));
    t.state.links.push(Link {
        id: id.clone(),
        name,
        url,
        color,
        every,
        calendar_id: cal_id,
        ..Link::default()
    });
    t.save_state().map_err(|p| p.0)?;
    Ok(Some(id))
}

/// Calendar's side of one sync with your other devices and the folder (Plenty Core's runner), away from the screen.
#[allow(clippy::too_many_arguments)]
pub fn run<'f>(
    phone: &dyn Phone,
    kept: &Mutex<Kept>,
    keep: &plenty_sync::phone::keep::Keep,
    nearby: &dyn plenty_sync::phone::runner::Nearby,
    open_folder: &dyn Fn(&str) -> Option<Box<dyn plenty_sync::phone::folder::Folder + 'f>>,
    backup_password: &dyn Fn() -> Option<String>,
    name: &str,
    joined: bool,
    listen_ms: i64,
    manual: bool,
) -> plenty_sync::phone::runner::Ran {
    use plenty_sync::phone::runner::{self, App};
    let now = phone.now();
    let store = CalendarRecords::new(kept, phone, joined);
    let app = App {
        app: APP,
        name,
        collections: vec![
            CALENDARS.to_string(),
            EVENTS.to_string(),
            SHIFTS.to_string(),
            LINKS.to_string(),
        ],
        store: &store,
        phone: true,
        folder: true,
        files: false,
    };
    let clock = || {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| i64::try_from(d.as_millis()).unwrap_or(now))
            .unwrap_or(now)
    };
    let ran = runner::run(
        keep,
        &app,
        nearby,
        open_folder,
        backup_password,
        listen_ms,
        manual,
        &clock,
    );
    if ran.changed > 0 || store.did_change() {
        phone.widgets_changed();
        if joined {
            phone.run_job(crate::phone::jobs::SYNC, true);
        }
    }
    phone.log(&format!("other sync: {} changed", ran.changed));
    ran
}

/// The next background round, at the next whole interval on the clock (so paired devices meet), if anything is
/// set up.
pub fn schedule(phone: &dyn Phone, keep: &plenty_sync::phone::keep::Keep, minutes: i64) {
    if keep.is_set_up(phone.now()) {
        let ms = plenty_sync::phone::runner::delay_to_slot(phone.now(), minutes.max(15));
        phone.run_later(JOB, ms / 1000);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::phone::fake::Fake;

    #[test]
    fn calendars_events_shifts_and_links_go_to_the_other_device() {
        let (ad, bd) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let (fa, fb) = (
            Fake::new(ad.path().to_path_buf()),
            Fake::new(bd.path().to_path_buf()),
        );
        let mut a = Kept::open(&fa).unwrap();
        a.ensure_first_calendar(1).unwrap();
        a.save_calendar(Calendar::new(2, "Work", 0xFF11_2233u32 as i32), 1)
            .unwrap();
        let mut e = Event::new();
        e.id = 7;
        e.title = "Stand-up".into();
        e.calendar = 2;
        e.start_ts = 1_797_204_600;
        e.end_ts = e.start_ts + 900;
        e.repetition_exceptions = vec!["20261215".into()];
        a.save_event(e, 1).unwrap();
        a.save_shifts(
            vec![Shift {
                id: "s1".into(),
                name: "Morning".into(),
                start: "06:00".into(),
                end: "14:00".into(),
                calendar: -1,
                reminder: -1,
                ..Shift::default()
            }],
            1,
        )
        .unwrap();
        a.state.links.push(Link {
            id: "l1".into(),
            name: "Footy".into(),
            url: "https://example.com/footy.ics".into(),
            color: 5,
            every: 24,
            calendar_id: 9,
            ..Link::default()
        });
        let mut b = Kept::open(&fb).unwrap();
        b.ensure_first_calendar(1).unwrap();
        let (a, b) = (Mutex::new(a), Mutex::new(b));
        let ra = CalendarRecords::new(&a, &fa, false);
        let rb = CalendarRecords::new(&b, &fb, false);
        let mut cal_map = std::collections::HashMap::new();
        for c in [CALENDARS, EVENTS, SHIFTS, LINKS] {
            for (id, mut data) in ra.records(c).unwrap() {
                if c == EVENTS {
                    let from = data["calendar"].as_str().unwrap().to_string();
                    data.insert("calendar".into(), json!(cal_map[&from]));
                }
                let got = rb.write(c, None, &data).unwrap().unwrap();
                if c == CALENDARS {
                    cal_map.insert(id, got);
                }
            }
        }
        {
            let t = b.lock().unwrap();
            let work = t.calendars.iter().find(|c| c.title == "Work").unwrap();
            assert_eq!(work.color, 0xFF11_2233u32 as i32);
            let ev = t.events.iter().find(|e| e.title == "Stand-up").unwrap();
            assert_eq!(ev.calendar, work.id);
            assert_eq!(ev.start_ts, 1_797_204_600);
            assert_eq!(ev.repetition_exceptions, vec!["20261215".to_string()]);
            assert_eq!(t.shifts[0].name, "Morning");
            assert_eq!(t.state.links[0].url, "https://example.com/footy.ics");
            assert_eq!(t.state.links[0].fetched, 0);
            // the first calendar is one calendar on both
            assert_eq!(t.calendars.iter().filter(|c| c.id == 1).count(), 1);
        }
        assert_eq!(
            ra.shared_id_of(CALENDARS, "1", &Map::new()).as_deref(),
            Some(FIRST)
        );
        let ev_id = b.lock().unwrap().events[0].id.to_string();
        rb.delete(EVENTS, &ev_id).unwrap();
        let link_id = b.lock().unwrap().state.links[0].id.clone();
        rb.delete(LINKS, &link_id).unwrap();
        let t = b.lock().unwrap();
        assert!(t.events.is_empty() && t.state.links.is_empty());
    }

    #[test]
    fn joined_devices_send_only_phone_only_calendars() {
        let d = tempfile::tempdir().unwrap();
        let f = Fake::new(d.path().to_path_buf());
        let mut k = Kept::open(&f).unwrap();
        k.ensure_first_calendar(1).unwrap();
        k.save_calendar(Calendar::new(2, "Diary", 0), 1).unwrap();
        k.state.household.local_only.insert(2);
        let ids: Vec<i64> = included(&k, true).iter().map(|c| c.id).collect();
        assert_eq!(ids, vec![2]);
        assert_eq!(included(&k, false).len(), 2);
    }
}
