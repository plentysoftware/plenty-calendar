//! Contacts' birthdays and anniversaries as yearly all-day events in the local "Birthdays" and "Anniversaries"
//! calendars (0.20.4's Add contact birthdays / anniversaries). The phone reads the contacts (Plenty Core's shell); this
//! reads their dates, makes the events and leaves out ones already there.

use jiff::tz::TimeZone;

use crate::model::{
    Event, FLAG_ALL_DAY, FLAG_MISSING_YEAR, REPEAT_SAME_DAY, SOURCE_CONTACT_ANNIVERSARY,
    SOURCE_CONTACT_BIRTHDAY, YEAR,
};
use crate::time;

/// A contact's date: (year if known, month, day), from `YYYY-MM-DD`, `--MM-DD`, `YYYYMMDD` or `MM-DD`.
pub fn parse_date(s: &str) -> Option<(Option<i16>, i8, i8)> {
    let t = s.trim();
    let digits: String = t.chars().filter(|c| c.is_ascii_digit()).collect();
    let (y, m, d) = if t.starts_with("--") || digits.len() == 4 {
        (None, digits.get(0..2)?, digits.get(2..4)?)
    } else if digits.len() >= 8 {
        (
            Some(digits.get(0..4)?),
            digits.get(4..6)?,
            digits.get(6..8)?,
        )
    } else {
        return None;
    };
    let m: i8 = m.parse().ok()?;
    let d: i8 = d.parse().ok()?;
    let y: Option<i16> = match y {
        Some(y) => Some(y.parse().ok()?),
        None => None,
    };
    jiff::civil::Date::new(y.unwrap_or(2000), m, d).ok()?;
    Some((y, m, d))
}

/// The event for a contact's day: `anniversary` or a birthday, in `calendar`. None when the date can't be read.
pub fn event_for(
    name: &str,
    date: &str,
    contact: &str,
    anniversary: bool,
    calendar: i64,
    tz: &TimeZone,
) -> Option<Event> {
    let (y, m, d) = parse_date(date)?;
    // a day with no year starts in 2000 (a leap year, so 29 February is kept)
    let day = jiff::civil::Date::new(y.unwrap_or(2000), m, d).ok()?;
    let mut e = Event::new();
    e.title = name.trim().to_string();
    e.start_ts = time::start_of_day(day, tz);
    e.end_ts = time::noon(day, tz);
    e.flags = FLAG_ALL_DAY | if y.is_none() { FLAG_MISSING_YEAR } else { 0 };
    e.repeat_interval = YEAR;
    e.repeat_rule = REPEAT_SAME_DAY;
    e.calendar = calendar;
    e.source = if anniversary {
        SOURCE_CONTACT_ANNIVERSARY
    } else {
        SOURCE_CONTACT_BIRTHDAY
    }
    .into();
    e.import_id = format!(
        "{}-{contact}",
        if anniversary {
            "anniversary"
        } else {
            "birthday"
        }
    );
    Some(e)
}

/// Whether an event for this contact's day is already among `existing` (same import id, or same title and day).
pub fn already_there(e: &Event, existing: &[Event]) -> bool {
    existing.iter().any(|x| {
        (!e.import_id.is_empty() && x.import_id == e.import_id)
            || (x.title == e.title && x.start_ts == e.start_ts && x.source == e.source)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates() {
        assert_eq!(parse_date("1986-12-14"), Some((Some(1986), 12, 14)));
        assert_eq!(parse_date("--02-29"), Some((None, 2, 29)));
        assert_eq!(parse_date("19861214"), Some((Some(1986), 12, 14)));
        assert_eq!(parse_date("12-14"), Some((None, 12, 14)));
        assert_eq!(parse_date("nonsense"), None);
        assert_eq!(parse_date("1986-13-40"), None);
    }

    #[test]
    fn events() {
        let tz = time::zone("Australia/Brisbane");
        let e = event_for("Sam", "--12-14", "42", false, 5, &tz).unwrap();
        assert!(e.missing_year() && e.all_day());
        assert_eq!(time::day_code(e.start_ts, &tz), "20001214");
        assert!(already_there(&e, std::slice::from_ref(&e)));
    }
}
