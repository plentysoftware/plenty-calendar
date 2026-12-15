//! Saved shifts and Add shifts (new in 0.21.0, handover §5.13 and §6.4): a shift is a named start and finish
//! (overnight allowed) with its calendar, colour, reminder, unpaid break and place. Add shifts puts a picked shift on
//! every tapped day as ordinary events, each marked with the shift's id.
//!
//! Kept as `shifts`: `[{id, name, start "HH:MM", end "HH:MM", breakMinutes, calendar, colour, reminder, place}]`, up
//! to [`MAX`].

use jiff::civil::{Date, Time};
use jiff::tz::TimeZone;
use serde_json::{json, Value};

use crate::model::{Event, Reminder, REMINDER_NOTIFICATION, REMINDER_OFF, SOURCE_SIMPLE_CALENDAR};
use crate::time;
use crate::words::{fill, w};

/// The most shifts kept.
pub const MAX: usize = 30;

/// Every word key used here.
pub const KEYS: [&str; 7] = [
    "sh_morning",
    "sh_afternoon",
    "sh_evening",
    "sh_night",
    "sh_break",
    "sh_next_day",
    "sh_used#other",
];

/// One saved shift.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Shift {
    /// Its id.
    pub id: String,
    /// Its name ("Morning").
    pub name: String,
    /// Starts, `HH:MM`.
    pub start: String,
    /// Finishes, `HH:MM` (before the start: the next day).
    pub end: String,
    /// Unpaid break, minutes.
    pub break_minutes: i64,
    /// Its calendar, or -1 for Settings › Shifts › Calendar for shifts.
    pub calendar: i64,
    /// Its own colour, or 0 for the calendar's.
    pub colour: i32,
    /// A reminder, minutes before, or -1 for Settings › Shifts › Reminder for shifts.
    pub reminder: i32,
    /// Where.
    pub place: String,
}

/// `HH:MM` as a time, or None.
pub fn parse_hm(s: &str) -> Option<Time> {
    let (h, m) = s.trim().split_once(':')?;
    Time::new(h.parse().ok()?, m.parse().ok()?, 0, 0).ok()
}

/// A time as `HH:MM`.
pub fn hm(t: Time) -> String {
    format!("{:02}:{:02}", t.hour(), t.minute())
}

impl Shift {
    /// As kept.
    pub fn to_json(&self) -> Value {
        json!({
            "id": self.id, "name": self.name, "start": self.start, "end": self.end,
            "breakMinutes": self.break_minutes, "calendar": self.calendar, "colour": self.colour,
            "reminder": self.reminder, "place": self.place,
        })
    }

    /// From what's kept (None when its times can't be read).
    pub fn from_json(v: &Value) -> Option<Shift> {
        let s = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        let sh = Shift {
            id: s("id"),
            name: s("name"),
            start: s("start"),
            end: s("end"),
            break_minutes: v
                .get("breakMinutes")
                .and_then(Value::as_i64)
                .unwrap_or(0)
                .clamp(0, 600),
            calendar: v.get("calendar").and_then(Value::as_i64).unwrap_or(-1),
            colour: v.get("colour").and_then(Value::as_i64).unwrap_or(0) as i32,
            reminder: v.get("reminder").and_then(Value::as_i64).unwrap_or(-1) as i32,
            place: s("place"),
        };
        (!sh.id.is_empty() && parse_hm(&sh.start).is_some() && parse_hm(&sh.end).is_some())
            .then_some(sh)
    }

    /// It finishes the next day.
    pub fn overnight(&self) -> bool {
        match (parse_hm(&self.start), parse_hm(&self.end)) {
            (Some(a), Some(b)) => b <= a,
            _ => false,
        }
    }

    /// Why it can't be saved (a word key), or None.
    pub fn problem(&self) -> Option<&'static str> {
        if self.name.trim().is_empty() {
            Some("sh_needs_name")
        } else if parse_hm(&self.start).is_none() || parse_hm(&self.end).is_none() {
            Some("sh_needs_times")
        } else {
            None
        }
    }

    /// The event it makes on `day`: from the start to the finish (the next day for overnight ones) in `calendar`, with
    /// the reminder (`reminder` minutes before, -1 none), marked as made from this shift.
    pub fn event_on(
        &self,
        day: Date,
        calendar: i64,
        reminder: i32,
        now_ms: i64,
        tz: &TimeZone,
    ) -> Event {
        let start_t = parse_hm(&self.start).unwrap_or(Time::midnight());
        let end_t = parse_hm(&self.end).unwrap_or(start_t);
        let end_day = if end_t <= start_t {
            time::add_days(day, 1)
        } else {
            day
        };
        let mut e = Event::new();
        e.title = self.name.clone();
        e.start_ts = time::at(day, start_t, tz);
        e.end_ts = time::at(end_day, end_t, tz).max(e.start_ts);
        e.calendar = calendar;
        e.color = self.colour;
        e.location = self.place.clone();
        if self.break_minutes > 0 {
            e.description = fill("sh_break", &[&self.break_minutes.to_string()]);
        }
        if reminder != REMINDER_OFF {
            e.set_reminders(&[Reminder {
                minutes: reminder,
                kind: REMINDER_NOTIFICATION,
            }]);
        }
        e.shift = self.id.clone();
        e.source = SOURCE_SIMPLE_CALENDAR.into();
        e.last_updated = now_ms;
        e
    }

    /// Its hours in words, with the region's clock ("10:00 pm – 6:30 am").
    pub fn hours(&self, h24: bool) -> String {
        let f = |s: &str| {
            parse_hm(s)
                .map(|t| crate::format::time_of(t, h24))
                .unwrap_or_default()
        };
        format!("{} – {}", f(&self.start), f(&self.end))
    }
}

/// The saved shifts from what's kept (bad ones left out, at most [`MAX`]).
pub fn read_all(v: &Value) -> Vec<Shift> {
    v.as_array()
        .map(|a| a.iter().filter_map(Shift::from_json).take(MAX).collect())
        .unwrap_or_default()
}

/// All shifts as kept.
pub fn write_all(list: &[Shift]) -> Value {
    Value::Array(list.iter().take(MAX).map(Shift::to_json).collect())
}

/// "Start with the usual four": Morning, Afternoon, Evening and Night (handover §5.13), each with a fresh id.
pub fn usual_four(ids: &mut dyn FnMut() -> String) -> Vec<Shift> {
    [
        ("sh_morning", "06:00", "14:30"),
        ("sh_afternoon", "14:00", "22:30"),
        ("sh_evening", "17:00", "23:00"),
        ("sh_night", "22:00", "06:30"),
    ]
    .iter()
    .map(|(name, a, b)| Shift {
        id: ids(),
        name: w(name),
        start: (*a).into(),
        end: (*b).into(),
        calendar: -1,
        reminder: -1,
        ..Shift::default()
    })
    .collect()
}

/// The events Add shifts makes: one per tapped day (each day once), in day order.
pub fn add_events(
    picks: &[(Date, Shift)],
    calendar_of: &dyn Fn(&Shift) -> i64,
    reminder_of: &dyn Fn(&Shift) -> i32,
    now_ms: i64,
    tz: &TimeZone,
) -> Vec<Event> {
    let mut sorted: Vec<&(Date, Shift)> = picks.iter().collect();
    sorted.sort_by_key(|(d, _)| *d);
    sorted.dedup_by_key(|(d, _)| *d);
    sorted
        .iter()
        .map(|(d, s)| s.event_on(*d, calendar_of(s), reminder_of(s), now_ms, tz))
        .collect()
}

/// "Used 24 times".
pub fn used(n: i64) -> String {
    crate::words::count("sh_used", n)
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    #[test]
    fn overnight_ends_the_next_day() {
        let tz = time::zone("Australia/Brisbane");
        let mut n = 0;
        let four = usual_four(&mut || {
            n += 1;
            format!("s{n}")
        });
        let night = &four[3];
        assert!(night.overnight());
        let e = night.event_on(date(2026, 12, 14), 4, 30, 0, &tz);
        assert_eq!(time::day_code(e.end_ts, &tz), "20261215");
        assert_eq!(e.end_ts - e.start_ts, 8 * 3600 + 1800);
        assert_eq!(e.reminder_minutes[0], 30);
        assert_eq!(e.shift, "s4");
    }

    #[test]
    fn keeps_local_times_across_daylight_saving() {
        let tz = time::zone("Australia/Sydney");
        let s = Shift {
            id: "a".into(),
            name: "Night".into(),
            start: "22:00".into(),
            end: "06:00".into(),
            ..Shift::default()
        };
        // clocks go forward early on Sunday 4 October 2026
        let e = s.event_on(date(2026, 10, 3), 1, -1, 0, &tz);
        assert_eq!(time::zoned(e.start_ts, &tz).hour(), 22);
        assert_eq!(time::zoned(e.end_ts, &tz).hour(), 6);
        assert_eq!(e.end_ts - e.start_ts, 7 * 3600);
    }

    #[test]
    fn one_event_per_tapped_day() {
        let tz = time::zone("Australia/Brisbane");
        let s = Shift {
            id: "m".into(),
            name: "Morning".into(),
            start: "06:00".into(),
            end: "14:30".into(),
            break_minutes: 30,
            ..Shift::default()
        };
        let picks = vec![
            (date(2026, 12, 16), s.clone()),
            (date(2026, 12, 14), s.clone()),
            (date(2026, 12, 16), s.clone()),
        ];
        let ev = add_events(&picks, &|_| 2, &|_| -1, 0, &tz);
        assert_eq!(ev.len(), 2);
        assert!(ev[0].start_ts < ev[1].start_ts);
        assert!(ev[0].description.contains("30"));
        let back = read_all(&write_all(std::slice::from_ref(&s)));
        assert_eq!(back, vec![s]);
    }
}
