//! .ics files in and out (RFC 5545): events (VEVENT) and tasks (VTODO) with their reminders (VALARM), repeats
//! (RRULE), skipped days (EXDATE), changed single times (RECURRENCE-ID), time zones (TZID, by their IANA names) and
//! all-day dates. Reading checks every entry and never stops on a bad one; writing is what 0.20.4 wrote, so its files
//! and ours read in either app.

use jiff::civil::Time;
use jiff::tz::TimeZone;

use crate::model::{
    parse_hex, Event, Reminder, FLAG_MISSING_YEAR, FLAG_TASK_COMPLETED, MAX_DESCRIPTION, MAX_TITLE,
    REMINDER_EMAIL, REMINDER_NOTIFICATION, SOURCE_IMPORTED_ICS, STATUS_CANCELLED, STATUS_CONFIRMED,
    STATUS_TENTATIVE, TYPE_TASK,
};
use crate::rrule::{duration_code, duration_secs, parse_moment, to_rule, Repeat};
use crate::time;

/// The most a file may be (a linked calendar's: 10 MB, handover §9).
pub const MAX_BYTES: usize = 10 * 1024 * 1024;
/// The most entries read from one file.
pub const MAX_ENTRIES: usize = 50_000;

/// One event or task read from a file, with the calendar it named.
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    /// The event (its `calendar` not yet set; `id` 0).
    pub event: Event,
    /// The calendar it named (CATEGORIES), or "".
    pub category: String,
    /// That calendar's colour, when the file says.
    pub category_color: Option<i32>,
    /// The time of a repeating event this one replaces (RECURRENCE-ID), with the UID it belongs to.
    pub replaces: Option<(String, i64)>,
}

/// What reading a file gave.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Read {
    /// What came in.
    pub items: Vec<Item>,
    /// Entries that couldn't be read (left out).
    pub skipped: usize,
    /// It was a calendar file at all (`BEGIN:VCALENDAR`).
    pub calendar: bool,
}

/// One line: its name, parameters and value.
#[derive(Debug, Clone)]
struct Line {
    name: String,
    params: Vec<(String, String)>,
    value: String,
}

impl Line {
    fn param(&self, k: &str) -> Option<&str> {
        self.params
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(k))
            .map(|(_, v)| v.as_str())
    }
}

/// Lines unfolded (a line starting with a space or tab continues the one before).
fn unfold(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for raw in text.trim_start_matches('\u{feff}').split('\n') {
        let l = raw.strip_suffix('\r').unwrap_or(raw);
        if (l.starts_with(' ') || l.starts_with('\t')) && !out.is_empty() {
            if let Some(last) = out.last_mut() {
                last.push_str(l.get(1..).unwrap_or(""));
            }
        } else if !l.is_empty() {
            out.push(l.to_string());
        }
    }
    out
}

fn split_line(l: &str) -> Option<Line> {
    // the value starts at the first ':' outside quotes
    let mut quoted = false;
    let mut cut = None;
    for (i, c) in l.char_indices() {
        match c {
            '"' => quoted = !quoted,
            ':' if !quoted => {
                cut = Some(i);
                break;
            }
            _ => {}
        }
    }
    let cut = cut?;
    let head = l.get(..cut)?;
    let value = l.get(cut + 1..)?.to_string();
    let mut parts = head.split(';');
    let name = parts.next()?.trim().to_ascii_uppercase();
    let params = parts
        .filter_map(|p| p.split_once('='))
        .map(|(k, v)| {
            (
                k.trim().to_ascii_uppercase(),
                v.trim().trim_matches('"').to_string(),
            )
        })
        .collect();
    Some(Line {
        name,
        params,
        value,
    })
}

/// Text with RFC 5545's escapes undone.
fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.next() {
                Some('n') | Some('N') => out.push('\n'),
                Some(o) => out.push(o),
                None => {}
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// Text escaped for a file.
fn escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('\r', "")
        .replace('\n', "\\n")
        .replace(',', "\\,")
        .replace(';', "\\;")
}

fn clip(s: String, max: usize) -> String {
    if s.chars().count() <= max {
        s
    } else {
        s.chars().take(max).collect()
    }
}

/// A moment from a line, read in its TZID (or `phone`); all-day when it's a date. (seconds, all day)
fn moment(l: &Line, phone: &TimeZone) -> Option<(i64, bool)> {
    let date_only = l
        .param("VALUE")
        .map(|v| v.eq_ignore_ascii_case("DATE"))
        .unwrap_or(false)
        || l.value.trim().len() == 8;
    let zone = l
        .param("TZID")
        .filter(|z| time::known_zone(z))
        .map(time::zone)
        .unwrap_or_else(|| phone.clone());
    if date_only {
        let d = time::from_code(l.value.trim().get(0..8)?)?;
        Some((time::start_of_day(d, phone), true))
    } else {
        parse_moment(&l.value, &zone).map(|t| (t, false))
    }
}

struct Building {
    lines: Vec<Line>,
    alarms: Vec<Vec<Line>>,
    task: bool,
}

fn build(b: &Building, phone: &TimeZone) -> Option<Item> {
    let mut e = Event::new();
    e.source = SOURCE_IMPORTED_ICS.into();
    if b.task {
        e.kind = TYPE_TASK;
    }
    let mut start: Option<(i64, bool)> = None;
    let mut end: Option<(i64, bool)> = None;
    let mut duration: Option<i64> = None;
    let mut rule = String::new();
    let mut category = String::new();
    let mut category_color = None;
    let mut replaces = None;
    let mut tz_name = String::new();
    for l in &b.lines {
        match l.name.as_str() {
            "SUMMARY" => e.title = clip(unescape(&l.value), MAX_TITLE),
            "DESCRIPTION" => e.description = clip(unescape(&l.value), MAX_DESCRIPTION),
            "LOCATION" => e.location = clip(unescape(&l.value), MAX_TITLE),
            "UID" => e.import_id = l.value.trim().to_string(),
            "DTSTART" => {
                start = moment(l, phone);
                if let Some(z) = l.param("TZID").filter(|z| time::known_zone(z)) {
                    tz_name = z.to_string();
                }
            }
            "DTEND" | "DUE" => end = moment(l, phone),
            "DURATION" => duration = Some(duration_secs(&l.value)),
            "RRULE" => rule = l.value.clone(),
            "EXDATE" => {
                for v in l.value.split(',') {
                    let one = Line {
                        name: String::new(),
                        params: l.params.clone(),
                        value: v.to_string(),
                    };
                    if let Some((t, _)) = moment(&one, phone) {
                        let c = time::day_code(t, phone);
                        if !e.repetition_exceptions.contains(&c) {
                            e.repetition_exceptions.push(c);
                        }
                    }
                }
            }
            "RECURRENCE-ID" => {
                if let Some((t, _)) = moment(l, phone) {
                    replaces = Some((String::new(), t));
                }
            }
            "CATEGORIES" => {
                category = unescape(l.value.split(',').next().unwrap_or(""))
                    .trim()
                    .to_string()
            }
            "X-FOSSIFY-CATEGORY-COLOR" | "X-SMT-CATEGORY-COLOR" | "CATEGORY_COLOR" => {
                category_color = l.value.trim().parse::<i64>().ok().map(|n| n as i32)
            }
            "X-FOSSIFY-EVENT-COLOR" => {
                e.color = l.value.trim().parse::<i64>().map(|n| n as i32).unwrap_or(0)
            }
            "COLOR" => {
                if e.color == 0 {
                    e.color = parse_hex(&l.value).unwrap_or(0);
                }
            }
            "X-FOSSIFY-MISSING-YEAR" | "X-SMT-MISSING-YEAR" => {
                if l.value.trim() == "1" {
                    e.flags |= FLAG_MISSING_YEAR;
                }
            }
            "STATUS" => match l.value.trim().to_ascii_uppercase().as_str() {
                "CANCELLED" => e.status = STATUS_CANCELLED,
                "TENTATIVE" => e.status = STATUS_TENTATIVE,
                "COMPLETED" => e.flags |= FLAG_TASK_COMPLETED,
                _ => e.status = STATUS_CONFIRMED,
            },
            "CLASS" => {
                e.access_level = match l.value.trim().to_ascii_uppercase().as_str() {
                    "CONFIDENTIAL" => 1,
                    "PRIVATE" => 2,
                    "PUBLIC" => 3,
                    _ => 0,
                }
            }
            "TRANSP" => {
                e.availability = i32::from(l.value.trim().eq_ignore_ascii_case("TRANSPARENT"))
            }
            "LAST-MODIFIED" => {
                if let Some(t) = parse_moment(&l.value, &TimeZone::UTC) {
                    e.last_updated = t * 1000;
                }
            }
            _ => {}
        }
    }
    let (s, all_day) = start?;
    e.start_ts = s;
    e.set_all_day(all_day);
    if !all_day && !tz_name.is_empty() {
        e.time_zone = tz_name;
    }
    e.end_ts = if e.is_task() {
        s
    } else if all_day {
        // DTEND is the day after the last day; 0.20.4 keeps noon on the last day
        let last = match end {
            Some((t, _)) if t > s => time::add_days(time::date_of(t, phone), -1),
            _ => match duration {
                Some(d) if d > 86_400 => time::date_of(s + d - 1, phone),
                _ => time::date_of(s, phone),
            },
        };
        time::noon(last, phone).max(s)
    } else {
        match (end, duration) {
            (Some((t, _)), _) => t.max(s),
            (None, Some(d)) => s + d.max(0),
            _ => s,
        }
    };
    if !rule.is_empty() {
        let r = Repeat::parse(&rule, s, phone);
        e.repeat_interval = r.interval;
        e.repeat_rule = r.rule;
        e.repeat_limit = r.limit;
    }
    let mut reminders = Vec::new();
    for a in &b.alarms {
        let Some(trigger) = a.iter().find(|l| l.name == "TRIGGER") else {
            continue;
        };
        if trigger
            .param("VALUE")
            .map(|v| v.eq_ignore_ascii_case("DATE-TIME"))
            .unwrap_or(false)
        {
            if let Some(t) = parse_moment(&trigger.value, phone) {
                reminders.push(Reminder {
                    minutes: ((s - t) / 60) as i32,
                    kind: REMINDER_NOTIFICATION,
                });
            }
            continue;
        }
        let secs = duration_secs(&trigger.value);
        let before = trigger.value.trim_start().starts_with('-');
        let minutes = (secs / 60) as i32;
        let kind = if a
            .iter()
            .any(|l| l.name == "ACTION" && l.value.trim().eq_ignore_ascii_case("EMAIL"))
        {
            REMINDER_EMAIL
        } else {
            REMINDER_NOTIFICATION
        };
        reminders.push(Reminder {
            minutes: if before || minutes == 0 {
                minutes
            } else {
                -minutes
            },
            kind,
        });
    }
    reminders.sort_by_key(|r| r.minutes);
    reminders.dedup_by_key(|r| r.minutes);
    e.set_reminders(&reminders);
    let replaces = replaces.map(|(_, t)| (e.import_id.clone(), t));
    Some(Item {
        event: e,
        category,
        category_color,
        replaces,
    })
}

/// Reads an .ics file. Never fails: what can't be read is counted in `skipped`.
pub fn read(text: &str, phone: &TimeZone) -> Read {
    let mut out = Read::default();
    let mut current: Option<Building> = None;
    let mut alarm: Option<Vec<Line>> = None;
    for raw in unfold(text) {
        let Some(l) = split_line(&raw) else {
            continue;
        };
        match (
            l.name.as_str(),
            l.value.trim().to_ascii_uppercase().as_str(),
        ) {
            ("BEGIN", "VCALENDAR") => out.calendar = true,
            ("BEGIN", "VEVENT") | ("BEGIN", "VTODO") => {
                current = Some(Building {
                    lines: Vec::new(),
                    alarms: Vec::new(),
                    task: l.value.trim().eq_ignore_ascii_case("VTODO"),
                })
            }
            ("BEGIN", "VALARM") => alarm = Some(Vec::new()),
            ("END", "VALARM") => {
                if let (Some(a), Some(b)) = (alarm.take(), current.as_mut()) {
                    b.alarms.push(a);
                }
            }
            ("END", "VEVENT") | ("END", "VTODO") => {
                if let Some(b) = current.take() {
                    if out.items.len() >= MAX_ENTRIES {
                        out.skipped += 1;
                        continue;
                    }
                    match build(&b, phone) {
                        Some(i) => out.items.push(i),
                        None => out.skipped += 1,
                    }
                }
            }
            _ => {
                if let Some(a) = alarm.as_mut() {
                    a.push(l);
                } else if let Some(b) = current.as_mut() {
                    b.lines.push(l);
                }
            }
        }
    }
    out
}

/// Whether some bytes look like a calendar file (what a link gave, before its events are replaced).
pub fn looks_like_calendar(bytes: &[u8]) -> bool {
    let head = String::from_utf8_lossy(bytes.get(..bytes.len().min(4096)).unwrap_or(&[]));
    head.trim_start_matches(['\u{feff}', ' ', '\r', '\n', '\t'])
        .to_ascii_uppercase()
        .starts_with("BEGIN:VCALENDAR")
}

/// What writing needs to know about each event's calendar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalendarInfo {
    /// Its name.
    pub title: String,
    /// Its colour.
    pub color: i32,
}

fn fold(line: &str, out: &mut String) {
    // 75 octets a line, never cutting a character
    let mut count = 0;
    for c in line.chars() {
        let n = c.len_utf8();
        if count + n > 75 {
            out.push_str("\r\n ");
            count = 1;
        }
        out.push(c);
        count += n;
    }
    out.push_str("\r\n");
}

fn utc_stamp(ts: i64) -> String {
    let z = time::zoned(ts, &TimeZone::UTC);
    format!(
        "{}T{:02}{:02}{:02}Z",
        time::code(z.date()),
        z.hour(),
        z.minute(),
        z.second()
    )
}

/// Writes events and tasks as one .ics file (what 0.20.4 wrote). `calendar_of` names each event's calendar;
/// `now` is the export's time (seconds).
pub fn write(
    events: &[Event],
    calendar_of: &dyn Fn(i64) -> Option<CalendarInfo>,
    now: i64,
    phone: &TimeZone,
) -> String {
    let mut out = String::new();
    for l in [
        "BEGIN:VCALENDAR",
        "PRODID:-//Plenty Software//Plenty Calendar//EN",
        "VERSION:2.0",
    ] {
        fold(l, &mut out);
    }
    let stamp = utc_stamp(now);
    for e in events {
        let cal = calendar_of(e.calendar);
        let mut lines: Vec<String> = Vec::new();
        lines.push(
            if e.is_task() {
                "BEGIN:VTODO"
            } else {
                "BEGIN:VEVENT"
            }
            .into(),
        );
        if !e.title.is_empty() {
            lines.push(format!("SUMMARY:{}", escape(&e.title)));
        }
        if !e.import_id.is_empty() {
            lines.push(format!("UID:{}", e.import_id));
        } else {
            lines.push(format!("UID:plenty-calendar-{}-{}", e.id, e.start_ts));
        }
        if let Some(c) = &cal {
            lines.push(format!("X-FOSSIFY-CATEGORY-COLOR:{}", c.color));
            if e.color != 0 && e.color != c.color {
                lines.push(format!("X-FOSSIFY-EVENT-COLOR:{}", e.color));
                lines.push(format!(
                    "COLOR:{}",
                    crate::model::hex(e.color).to_lowercase()
                ));
            }
            lines.push(format!("CATEGORIES:{}", escape(&c.title)));
        }
        lines.push(format!(
            "LAST-MODIFIED:{}",
            utc_stamp(if e.last_updated > 0 {
                e.last_updated / 1000
            } else {
                now
            })
        ));
        if !e.is_task() {
            lines.push(format!(
                "TRANSP:{}",
                if e.availability == 1 {
                    "TRANSPARENT"
                } else {
                    "OPAQUE"
                }
            ));
        }
        if !e.location.is_empty() {
            lines.push(format!("LOCATION:{}", escape(&e.location)));
        }
        let zone = if time::known_zone(&e.time_zone) {
            time::zone(&e.time_zone)
        } else {
            phone.clone()
        };
        if e.all_day() {
            lines.push(format!(
                "DTSTART;VALUE=DATE:{}",
                time::day_code(e.start_ts, phone)
            ));
            if !e.is_task() {
                let last = time::date_of(e.end_ts.max(e.start_ts), phone);
                lines.push(format!(
                    "DTEND;VALUE=DATE:{}",
                    time::code(time::add_days(last, 1))
                ));
            }
        } else if !e.time_zone.is_empty() && time::known_zone(&e.time_zone) {
            let s = time::zoned(e.start_ts, &zone);
            lines.push(format!(
                "DTSTART;TZID={}:{}T{:02}{:02}{:02}",
                e.time_zone,
                time::code(s.date()),
                s.hour(),
                s.minute(),
                s.second()
            ));
            if !e.is_task() {
                let t = time::zoned(e.end_ts, &zone);
                lines.push(format!(
                    "DTEND;TZID={}:{}T{:02}{:02}{:02}",
                    e.time_zone,
                    time::code(t.date()),
                    t.hour(),
                    t.minute(),
                    t.second()
                ));
            }
        } else {
            lines.push(format!("DTSTART:{}", utc_stamp(e.start_ts)));
            if !e.is_task() {
                lines.push(format!("DTEND:{}", utc_stamp(e.end_ts)));
            }
        }
        if !e.is_task() {
            lines.push(format!(
                "X-FOSSIFY-MISSING-YEAR:{}",
                i32::from(e.missing_year())
            ));
        }
        lines.push(format!("DTSTAMP:{stamp}"));
        if !e.is_task() {
            lines.push(format!(
                "CLASS:{}",
                match e.access_level {
                    2 => "PRIVATE",
                    1 => "CONFIDENTIAL",
                    _ => "PUBLIC",
                }
            ));
            lines.push(format!(
                "STATUS:{}",
                match e.status {
                    STATUS_CONFIRMED => "CONFIRMED",
                    STATUS_CANCELLED => "CANCELLED",
                    _ => "TENTATIVE",
                }
            ));
        } else if e.completed() {
            lines.push("STATUS:COMPLETED".into());
        }
        let rule = to_rule(e, &zone);
        if !rule.is_empty() {
            lines.push(format!("RRULE:{rule}"));
        }
        if !e.description.is_empty() {
            lines.push(format!("DESCRIPTION:{}", escape(&e.description)));
        }
        for r in e.reminders() {
            lines.push("BEGIN:VALARM".into());
            lines.push(format!("DESCRIPTION:{}", escape(&e.title)));
            lines.push(if r.kind == REMINDER_EMAIL {
                "ACTION:EMAIL".into()
            } else {
                "ACTION:DISPLAY".into()
            });
            let sign = if r.minutes < -1 { "" } else { "-" };
            lines.push(format!(
                "TRIGGER:{sign}{}",
                duration_code(i64::from(r.minutes))
            ));
            lines.push("END:VALARM".into());
        }
        for x in &e.repetition_exceptions {
            if e.all_day() {
                lines.push(format!("EXDATE;VALUE=DATE:{x}"));
            } else if let Some(d) = time::from_code(x) {
                let t = time::zoned(e.start_ts, &zone).time();
                let at = time::at(
                    d,
                    Time::constant(t.hour(), t.minute(), t.second(), 0),
                    &zone,
                );
                lines.push(format!("EXDATE:{}", utc_stamp(at)));
            }
        }
        lines.push(
            if e.is_task() {
                "END:VTODO"
            } else {
                "END:VEVENT"
            }
            .into(),
        );
        for l in lines {
            fold(&l, &mut out);
        }
    }
    fold("END:VCALENDAR", &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{DAY, WEEK};

    fn tz() -> TimeZone {
        time::zone("Australia/Brisbane")
    }

    const FILE: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:abc@example.org\r\nSUMMARY:Footy\\, round 1\r\nCATEGORIES:Sport\r\nDTSTART;TZID=Australia/Sydney:20270320T143000\r\nDTEND;TZID=Australia/Sydney:20270320T163000\r\nRRULE:FREQ=WEEKLY;COUNT=10;BYDAY=SA\r\nEXDATE;TZID=Australia/Sydney:20270327T143000\r\nLOCATION:The \r\n oval\r\nBEGIN:VALARM\r\nACTION:DISPLAY\r\nTRIGGER:-PT30M\r\nEND:VALARM\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nSUMMARY:School holidays\r\nDTSTART;VALUE=DATE:20270403\r\nDTEND;VALUE=DATE:20270419\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nSUMMARY:no start\r\nEND:VEVENT\r\nBEGIN:VTODO\r\nSUMMARY:Pay rego\r\nDUE;VALUE=DATE:20270101\r\nDTSTART;VALUE=DATE:20270101\r\nSTATUS:COMPLETED\r\nEND:VTODO\r\nEND:VCALENDAR\r\n";

    #[test]
    fn reads_a_file() {
        let r = read(FILE, &tz());
        assert!(r.calendar);
        assert_eq!(r.items.len(), 3);
        assert_eq!(r.skipped, 1);
        let f = &r.items[0].event;
        assert_eq!(f.title, "Footy, round 1");
        assert_eq!(f.location, "The oval");
        assert_eq!(r.items[0].category, "Sport");
        assert_eq!(f.time_zone, "Australia/Sydney");
        assert_eq!(f.end_ts - f.start_ts, 7200);
        assert_eq!(f.repeat_interval, WEEK);
        assert_eq!(f.repeat_rule, 32);
        assert_eq!(f.repeat_limit, -10);
        assert_eq!(f.repetition_exceptions, vec!["20270327"]);
        assert_eq!(f.reminder_minutes[0], 30);
        let h = &r.items[1].event;
        assert!(h.all_day());
        assert_eq!(time::day_code(h.start_ts, &tz()), "20270403");
        assert_eq!(time::day_code(h.end_ts, &tz()), "20270418");
        let t = &r.items[2].event;
        assert!(t.is_task() && t.completed());
    }

    #[test]
    fn in_out_and_in_again_loses_nothing() {
        let r = read(FILE, &tz());
        let mut events: Vec<Event> = r.items.iter().map(|i| i.event.clone()).collect();
        for (n, e) in events.iter_mut().enumerate() {
            e.id = n as i64 + 1;
            e.calendar = 7;
        }
        let info = |_: i64| {
            Some(CalendarInfo {
                title: "Sport".into(),
                color: -16_776_961,
            })
        };
        let text = write(&events, &info, 1_797_204_600, &tz());
        assert!(text.lines().all(|l| l.len() <= 76));
        let again = read(&text, &tz());
        assert_eq!(again.items.len(), 3);
        for (a, b) in events.iter().zip(again.items.iter()) {
            let b = &b.event;
            assert_eq!(a.title, b.title);
            assert_eq!(a.start_ts, b.start_ts);
            assert_eq!(a.end_ts, b.end_ts);
            assert_eq!(a.repeat_interval, b.repeat_interval);
            assert_eq!(a.repeat_rule, b.repeat_rule);
            assert_eq!(a.repeat_limit, b.repeat_limit);
            assert_eq!(a.repetition_exceptions, b.repetition_exceptions);
            assert_eq!(a.reminder_minutes, b.reminder_minutes);
            assert_eq!(a.location, b.location);
            assert_eq!(a.flags, b.flags);
        }
        assert_eq!(again.items[0].category, "Sport");
    }

    #[test]
    fn junk_never_stops_it() {
        let r = read(
            "not a calendar\nBEGIN:VEVENT\nDTSTART:bad\nEND:VEVENT",
            &tz(),
        );
        assert!(!r.calendar);
        assert_eq!(r.items.len(), 0);
        assert!(looks_like_calendar(b"\xef\xbb\xbfBEGIN:VCALENDAR\r\n"));
        assert!(!looks_like_calendar(b"<html>"));
        let _ = DAY;
    }
}
