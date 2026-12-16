//! The changes people make (handover §5): save an event or task (this time, this and the ones after, every one),
//! delete to the bin with Undo (family answer 36, no question), duplicate, tick a task, calendars, shifts, holidays,
//! birthdays, links. Every change goes through [`Kept`] and returns what Undo needs.

use calendar::model::{
    Calendar, Event, CAL_ANNIVERSARIES, CAL_BIRTHDAYS, CAL_HOLIDAYS, MANAGED_HOLIDAY_PREFIX,
};
use calendar::repeat;
use calendar::shifts::Shift;
use jiff::civil::Date;

use crate::keep::{coll, Kept, Problem};
use crate::phone::{now_secs, tz, Phone};
use crate::{count, fill, w};

/// Which times of a repeating event a change is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Which {
    /// Only the time starting at this moment (seconds).
    This(i64),
    /// This time and the ones after.
    After(i64),
    /// Every one.
    All,
}

/// What Undo brings back: (collection, id) pairs from the bin, or events to take away again.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Undo {
    /// Put these back from the bin.
    pub put_back: Vec<(String, String)>,
    /// Take these new events away (Add shifts).
    pub remove: Vec<i64>,
}

/// Why a saved event can't be kept (a word key), or None.
pub fn problem(e: &Event) -> Option<&'static str> {
    if e.title.trim().is_empty() && e.location.trim().is_empty() {
        Some("ca_needs_title")
    } else if !e.is_task() && e.end_ts < e.start_ts {
        Some("ca_end_before_start")
    } else {
        None
    }
}

/// Saves an event from the form. `e.id` 0 is a new one. For a repeating event, `which` says which times change.
/// Returns the saved event's id.
pub fn save(k: &mut Kept, phone: &dyn Phone, mut e: Event, which: Which) -> Result<i64, Problem> {
    let z = tz(phone);
    let now = phone.now();
    e.last_updated = now;
    if e.is_task() {
        e.end_ts = e.start_ts;
    }
    let id = if e.id == 0 {
        e.id = k.new_event_id();
        let id = e.id;
        k.save_event(e.clone(), now)?;
        id
    } else {
        let Some(old) = k.event(e.id).cloned() else {
            return Ok(0);
        };
        match which {
            Which::This(at) if old.repeats() => {
                // the one time becomes an event of its own; the repeating one skips that day
                let mut parent = old.clone();
                repeat::add_exception(&mut parent, at, &z);
                k.save_event(parent, now)?;
                let mut one = e.clone();
                one.id = k.new_event_id();
                one.parent_id = old.id;
                one.repeat_interval = 0;
                one.repeat_rule = 0;
                one.repeat_limit = 0;
                one.repetition_exceptions.clear();
                one.import_id.clear();
                let id = one.id;
                k.save_event(one, now)?;
                id
            }
            Which::After(at) if old.repeats() && at > old.start_ts => {
                let mut first = old.clone();
                repeat::end_before(&mut first, at, &z);
                k.save_event(first, now)?;
                let mut rest = e.clone();
                rest.id = k.new_event_id();
                rest.repeat_limit = repeat::count_left(&old, at, &z);
                rest.import_id.clear();
                let id = rest.id;
                k.save_event(rest, now)?;
                id
            }
            Which::This(at) | Which::After(at) if old.repeats() => {
                // the first time: the whole event moves by what changed at this time
                let delta_start = e.start_ts - at;
                let length = e.end_ts - e.start_ts;
                e.start_ts = old.start_ts + delta_start;
                e.end_ts = e.start_ts + length;
                let id = e.id;
                k.save_event(e.clone(), now)?;
                id
            }
            _ => {
                let id = e.id;
                k.save_event(e.clone(), now)?;
                id
            }
        }
    };
    // the reminders the next new event starts with
    k.state.settings.remember_reminders(e.reminder_minutes);
    k.state.settings.set(
        "last_used_local_event_type_id",
        serde_json::json!(e.calendar),
    );
    if !k.shown_calendars().contains(&e.calendar) {
        k.set_calendar_shown(e.calendar, true);
    }
    k.save_state()?;
    let _ = now_secs(phone);
    Ok(id)
}

/// Deletes an event (or some of its times): to the bin with Undo.
pub fn delete(k: &mut Kept, phone: &dyn Phone, id: i64, which: Which) -> Result<Undo, Problem> {
    let z = tz(phone);
    let now = phone.now();
    let Some(e) = k.event(id).cloned() else {
        return Ok(Undo::default());
    };
    let mut undo = Undo::default();
    match which {
        Which::This(at) if e.repeats() => {
            let mut x = e.clone();
            repeat::add_exception(&mut x, at, &z);
            // Undo puts the old event back as it was: kept in the bin under a copy is too much; the exception is
            // simply taken away again
            k.save_event(x, now)?;
            undo.put_back
                .push(("exception".into(), format!("{id}:{at}")));
        }
        Which::After(at) if e.repeats() && at > e.start_ts => {
            let mut x = e.clone();
            repeat::end_before(&mut x, at, &z);
            k.save_event(x, now)?;
            undo.put_back
                .push(("limit".into(), format!("{id}:{}", e.repeat_limit)));
        }
        _ => {
            for g in k.delete_event(id, now)? {
                undo.put_back.push((coll::EVENT.into(), g.to_string()));
            }
        }
    }
    explain_bin(k)?;
    k.save_state()?;
    Ok(undo)
}

fn explain_bin(k: &mut Kept) -> Result<(), Problem> {
    if !k.state.bin_explained {
        k.state.bin_explained = true;
    }
    Ok(())
}

/// Undoes a delete or Add shifts.
pub fn undo(k: &mut Kept, phone: &dyn Phone, u: &Undo) -> Result<(), Problem> {
    let now = phone.now();
    let z = tz(phone);
    for (c, id) in &u.put_back {
        match c.as_str() {
            "exception" => {
                if let Some((eid, at)) = id.split_once(':') {
                    let (Ok(eid), Ok(at)) = (eid.parse::<i64>(), at.parse::<i64>()) else {
                        continue;
                    };
                    if let Some(mut e) = k.event(eid).cloned() {
                        let code = calendar::time::day_code(at, &z);
                        e.repetition_exceptions.retain(|x| *x != code);
                        k.save_event(e, now)?;
                    }
                }
            }
            "limit" => {
                if let Some((eid, limit)) = id.split_once(':') {
                    let (Ok(eid), Ok(limit)) = (eid.parse::<i64>(), limit.parse::<i64>()) else {
                        continue;
                    };
                    if let Some(mut e) = k.event(eid).cloned() {
                        e.repeat_limit = limit;
                        k.save_event(e, now)?;
                    }
                }
            }
            _ => {
                k.put_back(c, id, now)?;
            }
        }
    }
    for id in &u.remove {
        k.forget_event(*id)?;
    }
    k.save_state()
}

/// A copy of an event, as a new one, for the form (Duplicate).
pub fn duplicate(e: &Event) -> Event {
    let mut d = e.clone();
    d.id = 0;
    d.import_id.clear();
    d.parent_id = 0;
    d.flags &= !calendar::model::FLAG_TASK_COMPLETED;
    d
}

/// A new calendar: on your account (default), shared, or this phone only.
pub fn new_calendar(
    k: &mut Kept,
    phone: &dyn Phone,
    title: &str,
    color: i32,
    phone_only: bool,
    share: &str,
) -> Result<i64, Problem> {
    let id = k.new_calendar_id();
    k.save_calendar(Calendar::new(id, title.trim(), color), phone.now())?;
    if phone_only {
        k.state.household.local_only.insert(id);
    } else if calendar::status::is_shared(share) {
        k.state.household.shares.insert(id, share.to_string());
    }
    k.set_calendar_shown(id, true);
    k.save_state()?;
    Ok(id)
}

/// Changes a calendar's name, colour and sharing.
pub fn edit_calendar(
    k: &mut Kept,
    phone: &dyn Phone,
    id: i64,
    title: &str,
    color: i32,
    share: Option<&str>,
) -> Result<(), Problem> {
    let Some(mut c) = k.calendar(id).cloned() else {
        return Ok(());
    };
    c.title = title.trim().to_string();
    c.color = color;
    k.save_calendar(c, phone.now())?;
    if let Some(s) = share {
        k.state.household.shares.insert(id, s.to_string());
    }
    k.save_state()
}

/// Deletes a calendar and its events: to the bin with Undo.
pub fn delete_calendar(k: &mut Kept, phone: &dyn Phone, id: i64) -> Result<Undo, Problem> {
    k.delete_calendar(id, phone.now())?;
    k.state.links.retain(|l| l.calendar_id != id);
    explain_bin(k)?;
    k.save_state()?;
    Ok(Undo {
        put_back: vec![(coll::CALENDAR.into(), id.to_string())],
        remove: Vec::new(),
    })
}

/// Shows or hides a calendar in the views (its tick box).
pub fn show(k: &mut Kept, id: i64, on: bool) -> Result<(), Problem> {
    k.set_calendar_shown(id, on);
    k.save_state()
}

/// Shows or hides every calendar.
pub fn show_all(k: &mut Kept, on: bool) -> Result<(), Problem> {
    let all: Vec<i64> = k.calendars.iter().map(|c| c.id).collect();
    for c in all {
        k.state.settings.set_shown(c, on);
    }
    k.save_state()
}

/// The calendar a shift goes in: its own, else Settings › Shifts › Calendar for shifts, else the one for new events.
pub fn shift_calendar(k: &Kept, s: &Shift) -> i64 {
    let writable: Vec<i64> = k.writable().iter().map(|c| c.id).collect();
    if s.calendar > 0 && writable.contains(&s.calendar) {
        return s.calendar;
    }
    let set = k.state.settings.int("shift_calendar");
    if set > 0 && writable.contains(&set) {
        return set;
    }
    k.default_calendar()
}

/// Add shifts: one event per tapped day. Returns the Undo that takes them away again, and the first day.
pub fn add_shifts(
    k: &mut Kept,
    phone: &dyn Phone,
    picks: &[(Date, Shift)],
    calendar: Option<i64>,
) -> Result<(Undo, Option<Date>), Problem> {
    let z = tz(phone);
    let now = phone.now();
    let default_reminder = k.state.settings.int("shift_reminder") as i32;
    let cal_of = |s: &Shift| calendar.unwrap_or_else(|| shift_calendar(k, s));
    let rem_of = |s: &Shift| {
        if s.reminder >= 0 {
            s.reminder
        } else {
            default_reminder
        }
    };
    let events = calendar::shifts::add_events(picks, &cal_of, &rem_of, now, &z);
    let mut undo = Undo::default();
    let first = picks.iter().map(|(d, _)| *d).min();
    let mut used = None;
    for mut e in events {
        e.id = k.new_event_id();
        used = Some(e.calendar);
        undo.remove.push(e.id);
        k.save_event(e, now)?;
    }
    if let Some(c) = used {
        k.state.settings.set("shift_calendar", serde_json::json!(c));
        if !k.shown_calendars().contains(&c) {
            k.set_calendar_shown(c, true);
        }
    }
    k.save_state()?;
    Ok((undo, first))
}

/// How many events were made from each shift ("Used 24 times").
pub fn shift_uses(k: &Kept, id: &str) -> String {
    calendar::shifts::used(k.events.iter().filter(|e| e.shift == id).count() as i64)
}

/// A local calendar of a kind (Birthdays, Anniversaries, a holidays one), made when it isn't there.
pub fn kind_calendar(
    k: &mut Kept,
    phone: &dyn Phone,
    kind: i32,
    title: &str,
    color: i32,
) -> Result<i64, Problem> {
    if let Some(c) = k
        .calendars
        .iter()
        .find(|c| c.kind == kind && c.title == title)
    {
        return Ok(c.id);
    }
    let id = k.new_calendar_id();
    let mut c = Calendar::new(id, title, color);
    c.kind = kind;
    k.save_calendar(c, phone.now())?;
    k.state.household.local_only.insert(id);
    k.set_calendar_shown(id, true);
    k.save_state()?;
    Ok(id)
}

/// Adds contacts' birthdays (or anniversaries) not already there: the words to show.
pub fn add_contact_days(
    k: &mut Kept,
    phone: &dyn Phone,
    anniversaries: bool,
) -> Result<String, Problem> {
    let z = tz(phone);
    let dates: Vec<_> = phone
        .contact_dates()
        .into_iter()
        .filter(|d| {
            d.kind
                == if anniversaries {
                    "anniversary"
                } else {
                    "birthday"
                }
        })
        .collect();
    if dates.is_empty() {
        return Ok(w(if anniversaries {
            "ca_no_anniversaries"
        } else {
            "ca_no_birthdays"
        }));
    }
    let (kind, title, color) = if anniversaries {
        (
            CAL_ANNIVERSARIES,
            w("ca_anniversaries_calendar"),
            0xFFE9_1E63u32 as i32,
        )
    } else {
        (
            CAL_BIRTHDAYS,
            w("ca_birthdays_calendar"),
            0xFF8B_C34Au32 as i32,
        )
    };
    let cal = kind_calendar(k, phone, kind, &title, color)?;
    let existing: Vec<Event> = k
        .events
        .iter()
        .filter(|e| e.calendar == cal)
        .cloned()
        .collect();
    let mut added = 0;
    for d in dates {
        if let Some(mut e) =
            calendar::birthdays::event_for(&d.name, &d.date, &d.contact, anniversaries, cal, &z)
        {
            if calendar::birthdays::already_there(&e, &existing) {
                continue;
            }
            e.id = k.new_event_id();
            e.last_updated = phone.now();
            k.save_event(e, phone.now())?;
            added += 1;
        }
    }
    k.save_state()?;
    Ok(if added == 0 {
        w(if anniversaries {
            "ca_no_new_anniversaries"
        } else {
            "ca_no_new_birthdays"
        })
    } else {
        count(
            if anniversaries {
                "ca_added_anniversaries"
            } else {
                "ca_added_birthdays"
            },
            added,
        )
    })
}

/// Puts a place's holidays (this year and the next two) in its local calendar, matched by day and name so nothing
/// doubles. `other_days` adds Mother's Day and Father's Day.
pub fn add_holidays(
    k: &mut Kept,
    phone: &dyn Phone,
    place: &str,
    other_days: bool,
) -> Result<usize, Problem> {
    let z = tz(phone);
    let title = fill(
        "ca_holidays_calendar",
        &[&calendar::holidays::place_name(place)],
    );
    let cal = kind_calendar(k, phone, CAL_HOLIDAYS, &title, 0xFF4C_AF50u32 as i32)?;
    let year = crate::phone::today(phone).year();
    let mut have: Vec<String> = k
        .events
        .iter()
        .filter(|e| e.calendar == cal)
        .map(|e| e.source.clone())
        .collect();
    let mut added = 0;
    for y in year..=year + 2 {
        let mut list = calendar::holidays::public(place, y);
        if other_days {
            list.extend(calendar::holidays::other_days(place, y));
        }
        for h in list {
            let key = format!(
                "{MANAGED_HOLIDAY_PREFIX}{}",
                calendar::holidays::event_key(place, &h)
            );
            if have.contains(&key) {
                continue;
            }
            let mut e = Event::new();
            e.id = k.new_event_id();
            e.title = h.name.clone();
            e.start_ts = calendar::time::start_of_day(h.date, &z);
            e.end_ts = calendar::time::noon(h.date, &z);
            e.set_all_day(true);
            e.calendar = cal;
            e.source = key.clone();
            e.last_updated = phone.now();
            k.save_event(e, phone.now())?;
            have.push(key);
            added += 1;
        }
    }
    if !k.state.holidays.iter().any(|(p, _)| p == place) {
        k.state.holidays.push((place.to_string(), other_days));
    }
    k.save_state()?;
    Ok(added)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::phone::fake::Fake;

    fn setup() -> (tempfile::TempDir, Fake, Kept) {
        let dir = tempfile::tempdir().unwrap();
        let phone = Fake::new(dir.path().to_path_buf());
        let mut k = Kept::open(&phone).unwrap();
        k.ensure_first_calendar(1).unwrap();
        (dir, phone, k)
    }

    #[test]
    fn a_new_calendar_doesnt_hide_the_others() {
        // a phone that never chose (0.20.4's data without a choice) shows every calendar; making one must keep that
        let (_d, phone, mut k) = setup();
        k.state.settings.values.remove("display_event_types");
        let first: Vec<i64> = k.calendars.iter().map(|c| c.id).collect();
        let id = new_calendar(
            &mut k,
            &phone,
            "Test family",
            0xFF00_00FF_u32 as i32,
            true,
            "",
        )
        .unwrap();
        let shown = k.shown_calendars();
        for c in first {
            assert!(shown.contains(&c));
        }
        assert!(shown.contains(&id));
    }

    #[test]
    fn delete_this_time_and_undo() {
        let (_d, phone, mut k) = setup();
        let mut e = Event::new();
        e.title = "Gym".into();
        e.start_ts = 1_797_204_600;
        e.end_ts = e.start_ts + 3600;
        e.repeat_interval = calendar::model::DAY;
        let id = save(&mut k, &phone, e, Which::All).unwrap();
        let at = 1_797_204_600 + 86_400;
        let u = delete(&mut k, &phone, id, Which::This(at)).unwrap();
        assert_eq!(k.event(id).unwrap().repetition_exceptions.len(), 1);
        undo(&mut k, &phone, &u).unwrap();
        assert!(k.event(id).unwrap().repetition_exceptions.is_empty());
        let u = delete(&mut k, &phone, id, Which::All).unwrap();
        assert!(k.event(id).is_none());
        undo(&mut k, &phone, &u).unwrap();
        assert!(k.event(id).is_some());
    }

    #[test]
    fn change_this_time_splits_it_off() {
        let (_d, phone, mut k) = setup();
        let mut e = Event::new();
        e.title = "Gym".into();
        e.start_ts = 1_797_204_600;
        e.end_ts = e.start_ts + 3600;
        e.repeat_interval = calendar::model::DAY;
        let id = save(&mut k, &phone, e.clone(), Which::All).unwrap();
        let mut one = k.event(id).unwrap().clone();
        one.title = "Gym (late)".into();
        one.start_ts += 86_400 + 3600;
        one.end_ts = one.start_ts + 3600;
        let new = save(&mut k, &phone, one, Which::This(1_797_204_600 + 86_400)).unwrap();
        assert_ne!(new, id);
        assert_eq!(k.event(new).unwrap().parent_id, id);
        assert!(!k.event(new).unwrap().repeats());
    }

    #[test]
    fn shifts_and_holidays() {
        let (_d, phone, mut k) = setup();
        let s = Shift {
            id: "m".into(),
            name: "Morning".into(),
            start: "06:00".into(),
            end: "14:30".into(),
            calendar: -1,
            reminder: -1,
            ..Shift::default()
        };
        let picks = vec![
            (jiff::civil::date(2026, 12, 15), s.clone()),
            (jiff::civil::date(2026, 12, 16), s.clone()),
        ];
        let (u, first) = add_shifts(&mut k, &phone, &picks, None).unwrap();
        assert_eq!(u.remove.len(), 2);
        assert_eq!(first, Some(jiff::civil::date(2026, 12, 15)));
        assert!(shift_uses(&k, "m").contains('2'));
        undo(&mut k, &phone, &u).unwrap();
        assert!(k.events.is_empty());
        let n = add_holidays(&mut k, &phone, "Australia/QLD", false).unwrap();
        assert!(n > 30);
        assert_eq!(
            add_holidays(&mut k, &phone, "Australia/QLD", false).unwrap(),
            0
        );
    }
}
