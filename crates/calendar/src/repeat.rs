//! When a repeating event happens, by 0.20.4's own rules (Fossify's `Event.addIntervalTime`, `isOnProperWeek` and the
//! two loops in `EventsHelper`: repeating a number of times, and until a date or forever). Only the range asked is
//! worked out, never a forever list, and no event is stepped more than [`MAX_STEPS`] times.
//!
//! All of it is read on the phone's clock (`tz`), as 0.20.4 read it in Joda's default zone: "every day at 9 am" stays
//! at 9 am across a daylight-saving change.

use jiff::civil::{Date, DateTime};
use jiff::tz::TimeZone;
use jiff::Span;

use crate::model::{
    Event, Ticked, CAL_ANNIVERSARIES, CAL_BIRTHDAYS, DAY, FLAG_TASK_COMPLETED, MONTH,
    REPEAT_ORDER_WEEKDAY, REPEAT_ORDER_WEEKDAY_USE_LAST, REPEAT_SAME_DAY, WEEK, YEAR,
};
use crate::time::{self, day_code};

/// The most steps one event takes through a range (an event every day for a hundred years is 36,500).
pub const MAX_STEPS: usize = 200_000;

/// One time an event happens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Occurrence {
    /// The event's id.
    pub id: i64,
    /// When this time starts (seconds).
    pub start: i64,
    /// When it ends.
    pub end: i64,
}

/// Every `n` weeks (`repeat_interval` is a whole number of weeks).
pub fn is_weekly(interval: i32) -> bool {
    interval != 0 && interval % WEEK == 0
}

/// Every `n` months.
pub fn is_monthly(interval: i32) -> bool {
    interval != 0 && interval % MONTH == 0
}

/// Every `n` years.
pub fn is_yearly(interval: i32) -> bool {
    interval != 0 && interval % YEAR == 0
}

/// The weekday bit 0.20.4 uses for a day: Monday 1, Tuesday 2 … Sunday 64.
pub fn day_bit(d: Date) -> i32 {
    1 << (time::iso_day(d) - 1)
}

fn local(ts: i64, tz: &TimeZone) -> DateTime {
    time::zoned(ts, tz).datetime()
}

fn instant(dt: DateTime, tz: &TimeZone) -> i64 {
    dt.to_zoned(tz.clone())
        .map(|z| z.timestamp().as_second())
        .unwrap_or(0)
}

fn plus_months(dt: DateTime, n: i64) -> DateTime {
    dt.checked_add(Span::new().months(n)).unwrap_or(dt)
}

fn plus_years(dt: DateTime, n: i64) -> DateTime {
    dt.checked_add(Span::new().years(n)).unwrap_or(dt)
}

fn plus_days(dt: DateTime, n: i64) -> DateTime {
    dt.checked_add(Span::new().days(n)).unwrap_or(dt)
}

fn with_day(dt: DateTime, day: i8) -> Option<DateTime> {
    dt.date()
        .with()
        .day(day)
        .build()
        .ok()
        .map(|d| DateTime::from_parts(d, dt.time()))
}

fn dim(dt: DateTime) -> i8 {
    dt.date().days_in_month()
}

/// Joda's `withDayOfWeek`: the day with that weekday (Monday 1 .. Sunday 7) in the same Monday-to-Sunday week.
fn with_weekday(dt: DateTime, iso: i32) -> DateTime {
    plus_days(dt, i64::from(iso - time::iso_day(dt.date())))
}

/// 0.20.4's `addYearsWithSameDay`: 29 February comes back only in leap years.
fn years_same_day(cur: DateTime, n: i64) -> DateTime {
    let mut next = plus_years(cur, n);
    if next.day() != cur.day() {
        let mut guard = 0;
        while dim(next) < cur.day() && guard < 400 {
            next = plus_years(next, n);
            guard += 1;
        }
        next = with_day(next, cur.day()).unwrap_or(next);
    }
    next
}

/// 0.20.4's `addMonthsWithSameDay`: the 31st skips months that are shorter than the first one's.
fn months_same_day(cur: DateTime, original: DateTime, n: i64) -> DateTime {
    let mut next = plus_months(cur, n);
    if next.day() == cur.day() {
        return next;
    }
    let mut guard = 0;
    while dim(next) < dim(original) && guard < 400 {
        next = plus_months(next, n);
        next = with_day(next, cur.day()).unwrap_or(next);
        guard += 1;
    }
    next
}

/// 0.20.4's `addXthDayInterval`: "the third Monday", or "the last Monday".
fn xth_weekday(cur: DateTime, original: DateTime, n: i64, force_last: bool) -> DateTime {
    let day = time::iso_day(cur.date());
    let mut order = i32::from((cur.day() - 1) / 7);
    let start_of = |dt: DateTime| with_weekday(plus_months(with_day(dt, 7).unwrap_or(dt), n), day);
    let mut month = start_of(cur);
    if force_last && (order == 3 || order == 4) {
        let week_on = plus_days(original, 7);
        if original.month() != week_on.month() {
            order = -1;
        }
    }
    let wanted = if order == -1 {
        let d = i32::from(month.day());
        d + ((i32::from(dim(month)) - d) / 7) * 7
    } else {
        let mut w = i32::from(month.day()) + (order - (i32::from(month.day()) - 1) / 7) * 7;
        let mut guard = 0;
        while i32::from(dim(month)) < w && guard < 400 {
            month = start_of(month);
            w = i32::from(month.day()) + (order - (i32::from(month.day()) - 1) / 7) * 7;
            guard += 1;
        }
        w
    };
    i8::try_from(wanted)
        .ok()
        .and_then(|w| with_day(month, w))
        .unwrap_or(month)
}

/// The next start after `start` for an event repeating like `e` (0.20.4's `addIntervalTime`; `e.start_ts` is the
/// first time it happened).
pub fn next_start(start: i64, e: &Event, tz: &TimeZone) -> i64 {
    let interval = e.repeat_interval;
    if interval <= 0 {
        return i64::MAX;
    }
    let cur = local(start, tz);
    let original = local(e.start_ts, tz);
    let months = i64::from(interval / MONTH);
    let next = if interval == DAY {
        plus_days(cur, 1)
    } else if interval % YEAR == 0 {
        match e.repeat_rule {
            REPEAT_ORDER_WEEKDAY => xth_weekday(cur, original, months, false),
            REPEAT_ORDER_WEEKDAY_USE_LAST => xth_weekday(cur, original, months, true),
            _ => years_same_day(cur, i64::from(interval / YEAR)),
        }
    } else if interval % MONTH == 0 {
        match e.repeat_rule {
            REPEAT_SAME_DAY => months_same_day(cur, original, months),
            REPEAT_ORDER_WEEKDAY => xth_weekday(cur, original, months, false),
            REPEAT_ORDER_WEEKDAY_USE_LAST => xth_weekday(cur, original, months, true),
            _ => {
                let m = plus_months(cur, months);
                with_day(m, dim(m)).unwrap_or(m)
            }
        }
    } else if interval % WEEK == 0 {
        // weekly events step a day at a time: they can happen on several days of a week
        plus_days(cur, 1)
    } else {
        return start + i64::from(interval);
    };
    let ts = instant(next, tz);
    if ts <= start {
        // never step backwards (a clock change can't trap an event)
        start + i64::from(DAY)
    } else {
        ts
    }
}

/// Whether a weekly event happens on the day `start` falls on (its weekday bit is in `repeat_rule`).
pub fn on_proper_day(start: i64, e: &Event, tz: &TimeZone) -> bool {
    e.repeat_rule & day_bit(time::date_of(start, tz)) != 0
}

/// Whether `start` is in a week an "every n weeks" event happens in (0.20.4 counts weeks from Monday).
pub fn on_proper_week(start: i64, e: &Event, tz: &TimeZone) -> bool {
    if e.repeat_interval == WEEK {
        return true;
    }
    let first = time::date_of(e.start_ts, tz);
    let back = i64::from((time::iso_day(first) - 1).rem_euclid(7));
    let week_start = time::add_days(first, -back);
    let now = time::date_of(start, tz);
    let days = week_start.until(now).map(|s| s.get_days()).unwrap_or(0);
    let weeks = i64::from(days).div_euclid(7);
    let every = i64::from((e.repeat_interval / WEEK).max(1));
    weeks.rem_euclid(every) == 0
}

/// Every time `e` happens that ends at or after `from` and starts at or before `to` (seconds), leaving out its
/// exceptions. A one-off event is one time, when it's in the range.
pub fn occurrences(e: &Event, from: i64, to: i64, tz: &TimeZone) -> Vec<Occurrence> {
    let mut out = Vec::new();
    if !e.repeats() {
        if e.start_ts <= to && e.end_ts >= from {
            out.push(Occurrence {
                id: e.id,
                start: e.start_ts,
                end: e.end_ts,
            });
        }
        return out;
    }
    let length = e.end_ts - e.start_ts;
    let weekly = is_weekly(e.repeat_interval);
    let all_day = e.all_day();
    let from_code = day_code(from, tz);
    let mut start = e.start_ts;
    let push = |s: i64, out: &mut Vec<Occurrence>| {
        out.push(Occurrence {
            id: e.id,
            start: s,
            end: s + length,
        })
    };
    let mut steps = 0;
    if e.repeat_limit < 0 {
        // a number of times: each time it happens counts, in the range or not
        let mut left = -e.repeat_limit;
        while left > 0 && start <= to && steps < MAX_STEPS {
            let end = start + length;
            if weekly {
                if on_proper_day(start, e, tz) && on_proper_week(start, e, tz) {
                    if end >= from {
                        push(start, &mut out);
                    }
                    left -= 1;
                }
            } else {
                if end >= from || (all_day && from_code == day_code(end, tz)) {
                    push(start, &mut out);
                }
                left -= 1;
            }
            start = next_start(start, e, tz);
            steps += 1;
        }
    } else {
        while start <= to && (e.repeat_limit == 0 || e.repeat_limit >= start) && steps < MAX_STEPS {
            let end = start + length;
            let proper = !weekly || (on_proper_day(start, e, tz) && on_proper_week(start, e, tz));
            if end >= from && proper {
                push(start, &mut out);
            }
            if all_day {
                if weekly {
                    if end >= to && proper {
                        push(start, &mut out);
                    }
                } else if from_code == day_code(end, tz) {
                    push(start, &mut out);
                }
            }
            start = next_start(start, e, tz);
            steps += 1;
        }
    }
    out.sort();
    out.dedup();
    out.retain(|o| !e.repetition_exceptions.contains(&day_code(o.start, tz)));
    out
}

/// Every time any of `events` happens in the range, in time order.
pub fn all_in(events: &[Event], from: i64, to: i64, tz: &TimeZone) -> Vec<Occurrence> {
    let mut out: Vec<Occurrence> = events
        .iter()
        .flat_map(|e| occurrences(e, from, to, tz))
        .collect();
    out.sort_by_key(|o| (o.start, o.end, o.id));
    out
}

/// Whether this time of a task is ticked: a one-off task by its own flag; a repeating one by its day in `ticked`.
pub fn ticked(e: &Event, start: i64, ticked: &[Ticked]) -> bool {
    if !e.is_task() {
        return false;
    }
    match ticked
        .iter()
        .find(|t| t.task == e.id && t.start_ts == start)
    {
        Some(t) => t.flags & FLAG_TASK_COMPLETED != 0,
        None => !e.repeats() && e.completed(),
    }
}

/// Whether this time is over (0.20.4's `updateIsPastEvent`: an all-day event that's started counts to its last day's
/// end).
pub fn is_past(e: &Event, o: &Occurrence, now: i64, tz: &TimeZone) -> bool {
    let check = if o.start < now && e.all_day() {
        time::end_of_day(time::date_of(o.end, tz), tz)
    } else {
        o.end
    };
    check < now
}

/// The title shown for a time of an event: birthdays and anniversaries add the years ("Sam (40)") when the year is
/// known (0.20.4's rule).
pub fn title_for(e: &Event, o: &Occurrence, calendar_kind: i32, tz: &TimeZone) -> String {
    if (calendar_kind == CAL_BIRTHDAYS || calendar_kind == CAL_ANNIVERSARIES) && !e.missing_year() {
        let years = i32::from(time::date_of(o.start, tz).year())
            - i32::from(time::date_of(e.start_ts, tz).year());
        if years > 0 {
            return format!("{} ({years})", e.title);
        }
    }
    e.title.clone()
}

/// Leaves one day out of a repeating event (0.20.4's `addRepetitionException`): its code, once.
pub fn add_exception(e: &mut Event, start: i64, tz: &TimeZone) {
    let code = day_code(start, tz);
    if !e.repetition_exceptions.contains(&code) {
        e.repetition_exceptions.push(code);
    }
}

/// Ends a repeating event before the time starting at `start` ("this and the ones after" changed or deleted;
/// 0.20.4's `addEventRepeatLimit`): the day before's start (all day) or that day's 23:59:59.
pub fn end_before(e: &mut Event, start: i64, tz: &TimeZone) {
    let before = start - i64::from(e.repeat_interval.max(DAY));
    let day = time::date_of(before, tz);
    e.repeat_limit = if e.all_day() {
        time::start_of_day(day, tz)
    } else {
        time::at(day, jiff::civil::Time::constant(23, 59, 59, 0), tz)
    };
}

/// For "this and the ones after": a count limit is what's left from `start` on (0.20.4's `maybeAdjustRepeatLimitCount`).
pub fn count_left(e: &Event, start: i64, tz: &TimeZone) -> i64 {
    if e.repeat_limit >= 0 {
        return e.repeat_limit;
    }
    let before = occurrences(e, i64::MIN / 4, start - 1, tz).len() as i64;
    (e.repeat_limit + before).min(-1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{REPEAT_LAST_DAY, TYPE_TASK};
    use jiff::civil::{date, Time};

    fn tz() -> TimeZone {
        time::zone("Australia/Brisbane")
    }

    fn at(y: i16, m: i8, d: i8, h: i8) -> i64 {
        time::at(date(y, m, d), Time::constant(h, 0, 0, 0), &tz())
    }

    fn ev(start: i64, interval: i32, rule: i32, limit: i64) -> Event {
        let mut e = Event::new();
        e.id = 1;
        e.start_ts = start;
        e.end_ts = start + 3600;
        e.repeat_interval = interval;
        e.repeat_rule = rule;
        e.repeat_limit = limit;
        e
    }

    fn days(list: &[Occurrence]) -> Vec<String> {
        list.iter().map(|o| day_code(o.start, &tz())).collect()
    }

    #[test]
    fn every_day_five_times() {
        let e = ev(at(2026, 12, 14, 9), DAY, 0, -5);
        let o = occurrences(&e, at(2026, 12, 1, 0), at(2027, 1, 31, 0), &tz());
        assert_eq!(
            days(&o),
            ["20261214", "20261215", "20261216", "20261217", "20261218"]
        );
    }

    #[test]
    fn weekly_on_tuesday_and_thursday_every_two_weeks() {
        // Tuesday 15 December 2026; bits: Tuesday 2, Thursday 8
        let e = ev(at(2026, 12, 15, 16), WEEK * 2, 2 | 8, 0);
        let o = occurrences(&e, at(2026, 12, 14, 0), at(2027, 1, 10, 0), &tz());
        assert_eq!(days(&o), ["20261215", "20261217", "20261229", "20261231"]);
    }

    #[test]
    fn weekly_counted() {
        let e = ev(at(2026, 12, 15, 16), WEEK, 2 | 8, -3);
        let o = occurrences(&e, at(2026, 12, 1, 0), at(2027, 3, 1, 0), &tz());
        assert_eq!(days(&o), ["20261215", "20261217", "20261222"]);
    }

    #[test]
    fn monthly_on_the_31st_skips_short_months() {
        let e = ev(at(2027, 1, 31, 9), MONTH, REPEAT_SAME_DAY, 0);
        let o = occurrences(&e, at(2027, 1, 1, 0), at(2027, 8, 1, 0), &tz());
        assert_eq!(days(&o), ["20270131", "20270331", "20270531", "20270731"]);
    }

    #[test]
    fn monthly_on_the_last_day() {
        let e = ev(at(2027, 1, 31, 9), MONTH, REPEAT_LAST_DAY, 0);
        let o = occurrences(&e, at(2027, 1, 1, 0), at(2027, 4, 2, 0), &tz());
        assert_eq!(days(&o), ["20270131", "20270228", "20270331"]);
    }

    #[test]
    fn monthly_on_the_second_tuesday() {
        // Tuesday 8 December 2026 is the second Tuesday
        let e = ev(at(2026, 12, 8, 19), MONTH, REPEAT_ORDER_WEEKDAY, 0);
        let o = occurrences(&e, at(2026, 12, 1, 0), at(2027, 3, 31, 0), &tz());
        assert_eq!(days(&o), ["20261208", "20270112", "20270209", "20270309"]);
    }

    #[test]
    fn monthly_on_the_last_monday() {
        // Monday 28 December 2026 is the last Monday (the fourth)
        let e = ev(at(2026, 12, 28, 9), MONTH, REPEAT_ORDER_WEEKDAY_USE_LAST, 0);
        let o = occurrences(&e, at(2026, 12, 1, 0), at(2027, 3, 31, 0), &tz());
        assert_eq!(days(&o), ["20261228", "20270125", "20270222", "20270329"]);
    }

    #[test]
    fn yearly_on_29_february_only_in_leap_years() {
        let e = ev(at(2028, 2, 29, 9), YEAR, REPEAT_SAME_DAY, 0);
        let o = occurrences(&e, at(2028, 1, 1, 0), at(2036, 12, 31, 0), &tz());
        assert_eq!(days(&o), ["20280229", "20320229", "20360229"]);
    }

    #[test]
    fn until_a_date_and_exceptions() {
        let mut e = ev(at(2026, 12, 14, 9), DAY, 0, at(2026, 12, 18, 23));
        e.repetition_exceptions = vec!["20261216".into()];
        let o = occurrences(&e, at(2026, 12, 1, 0), at(2027, 1, 31, 0), &tz());
        assert_eq!(days(&o), ["20261214", "20261215", "20261217", "20261218"]);
    }

    #[test]
    fn keeps_the_local_time_over_daylight_saving() {
        let z = time::zone("Australia/Sydney");
        let start = time::at(date(2026, 10, 2), Time::constant(9, 0, 0, 0), &z);
        let e = ev(start, DAY, 0, -4);
        let o = occurrences(&e, start - 1, start + 10 * 86_400, &z);
        for x in &o {
            assert_eq!(time::zoned(x.start, &z).hour(), 9);
        }
        assert_eq!(o.len(), 4);
    }

    #[test]
    fn only_the_range_is_worked_out() {
        let e = ev(at(2000, 1, 1, 9), DAY, 0, 0);
        let o = occurrences(&e, at(2026, 12, 14, 0), at(2026, 12, 20, 23), &tz());
        assert_eq!(o.len(), 7);
    }

    #[test]
    fn this_and_the_ones_after() {
        let mut e = ev(at(2026, 12, 14, 9), DAY, 0, 0);
        end_before(&mut e, at(2026, 12, 17, 9), &tz());
        let o = occurrences(&e, at(2026, 12, 1, 0), at(2027, 1, 31, 0), &tz());
        assert_eq!(days(&o), ["20261214", "20261215", "20261216"]);
        let counted = ev(at(2026, 12, 14, 9), DAY, 0, -10);
        assert_eq!(count_left(&counted, at(2026, 12, 17, 9), &tz()), -7);
    }

    #[test]
    fn ticked_tasks_and_ages() {
        let mut t = ev(at(2026, 12, 14, 9), DAY, 0, 0);
        t.kind = TYPE_TASK;
        let list = [Ticked {
            task: 1,
            start_ts: at(2026, 12, 15, 9),
            flags: FLAG_TASK_COMPLETED,
        }];
        assert!(ticked(&t, at(2026, 12, 15, 9), &list));
        assert!(!ticked(&t, at(2026, 12, 16, 9), &list));
        let mut b = ev(at(1986, 12, 14, 0), YEAR, REPEAT_SAME_DAY, 0);
        b.title = "Sam".into();
        let o = Occurrence {
            id: 1,
            start: at(2026, 12, 14, 0),
            end: at(2026, 12, 14, 1),
        };
        assert_eq!(title_for(&b, &o, CAL_BIRTHDAYS, &tz()), "Sam (40)");
    }
}
