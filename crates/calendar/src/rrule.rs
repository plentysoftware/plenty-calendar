//! An RFC 5545 repeat rule to 0.20.4's repeat fields and back (0.20.4's `Parser`, the same choices: a daily rule on
//! weekdays is weekly; "every 14 days" is every two weeks on that weekday; a rule it can't hold keeps what it can).
//!
//! ```
//! use calendar::rrule::{to_rule, Repeat};
//! use calendar::model::{Event, WEEK};
//! let tz = calendar::time::zone("Australia/Brisbane");
//! let mut e = Event::new();
//! e.start_ts = 1_797_204_600; // Monday 14 December 2026
//! e.repeat_interval = WEEK;
//! e.repeat_rule = 1 | 4; // Monday and Wednesday
//! e.repeat_limit = -6;
//! assert_eq!(to_rule(&e, &tz), "FREQ=WEEKLY;INTERVAL=1;COUNT=6;BYDAY=MO,WE");
//! let back = Repeat::parse("FREQ=WEEKLY;INTERVAL=1;COUNT=6;BYDAY=MO,WE", e.start_ts, &tz);
//! assert_eq!((back.interval, back.rule, back.limit), (WEEK, 5, -6));
//! ```

use jiff::civil::{Date, DateTime, Time};
use jiff::tz::TimeZone;

use crate::model::{
    Event, DAY, MONTH, REPEAT_LAST_DAY, REPEAT_ORDER_WEEKDAY, REPEAT_ORDER_WEEKDAY_USE_LAST,
    REPEAT_SAME_DAY, WEEK, YEAR,
};
use crate::repeat::{day_bit, is_monthly, is_weekly, is_yearly};
use crate::time;

const DAYS: [&str; 7] = ["MO", "TU", "WE", "TH", "FR", "SA", "SU"];

/// 0.20.4's three repeat fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Repeat {
    /// `repeat_interval`.
    pub interval: i32,
    /// `repeat_rule`.
    pub rule: i32,
    /// `repeat_limit`.
    pub limit: i64,
}

impl Repeat {
    /// Reads `FREQ=…;…` (with or without `RRULE:`) for an event starting at `start` (0.20.4's `parseRepeatInterval`).
    pub fn parse(rule: &str, start: i64, tz: &TimeZone) -> Repeat {
        let full = rule.trim().trim_start_matches("RRULE:");
        let mut r = Repeat::default();
        let first = time::date_of(start, tz);
        let value_of = |key: &str| {
            full.split(';')
                .filter_map(|p| p.split_once('='))
                .find(|(k, _)| k.eq_ignore_ascii_case(key))
                .map(|(_, v)| v.to_string())
        };
        for part in full.split(';').filter(|p| !p.is_empty()) {
            let Some((key, value)) = part.split_once('=') else {
                continue;
            };
            let key = key.to_ascii_uppercase();
            let value = value.trim();
            match key.as_str() {
                "FREQ" => {
                    r.interval = match value.to_ascii_uppercase().as_str() {
                        "DAILY" => DAY,
                        "WEEKLY" => WEEK,
                        "MONTHLY" => MONTH,
                        "YEARLY" => YEAR,
                        _ => 0,
                    };
                    match r.interval {
                        WEEK => r.rule = day_bit(first),
                        MONTH | YEAR => r.rule = REPEAT_SAME_DAY,
                        DAY => {
                            if let Some(n) = value_of("INTERVAL") {
                                if n.bytes().all(|b| b.is_ascii_digit())
                                    && n.parse::<i32>().map(|n| n % 7 == 0).unwrap_or(false)
                                {
                                    r.rule = day_bit(first);
                                } else if value_of("BYDAY").is_some() {
                                    r.interval = WEEK;
                                }
                            } else if value_of("BYDAY").is_some() {
                                r.interval = WEEK;
                            }
                        }
                        _ => {}
                    }
                }
                "COUNT" => r.limit = -value.parse::<i64>().unwrap_or(0).abs(),
                "UNTIL" => r.limit = parse_moment(value, tz).unwrap_or(0),
                "INTERVAL" => {
                    let n = value.parse::<i32>().unwrap_or(1).clamp(1, 1000);
                    r.interval = r.interval.saturating_mul(n);
                }
                "BYDAY" => {
                    if is_weekly(r.interval) {
                        r.rule = weekday_bits(value);
                    } else if is_monthly(r.interval) || is_yearly(r.interval) {
                        r.rule = if value.starts_with("-1") {
                            REPEAT_ORDER_WEEKDAY_USE_LAST
                        } else {
                            REPEAT_ORDER_WEEKDAY
                        };
                    }
                }
                "BYMONTHDAY" if value.split(',').any(|v| v.trim() == "-1") => {
                    r.rule = REPEAT_LAST_DAY;
                }
                _ => {}
            }
        }
        // a daily rule that turned weekly on weekdays without BYDAY being read yet
        if is_weekly(r.interval) && r.rule == 0 {
            r.rule = value_of("BYDAY")
                .map(|v| weekday_bits(&v))
                .filter(|b| *b != 0)
                .unwrap_or_else(|| day_bit(first));
        }
        r
    }
}

fn weekday_bits(value: &str) -> i32 {
    let mut bits = 0;
    for (i, d) in DAYS.iter().enumerate() {
        if value.to_ascii_uppercase().contains(d) {
            bits |= 1 << i;
        }
    }
    bits
}

/// A moment written in a file: `20261214T093000Z` (UTC), `20261214T093000` (in `tz`), or a date (midnight in `tz`).
/// Seconds, or None.
pub fn parse_moment(value: &str, tz: &TimeZone) -> Option<i64> {
    let utc = value.trim().ends_with('Z') || value.trim().ends_with('z');
    let digits: String = value.chars().filter(|c| c.is_ascii_digit()).collect();
    let date = time::from_code(digits.get(0..8)?)?;
    if digits.len() >= 14 {
        let h: i8 = digits.get(8..10)?.parse().ok()?;
        let m: i8 = digits.get(10..12)?.parse().ok()?;
        let s: i8 = digits.get(12..14)?.parse().ok()?;
        let t = Time::new(h, m, s.min(59), 0).ok()?;
        let zone = if utc { TimeZone::UTC } else { tz.clone() };
        DateTime::from_parts(date, t)
            .to_zoned(zone)
            .ok()
            .map(|z| z.timestamp().as_second())
    } else {
        Some(time::start_of_day(date, tz))
    }
}

/// 0.20.4's repeat fields as a rule (`getRepeatCode`), or "" when it doesn't repeat.
pub fn to_rule(e: &Event, tz: &TimeZone) -> String {
    let interval = e.repeat_interval;
    if interval == 0 {
        return String::new();
    }
    let (freq, n) = if interval % YEAR == 0 {
        ("YEARLY", interval / YEAR)
    } else if interval % MONTH == 0 {
        ("MONTHLY", interval / MONTH)
    } else if interval % WEEK == 0 {
        ("WEEKLY", interval / WEEK)
    } else {
        ("DAILY", interval / DAY)
    };
    let mut out = format!("FREQ={freq};INTERVAL={n}");
    if e.repeat_limit < 0 {
        out.push_str(&format!(";COUNT={}", -e.repeat_limit));
    } else if e.repeat_limit > 0 {
        if e.all_day() {
            out.push_str(&format!(";UNTIL={}", time::day_code(e.repeat_limit, tz)));
        } else {
            let z = time::zoned(e.repeat_limit, &TimeZone::UTC);
            out.push_str(&format!(
                ";UNTIL={}T{:02}{:02}{:02}Z",
                time::code(z.date()),
                z.hour(),
                z.minute(),
                z.second()
            ));
        }
    }
    let start: Date = time::date_of(e.start_ts, tz);
    if is_yearly(interval) {
        out.push_str(&format!(";BYMONTH={}", start.month()));
    }
    if is_weekly(interval) {
        let days: Vec<&str> = DAYS
            .iter()
            .enumerate()
            .filter(|(i, _)| e.repeat_rule & (1 << i) != 0)
            .map(|(_, d)| *d)
            .collect();
        out.push_str(&format!(";BYDAY={}", days.join(",")));
    } else if is_monthly(interval) || is_yearly(interval) {
        match e.repeat_rule {
            REPEAT_LAST_DAY => out.push_str(";BYMONTHDAY=-1"),
            REPEAT_ORDER_WEEKDAY_USE_LAST | REPEAT_ORDER_WEEKDAY => {
                let last = time::add_days(start, 7).month() != start.month();
                let order = if last {
                    "-1".to_string()
                } else {
                    ((start.day() - 1) / 7 + 1).to_string()
                };
                let day = DAYS
                    .get((time::iso_day(start) - 1) as usize)
                    .copied()
                    .unwrap_or("MO");
                out.push_str(&format!(";BYDAY={order}{day}"));
            }
            _ => {}
        }
    }
    out
}

/// A duration (`P0DT1H5M0S`, `-PT10M`, `P1W`) in seconds, with its sign (0.20.4 ignored the sign; the caller reads
/// it).
pub fn duration_secs(d: &str) -> i64 {
    let mut total = 0i64;
    let mut num = String::new();
    let mut in_time = false;
    for c in d.chars() {
        match c {
            '0'..='9' => num.push(c),
            'T' | 't' => in_time = true,
            'W' | 'w' | 'D' | 'd' | 'H' | 'h' | 'M' | 'm' | 'S' | 's' => {
                let n: i64 = num.parse().unwrap_or(0);
                num.clear();
                total += n * match c.to_ascii_uppercase() {
                    'W' => 604_800,
                    'D' => 86_400,
                    'H' => 3_600,
                    'M' if in_time => 60,
                    'M' => 2_592_000,
                    _ => 1,
                };
            }
            _ => {}
        }
    }
    total
}

/// Minutes as 0.20.4 wrote a duration (`getDurationCode`): `P0DT1H5M0S`.
pub fn duration_code(minutes: i64) -> String {
    let mut rem = minutes.abs();
    let days = rem / 1440;
    rem -= days * 1440;
    let hours = rem / 60;
    rem -= hours * 60;
    format!("P{days}DT{hours}H{rem}M0S")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tz() -> TimeZone {
        time::zone("Australia/Brisbane")
    }

    const MON: i64 = 1_797_204_600; // Monday 14 December 2026, 9:30 am

    #[test]
    fn reads_what_other_apps_write() {
        let r = Repeat::parse("RRULE:FREQ=DAILY;BYDAY=MO,TU,WE,TH,FR", MON, &tz());
        assert_eq!((r.interval, r.rule), (WEEK, 31));
        let r = Repeat::parse("FREQ=DAILY;INTERVAL=14", MON, &tz());
        assert_eq!((r.interval, r.rule), (DAY * 14, 1));
        let r = Repeat::parse("FREQ=MONTHLY;BYDAY=-1SU", MON, &tz());
        assert_eq!(r.rule, REPEAT_ORDER_WEEKDAY_USE_LAST);
        let r = Repeat::parse("FREQ=MONTHLY;BYMONTHDAY=-1", MON, &tz());
        assert_eq!(r.rule, REPEAT_LAST_DAY);
        let r = Repeat::parse("FREQ=YEARLY;UNTIL=20301214T000000Z", MON, &tz());
        assert_eq!(r.interval, YEAR);
        assert!(r.limit > MON);
        let r = Repeat::parse("FREQ=WEEKLY;INTERVAL=2", MON, &tz());
        assert_eq!((r.interval, r.rule), (WEEK * 2, 1));
    }

    #[test]
    fn writes_what_0_20_4_wrote() {
        let mut e = Event::new();
        e.start_ts = MON;
        e.repeat_interval = MONTH;
        e.repeat_rule = REPEAT_ORDER_WEEKDAY;
        assert_eq!(to_rule(&e, &tz()), "FREQ=MONTHLY;INTERVAL=1;BYDAY=2MO");
        e.repeat_interval = YEAR;
        e.repeat_rule = REPEAT_SAME_DAY;
        assert_eq!(to_rule(&e, &tz()), "FREQ=YEARLY;INTERVAL=1;BYMONTH=12");
        e.repeat_interval = DAY * 3;
        e.repeat_limit = MON + 86_400 * 30;
        assert!(to_rule(&e, &tz()).starts_with("FREQ=DAILY;INTERVAL=3;UNTIL=20270112T"));
    }

    #[test]
    fn round_trips_every_form_choice() {
        for (interval, rule) in [
            (DAY, 0),
            (DAY * 2, 0),
            (WEEK, 1 | 4 | 16),
            (WEEK * 3, 64),
            (MONTH, REPEAT_SAME_DAY),
            (MONTH * 2, REPEAT_LAST_DAY),
            (MONTH, REPEAT_ORDER_WEEKDAY),
            (YEAR, REPEAT_SAME_DAY),
            (YEAR, REPEAT_ORDER_WEEKDAY),
        ] {
            let mut e = Event::new();
            e.start_ts = MON;
            e.repeat_interval = interval;
            e.repeat_rule = rule;
            e.repeat_limit = -4;
            let back = Repeat::parse(&to_rule(&e, &tz()), MON, &tz());
            assert_eq!((back.interval, back.rule, back.limit), (interval, rule, -4));
        }
    }

    #[test]
    fn durations() {
        assert_eq!(duration_secs("P0DT1H5M0S"), 3900);
        assert_eq!(duration_secs("-PT10M"), 600);
        assert_eq!(duration_secs("P1W"), 604_800);
        assert_eq!(duration_code(65), "P0DT1H5M0S");
        assert_eq!(duration_code(1500), "P1DT1H0M0S");
    }
}
