//! Your data (handover §6.7 and §9): the app's own export with tick boxes (Calendars and events · Linked calendars ·
//! Shifts · Settings), bringing it back in, and calendar files (.ics): save events to a file (picked calendars,
//! events and/or tasks, past ones or not), and bring in one or many files, each into a new calendar named after the
//! file or one picked. Every entry is checked; a bad file never stops anything.

use calendar::ics::{self, CalendarInfo};
use calendar::model::{Calendar, Event};
use serde_json::{json, Value};

use crate::keep::{coll, Kept, Problem};
use crate::phone::{now_secs, tz, Phone};
use crate::{count, fill, w, APP, VERSION};

/// What an export holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct What {
    /// Calendars and events.
    pub events: bool,
    /// Linked calendars.
    pub links: bool,
    /// Shifts.
    pub shifts: bool,
    /// Settings.
    pub settings: bool,
}

impl Default for What {
    fn default() -> Self {
        What {
            events: true,
            links: true,
            shifts: true,
            settings: true,
        }
    }
}

/// The app's own export.
pub fn export(k: &Kept, what: What, now_ms: i64) -> Value {
    let mut v = json!({"app": APP, "version": VERSION, "made": now_ms});
    if what.events {
        crate::put(
            &mut v,
            "calendars",
            Value::Array(k.calendars.iter().map(Calendar::to_json).collect()),
        );
        crate::put(
            &mut v,
            "events",
            Value::Array(k.events.iter().map(Event::to_json).collect()),
        );
        crate::put(
            &mut v,
            "ticked",
            Value::Array(
                k.ticked
                    .iter()
                    .map(|t| json!({"task": t.task, "start_ts": t.start_ts, "flags": t.flags}))
                    .collect(),
            ),
        );
        crate::put(
            &mut v,
            "phone_only",
            json!(k.state.household.local_only.iter().collect::<Vec<_>>()),
        );
        crate::put(&mut v, "bin", bin_out(k));
    }
    if what.links {
        crate::put(
            &mut v,
            "links",
            Value::Array(k.state.links.iter().map(|l| l.to_json()).collect()),
        );
    }
    if what.shifts {
        crate::put(&mut v, "shifts", calendar::shifts::write_all(&k.shifts));
    }
    if what.settings {
        crate::put(
            &mut v,
            "settings",
            Value::Object(k.state.settings.shareable()),
        );
    }
    v
}

/// Brings an export back in. Calendars and events with numbers already here are matched by name and times, so
/// nothing doubles; new ones get new numbers. Returns the words to show.
pub fn import(k: &mut Kept, phone: &dyn Phone, v: &Value, what: What) -> Result<String, Problem> {
    if v.get("app").and_then(Value::as_str) != Some(APP) {
        return Err(Problem(w("plenty_import_wrong_app")));
    }
    let now = phone.now();
    let mut added = 0i64;
    if what.events {
        let mut map = std::collections::BTreeMap::new();
        for c in v
            .get("calendars")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
        {
            let Some(mut c) = Calendar::from_json(&c) else {
                continue;
            };
            let old = c.id;
            if let Some(same) = k.calendars.iter().find(|x| x.title == c.title) {
                map.insert(old, same.id);
                continue;
            }
            c.id = k.new_calendar_id();
            map.insert(old, c.id);
            k.set_calendar_shown(c.id, true);
            k.save_calendar(c, now)?;
        }
        for e in v
            .get("events")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
        {
            let Some(mut e) = Event::from_json(&e) else {
                continue;
            };
            e.calendar = map
                .get(&e.calendar)
                .copied()
                .unwrap_or_else(|| k.default_calendar());
            if k.events
                .iter()
                .any(|x| x.title == e.title && x.start_ts == e.start_ts && x.calendar == e.calendar)
            {
                continue;
            }
            e.id = k.new_event_id();
            e.parent_id = 0;
            k.save_event(e, now)?;
            added += 1;
        }
        bin_back(k, v, &map, now)?;
    }
    if what.links {
        for l in v
            .get("links")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
        {
            if let Some(l) = calendar::links::Link::from_json(&l) {
                if !k.state.links.iter().any(|x| x.url == l.url) {
                    k.state.links.push(l);
                }
            }
        }
    }
    if what.shifts {
        if let Some(s) = v.get("shifts") {
            let mut list = k.shifts.clone();
            for x in calendar::shifts::read_all(s) {
                if !list.iter().any(|y| y.id == x.id) && list.len() < calendar::shifts::MAX {
                    list.push(x);
                }
            }
            k.save_shifts(list, now)?;
        }
    }
    if what.settings {
        if let Some(s) = v.get("settings").and_then(Value::as_object) {
            k.state.settings.take_in(s);
        }
    }
    k.save_state()?;
    Ok(count("ci_events", added))
}

/// The bin's collections an export carries.
const BIN_COLLS: [&str; 3] = [coll::EVENT, coll::CALENDAR, coll::ALL];
/// How long something waits in the bin.
const BIN_MS: i64 = 30 * 86_400_000;

/// The bin, for an export: `{"coll", "at" (when it was deleted), "data"}` each, as `bin` (0.20.4 and older builds
/// pass over it).
fn bin_out(k: &Kept) -> Value {
    let mut list = Vec::new();
    for c in BIN_COLLS {
        for s in k.store.bin(c).unwrap_or_default() {
            list.push(json!({"coll": c, "at": s.deleted_at.unwrap_or(0), "data": s.data}));
        }
    }
    Value::Array(list)
}

/// A new number for an event coming back into the bin, in calendar `cal`: (its number, its data).
fn renumbered(k: &mut Kept, mut e: Event, cal: i64) -> (i64, Value) {
    e.id = k.new_event_id();
    e.parent_id = 0;
    e.calendar = cal;
    (e.id, e.to_json())
}

/// Puts an export's bin back in the bin, each with the time it was deleted and new numbers (as everything brought
/// in gets), calendars matched as `map` says. Left out: ones already here (an event with the same title and start
/// in the bin or among the events, a calendar of the same name in the bin, the same "every event") and ones that
/// have waited 30 days. Nothing binned comes back as a live one. Gives back how many went in.
fn bin_back(
    k: &mut Kept,
    v: &Value,
    map: &std::collections::BTreeMap<i64, i64>,
    now: i64,
) -> Result<usize, Problem> {
    let list = v
        .get("bin")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let binned: Vec<(String, i64)> = k
        .store
        .bin(coll::EVENT)?
        .iter()
        .filter_map(|s| Event::from_json(&s.data))
        .map(|e| (e.title, e.start_ts))
        .collect();
    let binned_calendars: Vec<String> = k
        .store
        .bin(coll::CALENDAR)?
        .iter()
        .filter_map(|s| {
            s.data
                .get("title")
                .and_then(Value::as_str)
                .map(str::to_string)
        })
        .collect();
    let mut added = 0;
    for b in list {
        let at = b.get("at").and_then(Value::as_i64).unwrap_or(0);
        let Some(data) = b.get("data") else {
            continue;
        };
        if at <= 0 || now - at >= BIN_MS {
            continue;
        }
        match b.get("coll").and_then(Value::as_str) {
            Some(coll::EVENT) => {
                let Some(e) = Event::from_json(data) else {
                    continue;
                };
                let cal = map
                    .get(&e.calendar)
                    .copied()
                    .unwrap_or_else(|| k.default_calendar());
                if binned
                    .iter()
                    .any(|(t, s)| *t == e.title && *s == e.start_ts)
                    || k.events.iter().any(|x| {
                        x.title == e.title && x.start_ts == e.start_ts && x.calendar == cal
                    })
                {
                    continue;
                }
                let (n, out) = renumbered(k, e, cal);
                let id = n.to_string();
                k.store.put(coll::EVENT, &id, out, now)?;
                k.store.delete(coll::EVENT, &id, at)?;
            }
            Some(coll::CALENDAR) => {
                let mut data = data.clone();
                let inside = data
                    .as_object_mut()
                    .and_then(|o| o.remove("_events"))
                    .and_then(|v| v.as_array().cloned())
                    .unwrap_or_default();
                let Some(mut c) = Calendar::from_json(&data) else {
                    continue;
                };
                if binned_calendars.contains(&c.title) {
                    continue;
                }
                c.id = k.new_calendar_id();
                let mut events = Vec::new();
                for e in inside.iter().filter_map(Event::from_json) {
                    events.push(renumbered(k, e, c.id).1);
                }
                let mut out = c.to_json();
                if let Value::Object(o) = &mut out {
                    o.insert("_events".into(), Value::Array(events));
                }
                let id = c.id.to_string();
                k.store.put(coll::CALENDAR, &id, out, now)?;
                k.store.delete(coll::CALENDAR, &id, at)?;
            }
            Some(coll::ALL) => {
                let id = format!("all-{at}");
                if k.store.get(coll::ALL, &id)?.is_some() {
                    continue;
                }
                let inside = data
                    .get("events")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                let mut events = Vec::new();
                for e in inside.iter().filter_map(Event::from_json) {
                    let cal = map
                        .get(&e.calendar)
                        .copied()
                        .unwrap_or_else(|| k.default_calendar());
                    events.push(renumbered(k, e, cal).1);
                }
                k.store
                    .put(coll::ALL, &id, json!({ "events": events }), now)?;
                k.store.delete(coll::ALL, &id, at)?;
            }
            _ => continue,
        }
        added += 1;
    }
    Ok(added)
}

/// Events for a file: the picked calendars, events and/or tasks, past ones or not.
pub fn ics_out(
    k: &Kept,
    phone: &dyn Phone,
    calendars: &[i64],
    events: bool,
    tasks: bool,
    past: bool,
) -> String {
    let z = tz(phone);
    let now = now_secs(phone);
    let list: Vec<Event> = k
        .events
        .iter()
        .filter(|e| calendars.contains(&e.calendar))
        .filter(|e| if e.is_task() { tasks } else { events })
        .filter(|e| past || e.repeats() || e.end_ts >= now)
        .cloned()
        .collect();
    let info = |id: i64| {
        k.calendar(id).map(|c| CalendarInfo {
            title: c.title.clone(),
            color: c.color,
        })
    };
    ics::write(&list, &info, now, &z)
}

/// What a file holds, before it comes in: (how many events, the calendars it names).
pub fn ics_preview(text: &str, phone: &dyn Phone) -> (usize, Vec<String>) {
    let r = ics::read(text, &tz(phone));
    let mut names: Vec<String> = r
        .items
        .iter()
        .map(|i| i.category.clone())
        .filter(|c| !c.is_empty())
        .collect();
    names.sort();
    names.dedup();
    (r.items.len(), names)
}

/// Brings in an .ics file: into `into`, or a new local-or-account calendar named after the file. Returns the words
/// ("Added 38 events to Footy fixtures").
pub fn ics_in(
    k: &mut Kept,
    phone: &dyn Phone,
    text: &str,
    file_name: &str,
    into: Option<i64>,
) -> Result<String, Problem> {
    let z = tz(phone);
    let r = ics::read(text, &z);
    if !r.calendar && r.items.is_empty() {
        return Err(Problem(w("ca_not_a_calendar_file")));
    }
    let now = phone.now();
    let cal = match into {
        Some(c) => c,
        None => {
            let name = file_name.trim_end_matches(".ics").trim_end_matches(".ICS");
            let name = if name.trim().is_empty() {
                w("ca_calendar")
            } else {
                name.to_string()
            };
            let colour = r
                .items
                .iter()
                .find_map(|i| i.category_color)
                .unwrap_or(0xFF2E_2A6Bu32 as i32);
            crate::act::new_calendar(k, phone, &name, colour, false, calendar::household::PRIVATE)?
        }
    };
    let cal_name = k.calendar(cal).map(|c| c.title.clone()).unwrap_or_default();
    let mut added = 0i64;
    let mut by_uid: std::collections::BTreeMap<String, i64> = std::collections::BTreeMap::new();
    for item in r.items {
        let mut e = item.event;
        e.calendar = cal;
        e.last_updated = now;
        if let Some((uid, at)) = &item.replaces {
            if let Some(pid) = by_uid.get(uid).copied() {
                if let Some(mut parent) = k.event(pid).cloned() {
                    calendar::repeat::add_exception(&mut parent, *at, &z);
                    k.save_event(parent, now)?;
                }
                e.parent_id = pid;
                e.import_id.clear();
            }
        }
        if !e.import_id.is_empty() {
            if let Some(same) = k
                .events
                .iter()
                .find(|x| x.calendar == cal && x.import_id == e.import_id)
            {
                e.id = same.id;
            }
        }
        if e.id == 0 {
            e.id = k.new_event_id();
        }
        if !e.import_id.is_empty() && item.replaces.is_none() {
            by_uid.insert(e.import_id.clone(), e.id);
        }
        k.save_event(e, now)?;
        added += 1;
    }
    k.save_state()?;
    Ok(fill(
        "ca_added_events",
        &[&count("ca_n_events", added), &cal_name],
    ))
}

/// Replaces a linked calendar's events with what the link gave (only a calendar replaces them).
pub fn link_refreshed(
    k: &mut Kept,
    phone: &dyn Phone,
    link_id: &str,
    bytes: &[u8],
) -> Result<(), String> {
    if !ics::looks_like_calendar(bytes) {
        let p = w("cl_not_a_calendar");
        if let Some(l) = k.state.links.iter_mut().find(|l| l.id == link_id) {
            l.problem = Some(p.clone());
            l.fetched = phone.now();
        }
        let _ = k.save_state();
        return Err(p);
    }
    let Some(link) = k.state.links.iter().find(|l| l.id == link_id).cloned() else {
        return Ok(());
    };
    let now = phone.now();
    let cal = if k.calendar(link.calendar_id).is_some() {
        link.calendar_id
    } else {
        let id = k.new_calendar_id();
        k.save_calendar(Calendar::new(id, &link.name, link.color), now)
            .map_err(|e| e.0)?;
        k.set_calendar_shown(id, true);
        id
    };
    let old: Vec<i64> = k
        .events
        .iter()
        .filter(|e| e.calendar == cal)
        .map(|e| e.id)
        .collect();
    for id in old {
        k.forget_event(id).map_err(|e| e.0)?;
    }
    let text = String::from_utf8_lossy(bytes);
    let r = ics::read(&text, &tz(phone));
    let n = r.items.len() as i64;
    for item in r.items {
        let mut e = item.event;
        e.calendar = cal;
        e.id = k.new_event_id();
        k.save_event(e, now).map_err(|e| e.0)?;
    }
    if let Some(l) = k.state.links.iter_mut().find(|l| l.id == link_id) {
        l.calendar_id = cal;
        l.fetched = now;
        l.problem = None;
        l.events = n;
    }
    k.save_state().map_err(|e| e.0)
}

/// What's stored, in words (counts only).
pub fn whats_stored(k: &Kept) -> String {
    format!(
        "{} · {} · {}",
        count("cs_calendar_count", k.calendars.len() as i64),
        count("ca_n_events", k.events.len() as i64),
        count("cl_count", k.state.links.len() as i64)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::phone::fake::Fake;

    #[test]
    fn export_import_and_ics() {
        let dir = tempfile::tempdir().unwrap();
        let phone = Fake::new(dir.path().to_path_buf());
        let mut k = Kept::open(&phone).unwrap();
        k.ensure_first_calendar(1).unwrap();
        let words = ics_in(
            &mut k,
            &phone,
            "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:a\r\nSUMMARY:Round 1\r\nDTSTART:20270320T043000Z\r\nDTEND:20270320T063000Z\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n",
            "Footy fixtures.ics",
            None,
        )
        .unwrap();
        assert!(words.contains("Footy fixtures"));
        let cal = k
            .calendars
            .iter()
            .find(|c| c.title == "Footy fixtures")
            .unwrap()
            .id;
        let out = ics_out(&k, &phone, &[cal], true, true, true);
        assert!(out.contains("SUMMARY:Round 1"));
        let v = export(&k, What::default(), 5);
        let dir2 = tempfile::tempdir().unwrap();
        let phone2 = Fake::new(dir2.path().to_path_buf());
        let mut k2 = Kept::open(&phone2).unwrap();
        import(&mut k2, &phone2, &v, What::default()).unwrap();
        assert_eq!(k2.events.len(), 1);
        assert!(!whats_stored(&k2).is_empty());
    }

    #[test]
    fn the_bin_goes_in_the_backup_and_comes_back_to_the_bin() {
        let dir = tempfile::tempdir().unwrap();
        let phone = Fake::new(dir.path().to_path_buf());
        let now = phone.now;
        let mut k = Kept::open(&phone).unwrap();
        k.ensure_first_calendar(1).unwrap();
        k.state.shared.use_bin = true;
        let cal = k.default_calendar();
        for (title, start) in [("Kept", 1_797_300_000), ("Binned", 1_797_400_000)] {
            let e = Event {
                id: k.new_event_id(),
                title: title.into(),
                start_ts: start,
                end_ts: start + 3600,
                calendar: cal,
                ..Event::default()
            };
            k.save_event(e, 1).unwrap();
        }
        let gone = k.events.iter().find(|e| e.title == "Binned").unwrap().id;
        k.delete_event(gone, now - 1000).unwrap();
        let v = export(&k, What::default(), now);
        let dir2 = tempfile::tempdir().unwrap();
        let phone2 = Fake::new(dir2.path().to_path_buf());
        let mut k2 = Kept::open(&phone2).unwrap();
        import(&mut k2, &phone2, &v, What::default()).unwrap();
        assert_eq!(k2.events.len(), 1, "the live one is live");
        assert_eq!(k2.events[0].title, "Kept");
        let bin = k2.store.bin(coll::EVENT).unwrap();
        assert_eq!(bin.len(), 1, "the binned one is back in the bin");
        assert_eq!(bin[0].deleted_at, Some(now - 1000), "with the same time");
        assert_eq!(Event::from_json(&bin[0].data).unwrap().title, "Binned");
        // again: nothing new
        import(&mut k2, &phone2, &v, What::default()).unwrap();
        assert_eq!(k2.store.bin(coll::EVENT).unwrap().len(), 1);
        assert_eq!(k2.events.len(), 1);
        // and it comes back from the bin
        assert!(k2.put_back(coll::EVENT, &bin[0].id, now).unwrap());
        assert_eq!(k2.events.len(), 2);
    }
}
