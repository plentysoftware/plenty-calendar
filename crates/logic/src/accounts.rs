//! Phone accounts and Show in other apps, through Android's calendar store (Plenty Core's `calstore`; handover §7.6
//! and §8.4).
//!
//! - **Phone accounts** (DAVx⁵, Google and others): when Settings › Phone accounts is on, the chosen calendars are
//!   read straight from the store and shown beside the app's own, and events in them are added, changed and deleted
//!   there (their own apps sync them). Here they carry negative numbers (minus Android's id) so they never meet the
//!   app's own events.
//! - **Show in other apps**: a read-only copy of every calendar of the app's in the store under its own local account
//!   ("Plenty Calendar", or "Plenty Calendar (debug)"), each copy marked with its event's number and a fingerprint so
//!   only changes are written (0.20.4's `AndroidCalendars`, the same account and names, so no second copy is made).

use calendar::model::{Attendee, Calendar, Event, Reminder, REMINDER_EMAIL, REMINDER_NOTIFICATION};
use calendar::rrule::{duration_secs, to_rule, Repeat};
use calendar::time;
use calendar::wire::{all_day_from_wire, all_day_to_wire};
use plenty_shell::calstore::{Op, StoreCalendar, StoreEvent, ACCESS_READ, LOCAL, METHOD_EMAIL};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::keep::Kept;
use crate::phone::{tz, Phone};

/// The account Show in other apps writes under.
pub fn account_name(phone: &dyn Phone) -> &'static str {
    if phone.debug_build() {
        "Plenty Calendar (debug)"
    } else {
        "Plenty Calendar"
    }
}

/// Whether a store calendar is one of Show in other apps' copies (never shown as a phone account's).
pub fn is_ours(c: &StoreCalendar) -> bool {
    c.account_type == LOCAL
        && (c.account == "Plenty Calendar" || c.account == "Plenty Calendar (debug)")
}

/// The phone accounts' calendars that can be shown (every one, for Which calendars).
pub fn all_account_calendars(phone: &dyn Phone) -> Vec<StoreCalendar> {
    phone
        .store_calendars()
        .into_iter()
        .filter(|c| !is_ours(c))
        .collect()
}

/// The phone accounts' calendars shown (Settings › Phone accounts on, and picked).
pub fn shown_account_calendars(k: &Kept, phone: &dyn Phone) -> Vec<StoreCalendar> {
    if !k.state.settings.on("caldav_sync") || !phone.calendar_allowed() {
        return Vec::new();
    }
    let picked = k.state.settings.account_calendars();
    all_account_calendars(phone)
        .into_iter()
        .filter(|c| picked.contains(&c.id))
        .collect()
}

/// A store calendar as a calendar here (negative number).
pub fn as_calendar(c: &StoreCalendar) -> Calendar {
    let mut cal = Calendar::new(-c.id, &c.name, c.colour as i32);
    cal.caldav_calendar_id = c.id;
    cal.caldav_display_name = c.name.clone();
    cal.caldav_email = c.account.clone();
    cal
}

/// A stored event as an event here (negative numbers), or None when it can't be read.
pub fn as_event(se: &StoreEvent, calendar: i64, phone_tz: &jiff::tz::TimeZone) -> Option<Event> {
    let mut e = Event::new();
    e.id = -se.id;
    e.calendar = -calendar;
    e.title = se.title.clone();
    e.description = se.description.clone();
    e.location = se.location.clone();
    e.set_all_day(se.all_day);
    let length_ms = if se.dtend > 0 {
        se.dtend - se.dtstart
    } else {
        duration_secs(&se.duration) * 1000
    };
    if se.all_day {
        e.start_ts = all_day_from_wire(se.dtstart, "UTC", false, phone_tz);
        let last = se.dtstart + (length_ms - 86_400_000).max(0);
        e.end_ts = all_day_from_wire(last, "UTC", true, phone_tz);
    } else {
        e.start_ts = se.dtstart.div_euclid(1000);
        e.end_ts = e.start_ts + length_ms.max(0) / 1000;
        if time::known_zone(&se.tz) && se.tz != "UTC" {
            e.time_zone = se.tz.clone();
        }
    }
    if !se.rrule.is_empty() {
        let r = Repeat::parse(&se.rrule, e.start_ts, phone_tz);
        e.repeat_interval = r.interval;
        e.repeat_rule = r.rule;
        e.repeat_limit = r.limit;
    }
    for x in se
        .exdate
        .split([',', '\n'])
        .filter(|x| !x.trim().is_empty())
    {
        let v = x.rsplit(':').next().unwrap_or(x);
        if let Some(t) = calendar::rrule::parse_moment(v, &jiff::tz::TimeZone::UTC) {
            let code = if se.all_day {
                time::day_code(t, &jiff::tz::TimeZone::UTC)
            } else {
                time::day_code(t, phone_tz)
            };
            e.repetition_exceptions.push(code);
        }
    }
    let rem: Vec<Reminder> = se
        .reminders
        .iter()
        .take(3)
        .map(|r| Reminder {
            minutes: r.minutes as i32,
            kind: if r.method == METHOD_EMAIL {
                REMINDER_EMAIL
            } else {
                REMINDER_NOTIFICATION
            },
        })
        .collect();
    e.set_reminders(&rem);
    e.attendees = se
        .attendees
        .iter()
        .map(|a| Attendee {
            name: a.name.clone(),
            email: a.email.clone(),
            status: a.status as i32,
            relationship: a.relationship as i32,
            ..Attendee::default()
        })
        .collect();
    e.status = se.status as i32;
    e.availability = se.availability as i32;
    e.access_level = se.access as i32;
    e.color = se.colour as i32;
    e.import_id = format!("Caldav-{}", se.id);
    e.source = format!("Caldav-{calendar}");
    Some(e)
}

/// The phone accounts' calendars and events shown, as calendars and events here.
pub fn account_events(k: &Kept, phone: &dyn Phone) -> (Vec<Calendar>, Vec<Event>) {
    let z = tz(phone);
    let mut cals = Vec::new();
    let mut events = Vec::new();
    for c in shown_account_calendars(k, phone) {
        cals.push(as_calendar(&c));
        for se in phone.store_events(c.id) {
            if se.original_id != 0 {
                continue; // a changed single time: shown through its repeating event's exception
            }
            if let Some(e) = as_event(&se, c.id, &z) {
                events.push(e);
            }
        }
    }
    (cals, events)
}

fn event_values(e: &Event, store_calendar: i64, z: &jiff::tz::TimeZone) -> Value {
    let rule = to_rule(e, z);
    let mut v = json!({
        "calendar_id": store_calendar,
        "title": e.title,
        "description": e.description,
        "eventLocation": e.location,
        "eventStatus": e.status,
        "availability": e.availability,
        "accessLevel": e.access_level,
    });
    if e.all_day() {
        let s = all_day_to_wire(e.start_ts, z);
        let end = all_day_to_wire(e.end_ts, z).max(s) + 86_400_000;
        crate::put(&mut v, "allDay", json!(1));
        crate::put(&mut v, "eventTimezone", json!("UTC"));
        crate::put(&mut v, "dtstart", json!(s));
        if rule.is_empty() {
            crate::put(&mut v, "dtend", json!(end));
            crate::put(&mut v, "duration", Value::Null);
        } else {
            crate::put(&mut v, "dtend", Value::Null);
            crate::put(
                &mut v,
                "duration",
                json!(format!("P{}D", (end - s) / 86_400_000)),
            );
        }
    } else {
        crate::put(&mut v, "allDay", json!(0));
        crate::put(
            &mut v,
            "eventTimezone",
            json!(if e.time_zone.is_empty() {
                z.iana_name().unwrap_or("UTC").to_string()
            } else {
                e.time_zone.clone()
            }),
        );
        crate::put(&mut v, "dtstart", json!(e.start_ts * 1000));
        if rule.is_empty() {
            crate::put(&mut v, "dtend", json!(e.end_ts.max(e.start_ts) * 1000));
            crate::put(&mut v, "duration", Value::Null);
        } else {
            crate::put(&mut v, "dtend", Value::Null);
            crate::put(
                &mut v,
                "duration",
                json!(format!("P{}S", (e.end_ts - e.start_ts).max(0))),
            );
        }
    }
    if rule.is_empty() {
        crate::put(&mut v, "rrule", Value::Null);
        crate::put(&mut v, "exdate", Value::Null);
    } else {
        crate::put(&mut v, "rrule", json!(rule));
        let ex = exdates(e, z);
        crate::put(
            &mut v,
            "exdate",
            if ex.is_empty() {
                Value::Null
            } else {
                json!(ex)
            },
        );
    }
    v
}

fn exdates(e: &Event, z: &jiff::tz::TimeZone) -> String {
    let days: Vec<&String> = e
        .repetition_exceptions
        .iter()
        .filter(|d| time::from_code(d).is_some())
        .collect();
    if e.all_day() {
        return days
            .iter()
            .map(|d| d.as_str())
            .collect::<Vec<_>>()
            .join(",");
    }
    let t = time::zoned(e.start_ts, z).time();
    days.iter()
        .filter_map(|d| time::from_code(d))
        .map(|d| {
            let at = time::at(d, t, z);
            let u = time::zoned(at, &jiff::tz::TimeZone::UTC);
            format!(
                "{}T{:02}{:02}{:02}Z",
                time::code(u.date()),
                u.hour(),
                u.minute(),
                u.second()
            )
        })
        .collect::<Vec<_>>()
        .join(",")
}

/// Saves an event in a phone account's calendar (added, or changed when `e.id` is negative).
pub fn save_to_account(phone: &dyn Phone, e: &Event, store_calendar: i64) -> Result<(), String> {
    let z = tz(phone);
    let values = event_values(e, store_calendar, &z);
    let mut ops = Vec::new();
    let reminders: Vec<Value> = e
        .reminders()
        .iter()
        .map(|r| json!({"minutes": r.minutes, "method": if r.kind == REMINDER_EMAIL { 2 } else { 1 }}))
        .collect();
    if e.id < 0 {
        let id = -e.id;
        ops.push(Op::update("events", id, values));
        ops.push(Op::delete_of_event("reminders", id));
        for r in reminders {
            let mut r = r;
            crate::put(&mut r, "event_id", json!(id));
            ops.push(Op::insert("reminders", r));
        }
    } else {
        ops.push(Op::insert("events", values));
        for r in reminders {
            ops.push(Op::insert_for_new_event("reminders", 0, r));
        }
    }
    phone.store_apply(&ops, "").map(|_| ())
}

/// Deletes an event from its phone account (its apps sync the delete; there's no bin for these, family answer 36:
/// the warning comes first).
pub fn delete_from_account(phone: &dyn Phone, e: &Event) -> Result<(), String> {
    if e.id >= 0 {
        return Ok(());
    }
    phone
        .store_apply(&[Op::delete("events", -e.id)], "")
        .map(|_| ())
}

fn print(v: &Value) -> String {
    let d = Sha256::digest(v.to_string().as_bytes());
    d.iter().take(12).map(|b| format!("{b:02x}")).collect()
}

/// Brings Show in other apps' copy up to date (or takes it away when it's off). Returns how many changes were written.
pub fn mirror(k: &Kept, phone: &dyn Phone) -> Result<usize, String> {
    if !phone.calendar_allowed() {
        return Ok(0);
    }
    let account = account_name(phone);
    let z = tz(phone);
    let ours: Vec<StoreCalendar> = phone
        .store_calendars()
        .into_iter()
        .filter(|c| c.account_type == LOCAL && c.account == account)
        .collect();
    if !k.state.own.mirror_on {
        let ops: Vec<Op> = ours.iter().map(|c| Op::delete("calendars", c.id)).collect();
        let n = ops.len();
        phone.store_apply(&ops, account)?;
        return Ok(n);
    }
    let shown = k.shown_calendars();
    let mut ops = Vec::new();
    let wanted: Vec<&Calendar> = k.calendars.iter().filter(|c| !c.is_account()).collect();
    for c in &ours {
        if !wanted.iter().any(|w| format!("plenty:{}", w.id) == c.key) {
            ops.push(Op::delete("calendars", c.id));
        }
    }
    let mut written = ops.len();
    phone.store_apply(&std::mem::take(&mut ops), account)?;
    for cal in wanted {
        let key = format!("plenty:{}", cal.id);
        let visible = i32::from(shown.contains(&cal.id));
        let have = ours.iter().find(|c| c.key == key);
        let store_id = match have {
            Some(h) => {
                if h.name != cal.shown()
                    || h.colour as i32 != cal.color
                    || h.visible != (visible == 1)
                {
                    phone.store_apply(
                        &[Op::update("calendars", h.id, json!({"calendar_displayName": cal.shown(), "calendar_color": cal.color, "visible": visible}))],
                        account,
                    )?;
                    written += 1;
                }
                h.id
            }
            None => {
                let ids = phone.store_apply(
                    &[Op::insert(
                        "calendars",
                        json!({
                            "account_name": account, "account_type": LOCAL, "name": key,
                            "calendar_displayName": cal.shown(), "calendar_color": cal.color,
                            "calendar_access_level": ACCESS_READ, "ownerAccount": account, "visible": visible,
                            "sync_events": 1, "calendar_timezone": z.iana_name().unwrap_or("UTC"),
                        }),
                    )],
                    account,
                )?;
                written += 1;
                match ids.first() {
                    Some(i) => *i,
                    None => continue,
                }
            }
        };
        let there = phone.store_events(store_id);
        let mut seen = Vec::new();
        for e in k
            .events
            .iter()
            .filter(|e| e.calendar == cal.id && !e.is_task())
        {
            let mut v = event_values(e, store_id, &z);
            crate::put(&mut v, "hasAlarm", json!(0)); // reminders come from Plenty Calendar, never twice
            let p = print(&v);
            crate::put(&mut v, "sync_data1", json!(e.id.to_string()));
            crate::put(&mut v, "sync_data2", json!(p));
            seen.push(e.id.to_string());
            match there.iter().find(|x| x.sync1 == e.id.to_string()) {
                None => ops.push(Op::insert("events", v)),
                Some(x) if x.sync2 != p => ops.push(Op::update("events", x.id, v)),
                _ => {}
            }
        }
        for x in there.iter().filter(|x| !seen.contains(&x.sync1)) {
            ops.push(Op::delete("events", x.id));
        }
        for chunk in ops.chunks(200) {
            phone.store_apply(chunk, account)?;
        }
        written += ops.len();
        ops.clear();
    }
    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stored_event_reads_like_ours() {
        let z = time::zone("Australia/Brisbane");
        let se = StoreEvent {
            id: 12,
            title: "Work".into(),
            dtstart: 1_797_206_400_000,
            duration: "P1D".into(),
            all_day: true,
            rrule: "FREQ=WEEKLY;BYDAY=MO".into(),
            reminders: vec![plenty_shell::calstore::StoreReminder {
                minutes: 15,
                method: 1,
            }],
            ..StoreEvent::default()
        };
        let e = as_event(&se, 4, &z).unwrap();
        assert_eq!((e.id, e.calendar), (-12, -4));
        assert!(e.all_day());
        assert_eq!(time::day_code(e.start_ts, &z), "20261214");
        assert_eq!(time::day_code(e.end_ts, &z), "20261214");
        assert_eq!(e.repeat_rule, 1);
        assert_eq!(e.reminder_minutes[0], 15);
        let v = event_values(&e, 4, &z);
        assert_eq!(v["dtstart"], json!(1_797_206_400_000i64));
        assert_eq!(v["duration"], json!("P1D"));
    }
}
