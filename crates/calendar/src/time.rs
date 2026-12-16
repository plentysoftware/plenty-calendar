//! Days and times on the phone's clock. 0.20.4 keeps moments as seconds since 1970 and days as codes (`YYYYMMDD`),
//! both read in the phone's time zone (Joda's default zone); this does the same with jiff.
//!
//! ```
//! use calendar::time::{day_code, zone};
//! let z = zone("Australia/Brisbane");
//! // 9:30 am on Monday 14 December 2026 in Brisbane
//! assert_eq!(day_code(1_797_204_600, &z), "20261214");
//! ```

use jiff::civil::{Date, DateTime, Time, Weekday};
use jiff::tz::TimeZone;
use jiff::{Timestamp, Zoned};

/// Seconds in a day.
pub const DAY_SECS: i64 = 86_400;

/// The time zone with this IANA name, or UTC when the name isn't known.
pub fn zone(name: &str) -> TimeZone {
    if name.trim().is_empty() {
        return TimeZone::UTC;
    }
    TimeZone::get(name.trim()).unwrap_or(TimeZone::UTC)
}

/// Whether jiff knows this zone name (an event's own zone that isn't known falls back to the phone's).
pub fn known_zone(name: &str) -> bool {
    !name.trim().is_empty() && TimeZone::get(name.trim()).is_ok()
}

/// Every time zone jiff's bundled database knows (the full IANA list), sorted, for the event form's time zone list.
/// Old names kept only for links ("US/Eastern", "Etc/GMT+3") are left out; "UTC" stays.
pub fn all_zones() -> Vec<String> {
    let mut out: Vec<String> = jiff::tz::db()
        .available()
        .map(|n| n.as_str().to_string())
        .filter(|n| {
            n == "UTC"
                || (n.contains('/')
                    && !n.starts_with("Etc/")
                    && !n.starts_with("US/")
                    && !n.starts_with("SystemV/"))
        })
        .collect();
    out.sort();
    out.dedup();
    out
}

/// A zone as the list shows it: "Australia/Brisbane" as "Brisbane (Australia)".
///
/// ```
/// assert_eq!(calendar::time::zone_label("America/Argentina/Buenos_Aires"), "Buenos Aires (America, Argentina)");
/// assert_eq!(calendar::time::zone_label("UTC"), "UTC");
/// ```
pub fn zone_label(name: &str) -> String {
    let parts: Vec<&str> = name.split('/').collect();
    match parts.split_last() {
        Some((city, rest)) if !rest.is_empty() => {
            format!(
                "{} ({})",
                city.replace('_', " "),
                rest.join(", ").replace('_', " ")
            )
        }
        _ => name.replace('_', " "),
    }
}

/// A moment (seconds) on the clock in `tz`.
pub fn zoned(ts: i64, tz: &TimeZone) -> Zoned {
    Timestamp::from_second(ts)
        .unwrap_or(Timestamp::UNIX_EPOCH)
        .to_zoned(tz.clone())
}

/// The day a moment falls on in `tz`.
pub fn date_of(ts: i64, tz: &TimeZone) -> Date {
    zoned(ts, tz).date()
}

/// A day as 0.20.4 codes it: `YYYYMMDD`.
pub fn code(d: Date) -> String {
    format!("{:04}{:02}{:02}", d.year(), d.month(), d.day())
}

/// The day code of a moment in `tz`.
pub fn day_code(ts: i64, tz: &TimeZone) -> String {
    code(date_of(ts, tz))
}

/// A day from its code (`YYYYMMDD`), or None.
pub fn from_code(c: &str) -> Option<Date> {
    if c.len() != 8 || !c.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let y: i16 = c.get(0..4)?.parse().ok()?;
    let m: i8 = c.get(4..6)?.parse().ok()?;
    let d: i8 = c.get(6..8)?.parse().ok()?;
    Date::new(y, m, d).ok()
}

/// The moment (seconds) a day and time happen in `tz` (the earlier one when the clock goes back, the later when it
/// jumps forward, as Joda does).
pub fn at(d: Date, t: Time, tz: &TimeZone) -> i64 {
    DateTime::from_parts(d, t)
        .to_zoned(tz.clone())
        .map(|z| z.timestamp().as_second())
        .unwrap_or(0)
}

/// Midnight at the start of a day in `tz`, in seconds.
pub fn start_of_day(d: Date, tz: &TimeZone) -> i64 {
    tz.to_zoned(DateTime::from_parts(d, Time::midnight()))
        .ok()
        .and_then(|z| z.start_of_day().ok())
        .map(|z| z.timestamp().as_second())
        .unwrap_or(0)
}

/// The last minute of a day in `tz` (0.20.4's `getDayEndTS`: the next midnight less a minute).
pub fn end_of_day(d: Date, tz: &TimeZone) -> i64 {
    d.tomorrow()
        .map(|n| start_of_day(n, tz) - 60)
        .unwrap_or_else(|_| start_of_day(d, tz) + DAY_SECS - 60)
}

/// Noon on a day in `tz` (where 0.20.4 puts an all-day event's end).
pub fn noon(d: Date, tz: &TimeZone) -> i64 {
    at(d, Time::constant(12, 0, 0, 0), tz)
}

/// Monday 1 .. Sunday 7 (Joda's numbers, as 0.20.4's weekly bits use).
pub fn iso_day(d: Date) -> i32 {
    i32::from(d.weekday().to_monday_one_offset())
}

/// Sunday 1 .. Saturday 7 (Android's and Plenty Core's `Region::first_day` numbers).
pub fn android_day(d: Date) -> i32 {
    i32::from(d.weekday().to_sunday_one_offset())
}

/// The first day of the week holding `d`, when weeks start on `first` (Sunday 1 .. Saturday 7).
pub fn week_start(d: Date, first: i32) -> Date {
    let back = (android_day(d) - first).rem_euclid(7);
    add_days(d, -i64::from(back))
}

/// `d` moved by some days.
pub fn add_days(d: Date, n: i64) -> Date {
    d.checked_add(jiff::Span::new().days(n)).unwrap_or(d)
}

/// The days in a month.
pub fn days_in_month(year: i16, month: i8) -> i8 {
    Date::new(year, month, 1)
        .map(|d| d.days_in_month())
        .unwrap_or(30)
}

/// A weekday from Monday 1 .. Sunday 7.
pub fn weekday_iso(n: i32) -> Weekday {
    Weekday::from_monday_one_offset(n.clamp(1, 7) as i8).unwrap_or(Weekday::Monday)
}

/// The ISO week number of a day (for Month's week numbers).
pub fn week_number(d: Date) -> i8 {
    d.iso_week_date().week()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_both_ways() {
        let d = Date::new(2026, 12, 14).unwrap();
        assert_eq!(code(d), "20261214");
        assert_eq!(from_code("20261214"), Some(d));
        assert_eq!(from_code("2026121"), None);
        assert_eq!(from_code("20261332"), None);
    }

    #[test]
    fn the_full_zone_list() {
        let z = all_zones();
        assert!(z.len() > 300, "{}", z.len());
        for n in [
            "Australia/Brisbane",
            "Pacific/Chatham",
            "Asia/Kolkata",
            "UTC",
        ] {
            assert!(z.iter().any(|x| x == n), "{n}");
            assert!(known_zone(n));
        }
        assert!(!z.iter().any(|x| x.starts_with("Etc/")));
    }

    #[test]
    fn days_of_the_week() {
        let d = Date::new(2026, 12, 14).unwrap(); // a Monday
        assert_eq!(iso_day(d), 1);
        assert_eq!(android_day(d), 2);
        assert_eq!(week_start(Date::new(2026, 12, 17).unwrap(), 2), d);
        assert_eq!(
            week_start(Date::new(2026, 12, 17).unwrap(), 1),
            Date::new(2026, 12, 13).unwrap()
        );
    }

    #[test]
    fn midnight_and_the_day_end() {
        let z = zone("Australia/Brisbane");
        let d = Date::new(2026, 12, 14).unwrap();
        let s = start_of_day(d, &z);
        assert_eq!(day_code(s, &z), "20261214");
        assert_eq!(end_of_day(d, &z) - s, DAY_SECS - 60);
        assert_eq!(noon(d, &z) - s, 12 * 3600);
    }

    #[test]
    fn a_day_with_the_clock_going_forward() {
        // Sydney's clocks go forward on 4 October 2026
        let z = zone("Australia/Sydney");
        let d = Date::new(2026, 10, 4).unwrap();
        let next = add_days(d, 1);
        assert_eq!(
            start_of_day(next, &z) - start_of_day(d, &z),
            DAY_SECS - 3600
        );
    }
}
