//! Your data (handover §6.7 and §9): the app's own export with tick boxes (Calendars and events · Linked calendars ·
//! Shifts · Settings), bringing it back in, and calendar files (.ics): save events to a file (picked calendars,
//! events and/or tasks, past ones or not), and bring in one or many files, each into a new calendar named after the
//! file or one picked. Every entry is checked; a bad file never stops anything.

use calendar::ics::{self, CalendarInfo};
use calendar::model::{Calendar, Event};
use serde_json::{json, Value};

use crate::keep::{Kept, Problem};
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
            k.state.settings.set_shown(c.id, true);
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
        k.state.settings.set_shown(id, true);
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
}
