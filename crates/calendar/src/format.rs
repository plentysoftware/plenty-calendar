//! Dates, times, reminders and repeats in words, the Standard's way (handover §4 #1, #4, #22): "Monday 14 December
//! 2026" (shortened to "Mon 14 Dec 2026", never cut off), "4:00 pm" or "16:00", "8 am" in the week's hour column,
//! "10 minutes before", "Every week on Tuesday", "Doesn't repeat".

use jiff::civil::{Date, Time};

use crate::model::{
    Event, DAY, MONTH, REPEAT_LAST_DAY, REPEAT_ORDER_WEEKDAY, REPEAT_ORDER_WEEKDAY_USE_LAST, WEEK,
    YEAR,
};
use crate::repeat::{is_monthly, is_weekly, is_yearly};
use crate::time;
use crate::words::{count, fill, w};

/// Every word key used here.
pub const KEYS: [&str; 22] = [
    "fm_today",
    "fm_tomorrow",
    "fm_yesterday",
    "fm_all_day",
    "fm_no_repeat",
    "fm_every_day",
    "fm_every_days#other",
    "fm_every_week_on",
    "fm_every_weeks_on#other",
    "fm_every_month",
    "fm_every_months#other",
    "fm_every_year",
    "fm_every_years#other",
    "fm_on_day",
    "fm_on_last_day",
    "fm_on_weekday",
    "fm_times#other",
    "fm_until",
    "fm_at_start",
    "fm_minutes_before#other",
    "fm_hours_before#other",
    "fm_days_before#other",
];

/// Weekday names, Monday first.
pub const DAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

/// Month names.
pub const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// A weekday's name from Monday 1 .. Sunday 7.
pub fn day_name(iso: i32) -> &'static str {
    DAYS.get((iso.clamp(1, 7) - 1) as usize)
        .copied()
        .unwrap_or("Monday")
}

/// A month's name from 1 .. 12.
pub fn month_name(m: i8) -> &'static str {
    MONTHS
        .get((i32::from(m).clamp(1, 12) - 1) as usize)
        .copied()
        .unwrap_or("January")
}

fn short(s: &str) -> &str {
    s.get(..3).unwrap_or(s)
}

/// The main views' title: "Monday 14 December 2026".
pub fn title(d: Date) -> String {
    format!(
        "{} {} {} {}",
        day_name(time::iso_day(d)),
        d.day(),
        month_name(d.month()),
        d.year()
    )
}

/// The title shortened when it doesn't fit: "Mon 14 Dec 2026".
pub fn title_short(d: Date) -> String {
    format!(
        "{} {} {} {}",
        short(day_name(time::iso_day(d))),
        d.day(),
        short(month_name(d.month())),
        d.year()
    )
}

/// "Wednesday 9 December" (with the year when it isn't `this_year`).
pub fn day_long(d: Date, this_year: i16) -> String {
    let base = format!(
        "{} {} {}",
        day_name(time::iso_day(d)),
        d.day(),
        month_name(d.month())
    );
    if d.year() == this_year {
        base
    } else {
        format!("{base} {}", d.year())
    }
}

/// A run of days as a title: "14 – 20 December", "28 December – 3 January", and with years when they differ from
/// `this_year` ("28 December 2026 – 3 January 2027"). Short enough to leave room for the arrows beside it.
pub fn range_title(first: Date, last: Date, this_year: i16) -> String {
    let year = |d: Date| {
        if d.year() == this_year && first.year() == last.year() {
            String::new()
        } else {
            format!(" {}", d.year())
        }
    };
    if first.year() == last.year() && first.month() == last.month() {
        format!(
            "{} – {} {}{}",
            first.day(),
            last.day(),
            month_name(last.month()),
            year(last)
        )
    } else {
        format!(
            "{} {}{} – {} {}{}",
            first.day(),
            month_name(first.month()),
            if first.year() == last.year() {
                String::new()
            } else {
                year(first)
            },
            last.day(),
            month_name(last.month()),
            year(last)
        )
    }
}

/// "December" (with the year when it isn't `this_year`).
pub fn month_title(year: i16, month: i8, this_year: i16) -> String {
    if year == this_year {
        month_name(month).to_string()
    } else {
        format!("{} {year}", month_name(month))
    }
}

/// A day's small grey label in lists: "Today · Monday 14 December", "Tomorrow · Tuesday 15 December", or just the day.
pub fn day_label(d: Date, today: Date) -> String {
    let long = day_long(d, today.year());
    let rel = if d == today {
        Some(w("fm_today"))
    } else if Some(d) == today.tomorrow().ok() {
        Some(w("fm_tomorrow"))
    } else if Some(d) == today.yesterday().ok() {
        Some(w("fm_yesterday"))
    } else {
        None
    };
    match rel {
        Some(r) => format!("{r} · {long}"),
        None => long,
    }
}

/// A time on the clock: "4:00 pm" (12-hour) or "16:00".
pub fn time_of(t: Time, h24: bool) -> String {
    if h24 {
        format!("{:02}:{:02}", t.hour(), t.minute())
    } else {
        let h = t.hour();
        let h12 = if h % 12 == 0 { 12 } else { h % 12 };
        format!(
            "{h12}:{:02} {}",
            t.minute(),
            if h < 12 { "am" } else { "pm" }
        )
    }
}

/// An hour in the week's hour column: "8 am", "12 pm" or "08:00".
pub fn hour_label(h: i8, h24: bool) -> String {
    if h24 {
        format!("{h:02}:00")
    } else {
        let h12 = if h % 12 == 0 { 12 } else { h % 12 };
        format!("{h12} {}", if h < 12 { "am" } else { "pm" })
    }
}

/// When an event happens, in words: "All day", "4:00 – 5:00 pm", or across days with the dates.
pub fn when(
    e: &Event,
    start: i64,
    end: i64,
    h24: bool,
    tz: &jiff::tz::TimeZone,
    this_year: i16,
) -> String {
    let s = time::zoned(start, tz);
    let f = time::zoned(end, tz);
    if e.all_day() {
        if s.date() == f.date() {
            return w("fm_all_day");
        }
        return format!(
            "{} – {}",
            day_long(s.date(), this_year),
            day_long(f.date(), this_year)
        );
    }
    if e.is_task() || start == end {
        return time_of(s.time(), h24);
    }
    if s.date() == f.date() {
        if !h24 && (s.hour() < 12) == (f.hour() < 12) {
            let a = time_of(s.time(), false);
            let a = a
                .trim_end_matches(" am")
                .trim_end_matches(" pm")
                .to_string();
            return format!("{a} – {}", time_of(f.time(), false));
        }
        return format!("{} – {}", time_of(s.time(), h24), time_of(f.time(), h24));
    }
    format!(
        "{}, {} – {}, {}",
        day_long(s.date(), this_year),
        time_of(s.time(), h24),
        day_long(f.date(), this_year),
        time_of(f.time(), h24)
    )
}

/// A reminder in words: "10 minutes before", "1 hour before", "At the start".
pub fn reminder(minutes: i32) -> String {
    let m = i64::from(minutes);
    if m == 0 {
        w("fm_at_start")
    } else if m % 1440 == 0 {
        count("fm_days_before", m / 1440)
    } else if m % 60 == 0 {
        count("fm_hours_before", m / 60)
    } else {
        count("fm_minutes_before", m)
    }
}

/// A length of time in words ("1 hour", "30 minutes", "1 day").
pub fn duration(minutes: i64) -> String {
    if minutes > 0 && minutes % 1440 == 0 {
        count("fm_days", minutes / 1440)
    } else if minutes > 0 && minutes % 60 == 0 {
        count("fm_hours", minutes / 60)
    } else {
        count("fm_minutes", minutes)
    }
}

fn weekdays(rule: i32) -> String {
    let names: Vec<&str> = (1..=7)
        .filter(|i| rule & (1 << (i - 1)) != 0)
        .map(day_name)
        .collect();
    match names.len() {
        0 => String::new(),
        1 => names.first().copied().unwrap_or("").to_string(),
        n => {
            let head = names.get(..n - 1).unwrap_or(&[]).join(", ");
            format!("{head} and {}", names.last().copied().unwrap_or(""))
        }
    }
}

/// How an event repeats, in words ("Every week on Tuesday", "Every month on the second Tuesday", "Doesn't repeat"),
/// with how long ("6 times", "until 1 March 2027").
pub fn repeat(e: &Event, tz: &jiff::tz::TimeZone) -> String {
    let i = e.repeat_interval;
    if i == 0 {
        return w("fm_no_repeat");
    }
    let start = time::date_of(e.start_ts, tz);
    let base = if is_yearly(i) {
        let n = i64::from(i / YEAR);
        let every = if n == 1 {
            w("fm_every_year")
        } else {
            count("fm_every_years", n)
        };
        format!("{every}{}", on_which(e, start))
    } else if is_monthly(i) {
        let n = i64::from(i / MONTH);
        let every = if n == 1 {
            w("fm_every_month")
        } else {
            count("fm_every_months", n)
        };
        format!("{every}{}", on_which(e, start))
    } else if is_weekly(i) {
        let n = i64::from(i / WEEK);
        if n == 1 {
            fill("fm_every_week_on", &[&weekdays(e.repeat_rule)])
        } else {
            crate::words::fill_text(
                &w("fm_every_weeks_on#other"),
                &[&n.to_string(), &weekdays(e.repeat_rule)],
            )
        }
    } else {
        let n = i64::from(i / DAY).max(1);
        if n == 1 {
            w("fm_every_day")
        } else {
            count("fm_every_days", n)
        }
    };
    if e.repeat_limit < 0 {
        format!("{base}, {}", count("fm_times", -e.repeat_limit))
    } else if e.repeat_limit > 0 {
        let d = time::date_of(e.repeat_limit, tz);
        format!(
            "{base}, {}",
            fill(
                "fm_until",
                &[&format!(
                    "{} {} {}",
                    d.day(),
                    month_name(d.month()),
                    d.year()
                )]
            )
        )
    } else {
        base
    }
}

fn ordinal(n: i8) -> &'static str {
    match n {
        1 => "first",
        2 => "second",
        3 => "third",
        4 => "fourth",
        _ => "fifth",
    }
}

fn on_which(e: &Event, start: Date) -> String {
    let yearly = is_yearly(e.repeat_interval);
    let in_month = if yearly {
        format!(" of {}", month_name(start.month()))
    } else {
        String::new()
    };
    match e.repeat_rule {
        REPEAT_LAST_DAY => format!(" {}{in_month}", w("fm_on_last_day")),
        REPEAT_ORDER_WEEKDAY | REPEAT_ORDER_WEEKDAY_USE_LAST => {
            let last = e.repeat_rule == REPEAT_ORDER_WEEKDAY_USE_LAST
                && time::add_days(start, 7).month() != start.month();
            let which = if last {
                "last"
            } else {
                ordinal((start.day() - 1) / 7 + 1)
            };
            format!(
                " {}{in_month}",
                fill("fm_on_weekday", &[which, day_name(time::iso_day(start))])
            )
        }
        _ => {
            if yearly {
                format!(
                    " {}",
                    fill(
                        "fm_on_day",
                        &[&format!("{} {}", start.day(), month_name(start.month()))]
                    )
                )
            } else {
                format!(" {}", fill("fm_on_day", &[&format!("the {}", start.day())]))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    #[test]
    fn titles() {
        assert_eq!(title(date(2026, 12, 14)), "Monday 14 December 2026");
        assert_eq!(title_short(date(2026, 12, 14)), "Mon 14 Dec 2026");
        assert_eq!(
            day_label(date(2026, 12, 15), date(2026, 12, 14)),
            "Tomorrow · Tuesday 15 December"
        );
        assert_eq!(day_long(date(2027, 1, 2), 2026), "Saturday 2 January 2027");
    }

    #[test]
    fn a_run_of_days_is_a_short_title() {
        assert_eq!(
            range_title(date(2026, 12, 14), date(2026, 12, 20), 2026),
            "14 – 20 December"
        );
        assert_eq!(
            range_title(date(2026, 11, 30), date(2026, 12, 6), 2026),
            "30 November – 6 December"
        );
        assert_eq!(
            range_title(date(2026, 12, 28), date(2027, 1, 3), 2026),
            "28 December 2026 – 3 January 2027"
        );
        assert_eq!(
            range_title(date(2027, 3, 1), date(2027, 3, 7), 2026),
            "1 – 7 March 2027"
        );
    }

    #[test]
    fn times() {
        assert_eq!(time_of(Time::constant(16, 0, 0, 0), false), "4:00 pm");
        assert_eq!(time_of(Time::constant(0, 5, 0, 0), false), "12:05 am");
        assert_eq!(time_of(Time::constant(16, 0, 0, 0), true), "16:00");
        assert_eq!(hour_label(8, false), "8 am");
        assert_eq!(hour_label(12, false), "12 pm");
        assert_eq!(reminder(10), "10 minutes before");
        assert_eq!(reminder(60), "1 hour before");
        assert_eq!(reminder(0), "At the start");
    }

    #[test]
    fn repeats() {
        let tz = time::zone("Australia/Brisbane");
        let mut e = Event::new();
        e.start_ts = 1_797_291_000; // Tuesday 15 December 2026
        assert_eq!(repeat(&e, &tz), "Doesn't repeat");
        e.repeat_interval = WEEK;
        e.repeat_rule = 2;
        assert_eq!(repeat(&e, &tz), "Every week on Tuesday");
        e.repeat_rule = 2 | 8;
        e.repeat_limit = -6;
        assert_eq!(
            repeat(&e, &tz),
            "Every week on Tuesday and Thursday, 6 times"
        );
        e.repeat_interval = MONTH;
        e.repeat_rule = REPEAT_ORDER_WEEKDAY;
        e.repeat_limit = 0;
        assert_eq!(repeat(&e, &tz), "Every month on the third Tuesday");
    }
}
