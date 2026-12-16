//! What the main views show (handover §5.1 to §5.4 and §5.10): every time an event happens in a range, in the shown
//! calendars (the app's own and the phone accounts' shown), with its title (birthdays' ages), colour, whether it's
//! past or ticked, and the line under it; grouped by day for Month with the day, Agenda and search.

use calendar::model::{Calendar, Event};
use calendar::repeat;
use calendar::time;
use jiff::civil::Date;

use crate::keep::Kept;
use crate::phone::{now_secs, tz, Phone};

/// One time an event happens, ready to show.
#[derive(Debug, Clone, PartialEq)]
pub struct Occ {
    /// The event (negative: a phone account's).
    pub id: i64,
    /// This time's start and end (seconds).
    pub start: i64,
    /// The end.
    pub end: i64,
    /// Its title as shown.
    pub title: String,
    /// Its colour (its own, else its calendar's).
    pub colour: i32,
    /// Its calendar.
    pub calendar: i64,
    /// All day.
    pub all_day: bool,
    /// A task.
    pub task: bool,
    /// A ticked task.
    pub done: bool,
    /// Over (dimmed when Dim past events is on).
    pub past: bool,
    /// The line under it: the place, or the description (Show descriptions, Description instead of place), or the
    /// calendar's name.
    pub line: String,
}

/// What a view draws from: the shown calendars (with phone accounts') and their events.
pub struct Source<'a> {
    /// Calendars, the app's and the phone accounts'.
    pub calendars: Vec<Calendar>,
    /// Events, the app's and the phone accounts'.
    pub events: Vec<&'a Event>,
}

/// The shown calendars and events, with the phone accounts' passed in (`accounts`).
pub fn source<'a>(k: &'a Kept, accounts: &'a (Vec<Calendar>, Vec<Event>)) -> Source<'a> {
    let shown = k.shown_calendars();
    let mut calendars: Vec<Calendar> = k
        .calendars
        .iter()
        .filter(|c| shown.contains(&c.id))
        .cloned()
        .collect();
    calendars.extend(accounts.0.iter().cloned());
    let ids: Vec<i64> = calendars.iter().map(|c| c.id).collect();
    let events = k
        .events
        .iter()
        .chain(accounts.1.iter())
        .filter(|e| ids.contains(&e.calendar))
        .collect();
    Source { calendars, events }
}

/// Every time something happens from `from` to `to` (seconds), in time order. `query` keeps only matches (title,
/// place, description).
pub fn occurrences(
    k: &Kept,
    src: &Source<'_>,
    from: i64,
    to: i64,
    query: &str,
    phone: &dyn Phone,
) -> Vec<Occ> {
    let z = tz(phone);
    let now = now_secs(phone);
    let s = &k.state.settings;
    let show_desc = s.on("display_description");
    let replace = s.on("replace_description");
    let q = query.trim().to_lowercase();
    let mut out = Vec::new();
    for e in &src.events {
        if !q.is_empty()
            && !e.title.to_lowercase().contains(&q)
            && !e.location.to_lowercase().contains(&q)
            && !e.description.to_lowercase().contains(&q)
        {
            continue;
        }
        let cal = src.calendars.iter().find(|c| c.id == e.calendar);
        let kind = cal.map(|c| c.kind).unwrap_or(0);
        for o in repeat::occurrences(e, from, to, &z) {
            let line = if show_desc && replace && !e.description.is_empty() {
                e.description.lines().next().unwrap_or("").to_string()
            } else if !e.location.is_empty() {
                e.location.clone()
            } else if show_desc && !e.description.is_empty() {
                e.description.lines().next().unwrap_or("").to_string()
            } else {
                cal.map(|c| c.shown()).unwrap_or_default()
            };
            out.push(Occ {
                id: e.id,
                start: o.start,
                end: o.end,
                title: repeat::title_for(e, &o, kind, &z),
                colour: if e.color != 0 {
                    e.color
                } else {
                    cal.map(|c| c.color).unwrap_or(0xFF2E_2A6Bu32 as i32)
                },
                calendar: e.calendar,
                all_day: e.all_day(),
                task: e.is_task(),
                done: repeat::ticked(e, o.start, &k.ticked),
                past: repeat::is_past(e, &o, now, &z),
                line,
            });
        }
    }
    out.sort_by_key(|o| (o.start, !o.all_day));
    out
}

/// The times on one day (all day first), from a list already worked out.
pub fn on_day(list: &[Occ], d: Date, z: &jiff::tz::TimeZone) -> Vec<Occ> {
    let a = time::start_of_day(d, z);
    let b = time::end_of_day(d, z) + 59;
    let mut out: Vec<Occ> = list
        .iter()
        .filter(|o| o.start <= b && (o.end > a || (o.end == o.start && o.start >= a)))
        .cloned()
        .collect();
    out.sort_by_key(|o| (!o.all_day, o.start));
    out
}

/// Times grouped by day, for Agenda and search: (day, its times), in day order, each time under the day it starts
/// (an event over several days under each day it covers, in Agenda).
pub fn by_day(
    list: &[Occ],
    from: Date,
    days: i64,
    z: &jiff::tz::TimeZone,
) -> Vec<(Date, Vec<Occ>)> {
    let mut out = Vec::new();
    for i in 0..days {
        let d = time::add_days(from, i);
        let day = on_day(list, d, z);
        if !day.is_empty() {
            out.push((d, day));
        }
    }
    out
}

/// Whether an event shows in a view's all-day row: all day, or (with the setting) going past midnight.
pub fn in_all_day_row(o: &Occ, midnight_on_top: bool, z: &jiff::tz::TimeZone) -> bool {
    o.all_day
        || (midnight_on_top
            && time::date_of(o.start, z) != time::date_of((o.end - 1).max(o.start), z))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::phone::fake::Fake;

    #[test]
    fn a_week_of_times() {
        let dir = tempfile::tempdir().unwrap();
        let phone = Fake::new(dir.path().to_path_buf());
        let mut k = Kept::open(&phone).unwrap();
        k.ensure_first_calendar(1).unwrap();
        let mut e = Event::new();
        e.id = 3;
        e.title = "Swim".into();
        e.location = "Pool".into();
        e.start_ts = 1_797_204_600;
        e.end_ts = e.start_ts + 3600;
        e.repeat_interval = calendar::model::DAY;
        k.save_event(e, 1).unwrap();
        let acc = (Vec::new(), Vec::new());
        let src = source(&k, &acc);
        let z = tz(&phone);
        let list = occurrences(
            &k,
            &src,
            1_797_170_400,
            1_797_170_400 + 7 * 86_400,
            "",
            &phone,
        );
        assert_eq!(list.len(), 7);
        assert_eq!(list[0].line, "Pool");
        let days = by_day(&list, jiff::civil::date(2026, 12, 14), 7, &z);
        assert_eq!(days.len(), 7);
        assert!(occurrences(
            &k,
            &src,
            1_797_170_400,
            1_797_170_400 + 86_400,
            "nothing",
            &phone
        )
        .is_empty());
    }
}
