//! Public holidays worked out on the phone (handover §2 and §11): every country `holidays-rs` has (rules, not
//! tables, so every year is right), and Australia's states and territories from our own rules, with the extra day
//! when a holiday falls on a weekend. Queensland's are checked against the Queensland Government's list for 2026 and
//! 2027 (the Royal Queensland Show in Brisbane, the King's Birthday in October, the extra day for Boxing Day in
//! 2026). "Other days" (Mother's Day, Father's Day) can be added too.
//!
//! Holidays become all-day events in a local calendar ("Holidays · Queensland"), each marked
//! `managed-holiday:<key>` and matched by day and name, so refreshing never doubles them.

use holidays_rs::{Calendar as HCalendar, Country};
use jiff::civil::{Date, Weekday};

use crate::time;

/// One holiday.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Holiday {
    /// The day.
    pub date: Date,
    /// Its name.
    pub name: String,
    /// A public holiday (false: one of the "other days").
    pub public: bool,
}

/// A place with holidays: a country, or one of Australia's states.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    /// Its key ("Australia", "Australia/QLD", "Germany").
    pub key: String,
    /// Its name ("Queensland").
    pub name: String,
}

/// Australia's states and territories: (code, name).
pub const AU_REGIONS: [(&str, &str); 8] = [
    ("ACT", "Australian Capital Territory"),
    ("NSW", "New South Wales"),
    ("NT", "Northern Territory"),
    ("QLD", "Queensland"),
    ("SA", "South Australia"),
    ("TAS", "Tasmania"),
    ("VIC", "Victoria"),
    ("WA", "Western Australia"),
];

/// Two-letter country codes for the phone's region (the ones people are likeliest to have).
const CODES: [(&str, &str); 24] = [
    ("AU", "Australia"),
    ("NZ", "New Zealand"),
    ("GB", "United Kingdom"),
    ("US", "United States"),
    ("CA", "Canada"),
    ("IE", "Ireland"),
    ("DE", "Germany"),
    ("FR", "France"),
    ("NL", "Netherlands"),
    ("ES", "Spain"),
    ("IT", "Italy"),
    ("PT", "Portugal"),
    ("BE", "Belgium"),
    ("AT", "Austria"),
    ("PL", "Poland"),
    ("SE", "Sweden"),
    ("NO", "Norway"),
    ("DK", "Denmark"),
    ("FI", "Finland"),
    ("ZA", "South Africa"),
    ("BR", "Brazil"),
    ("MX", "Mexico"),
    ("ID", "Indonesia"),
    ("CH", "Switzerland"),
];

fn country_named(name: &str) -> Option<Country> {
    Country::ALL.iter().copied().find(|c| c.name() == name)
}

/// Every country, the phone's region first, then by name.
pub fn countries(region: &str) -> Vec<Place> {
    let first = CODES
        .iter()
        .find(|(c, _)| c.eq_ignore_ascii_case(region))
        .map(|(_, n)| *n);
    let mut all: Vec<Place> = Country::ALL
        .iter()
        .map(|c| Place {
            key: c.name().to_string(),
            name: c.name().to_string(),
        })
        .collect();
    all.sort_by(|a, b| {
        (Some(a.name.as_str()) != first, a.name.as_str())
            .cmp(&(Some(b.name.as_str()) != first, b.name.as_str()))
    });
    all
}

/// The regions a country has (only Australia's, for now).
pub fn regions(country: &str) -> Vec<Place> {
    if country == "Australia" {
        AU_REGIONS
            .iter()
            .map(|(c, n)| Place {
                key: format!("Australia/{c}"),
                name: (*n).to_string(),
            })
            .collect()
    } else {
        Vec::new()
    }
}

/// A place's name for its calendar ("Holidays · Queensland").
pub fn place_name(key: &str) -> String {
    match key.split_once('/') {
        Some((_, code)) => AU_REGIONS
            .iter()
            .find(|(c, _)| *c == code)
            .map(|(_, n)| (*n).to_string())
            .unwrap_or_else(|| key.to_string()),
        None => key.to_string(),
    }
}

fn d(y: i16, m: i8, day: i8) -> Option<Date> {
    Date::new(y, m, day).ok()
}

/// The `n`th `weekday` of a month (n = -1: the last).
fn nth(y: i16, m: i8, weekday: Weekday, n: i8) -> Option<Date> {
    if n > 0 {
        let first = d(y, m, 1)?;
        let back =
            (weekday.to_monday_one_offset() - first.weekday().to_monday_one_offset()).rem_euclid(7);
        d(y, m, 1 + back + (n - 1) * 7)
    } else {
        let last = d(y, m, time::days_in_month(y, m))?;
        let back =
            (last.weekday().to_monday_one_offset() - weekday.to_monday_one_offset()).rem_euclid(7);
        d(y, m, last.day() - back)
    }
}

fn easter(y: i16) -> Option<Date> {
    // the anonymous Gregorian algorithm (Meeus/Jones/Butcher)
    let y = i32::from(y);
    let a = y % 19;
    let b = y / 100;
    let c = y % 100;
    let dd = b / 4;
    let e = b % 4;
    let f = (b + 8) / 25;
    let g = (b - f + 1) / 3;
    let h = (19 * a + b - dd - g + 15) % 30;
    let i = c / 4;
    let k = c % 4;
    let l = (32 + 2 * e + 2 * i - h - k) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let month = (h + l - 7 * m + 114) / 31;
    let day = (h + l - 7 * m + 114) % 31 + 1;
    Date::new(y as i16, month as i8, day as i8).ok()
}

fn weekend(x: Date) -> bool {
    matches!(x.weekday(), Weekday::Saturday | Weekday::Sunday)
}

fn push(out: &mut Vec<Holiday>, date: Option<Date>, name: &str) {
    if let Some(date) = date {
        out.push(Holiday {
            date,
            name: name.to_string(),
            public: true,
        });
    }
}

/// The next weekday on or after a day that isn't already taken.
fn next_free(mut x: Date, taken: &[Date]) -> Date {
    while weekend(x) || taken.contains(&x) {
        x = time::add_days(x, 1);
    }
    x
}

/// Australia's public holidays in a year, for a state (`code`) or the whole country ("").
pub fn australia(y: i16, code: &str) -> Vec<Holiday> {
    let mut out = Vec::new();
    let e = easter(y);
    let shift = |n: i64| e.map(|x| time::add_days(x, n));
    let new_year = d(y, 1, 1);
    let aus_day = d(y, 1, 26);
    let anzac = d(y, 4, 25);
    let christmas = d(y, 12, 25);
    let boxing = d(y, 12, 26);
    push(&mut out, new_year, "New Year's Day");
    push(&mut out, aus_day, "Australia Day");
    push(&mut out, shift(-2), "Good Friday");
    push(&mut out, shift(1), "Easter Monday");
    push(&mut out, anzac, "Anzac Day");
    push(&mut out, christmas, "Christmas Day");
    let boxing_name = if code == "SA" {
        "Proclamation Day"
    } else {
        "Boxing Day"
    };
    push(&mut out, boxing, boxing_name);
    // weekend days give a weekday instead (every state for these)
    let mut taken: Vec<Date> = out.iter().map(|h| h.date).collect();
    for (day, name) in [(new_year, "New Year's Day"), (aus_day, "Australia Day")] {
        if let Some(x) = day.filter(|x| weekend(*x)) {
            let extra = next_free(x, &taken);
            taken.push(extra);
            push(&mut out, Some(extra), &format!("{name} (extra day)"));
        }
    }
    for (day, name) in [(christmas, "Christmas Day"), (boxing, boxing_name)] {
        if let Some(x) = day.filter(|x| weekend(*x)) {
            let extra = next_free(x, &taken);
            taken.push(extra);
            push(&mut out, Some(extra), &format!("{name} (extra day)"));
        }
    }
    let monday = Weekday::Monday;
    match code {
        "QLD" => {
            push(&mut out, shift(-1), "Easter Saturday");
            push(&mut out, e, "Easter Sunday");
            if anzac
                .map(|x| x.weekday() == Weekday::Sunday)
                .unwrap_or(false)
            {
                push(
                    &mut out,
                    anzac.map(|x| time::add_days(x, 1)),
                    "Anzac Day (extra day)",
                );
            }
            push(&mut out, nth(y, 5, monday, 1), "Labour Day");
            // the Royal Queensland Show (Brisbane): the Wednesday after the show's first Friday (the first Friday in
            // August, or the second when the first is before 5 August)
            if let Some(f) = nth(y, 8, Weekday::Friday, 1) {
                let fri = if f.day() < 5 { time::add_days(f, 7) } else { f };
                push(
                    &mut out,
                    Some(time::add_days(fri, 5)),
                    "Royal Queensland Show (Brisbane)",
                );
            }
            push(&mut out, nth(y, 10, monday, 1), "King's Birthday");
            push(&mut out, d(y, 12, 24), "Christmas Eve (from 6 pm)");
        }
        "NSW" => {
            push(&mut out, shift(-1), "Easter Saturday");
            push(&mut out, e, "Easter Sunday");
            push(&mut out, nth(y, 6, monday, 2), "King's Birthday");
            push(&mut out, nth(y, 10, monday, 1), "Labour Day");
        }
        "VIC" => {
            push(&mut out, shift(-1), "Saturday before Easter Sunday");
            push(&mut out, e, "Easter Sunday");
            push(&mut out, nth(y, 3, monday, 2), "Labour Day");
            push(&mut out, nth(y, 6, monday, 2), "King's Birthday");
            push(&mut out, nth(y, 11, Weekday::Tuesday, 1), "Melbourne Cup");
        }
        "SA" => {
            push(&mut out, shift(-1), "Easter Saturday");
            push(&mut out, e, "Easter Sunday");
            push(&mut out, nth(y, 3, monday, 2), "Adelaide Cup");
            push(&mut out, nth(y, 6, monday, 2), "King's Birthday");
            push(&mut out, nth(y, 10, monday, 1), "Labour Day");
            push(&mut out, d(y, 12, 24), "Christmas Eve (from 7 pm)");
        }
        "WA" => {
            push(&mut out, nth(y, 3, monday, 1), "Labour Day");
            push(&mut out, nth(y, 6, monday, 1), "Western Australia Day");
            push(&mut out, nth(y, 9, monday, -1), "King's Birthday");
        }
        "TAS" => {
            push(&mut out, nth(y, 3, monday, 2), "Eight Hours Day");
            push(&mut out, nth(y, 6, monday, 2), "King's Birthday");
        }
        "ACT" => {
            push(&mut out, shift(-1), "Easter Saturday");
            push(&mut out, e, "Easter Sunday");
            push(&mut out, nth(y, 3, monday, 2), "Canberra Day");
            if let Some(x) = d(y, 5, 27) {
                let back = (monday.to_monday_one_offset() - x.weekday().to_monday_one_offset())
                    .rem_euclid(7);
                push(
                    &mut out,
                    Some(time::add_days(x, i64::from(back))),
                    "Reconciliation Day",
                );
            }
            push(&mut out, nth(y, 6, monday, 2), "King's Birthday");
            push(&mut out, nth(y, 10, monday, 1), "Labour Day");
        }
        "NT" => {
            push(&mut out, shift(-1), "Easter Saturday");
            push(&mut out, e, "Easter Sunday");
            push(&mut out, nth(y, 5, monday, 1), "May Day");
            push(&mut out, nth(y, 6, monday, 2), "King's Birthday");
            push(&mut out, nth(y, 8, monday, 1), "Picnic Day");
            push(&mut out, d(y, 12, 24), "Christmas Eve (from 7 pm)");
        }
        _ => {}
    }
    out.sort();
    out.dedup();
    out
}

/// A place's public holidays in a year (`key`: a country's name, or `Australia/<state>`).
pub fn public(key: &str, year: i16) -> Vec<Holiday> {
    if key == "Australia" {
        return australia(year, "");
    }
    if let Some(code) = key.strip_prefix("Australia/") {
        return australia(year, code);
    }
    let Some(country) = country_named(key) else {
        return Vec::new();
    };
    let mut out: Vec<Holiday> = HCalendar::new(country)
        .holidays_in(i32::from(year))
        .into_iter()
        .filter_map(|(date, name)| {
            Some(Holiday {
                date: Date::new(date.year as i16, date.month as i8, date.day as i8).ok()?,
                name: name.to_string(),
                public: true,
            })
        })
        .collect();
    out.sort();
    out.dedup();
    out
}

/// The "other days" for a place: Mother's Day and Father's Day (Australia's, New Zealand's, the United Kingdom's and
/// the United States' dates).
pub fn other_days(key: &str, year: i16) -> Vec<Holiday> {
    let country = key.split('/').next().unwrap_or(key);
    let mut out = Vec::new();
    let (mothers, fathers) = match country {
        "Australia" => (
            nth(year, 5, Weekday::Sunday, 2),
            nth(year, 9, Weekday::Sunday, 1),
        ),
        "New Zealand" => (
            nth(year, 5, Weekday::Sunday, 2),
            nth(year, 9, Weekday::Sunday, 1),
        ),
        "United States" | "Canada" => (
            nth(year, 5, Weekday::Sunday, 2),
            nth(year, 6, Weekday::Sunday, 3),
        ),
        "United Kingdom" | "Ireland" => (
            easter(year).map(|e| time::add_days(e, -21)),
            nth(year, 6, Weekday::Sunday, 3),
        ),
        _ => (None, None),
    };
    for (day, name) in [(mothers, "Mother's Day"), (fathers, "Father's Day")] {
        if let Some(date) = day {
            out.push(Holiday {
                date,
                name: name.into(),
                public: false,
            });
        }
    }
    out
}

/// The key a holiday event carries after [`crate::model::MANAGED_HOLIDAY_PREFIX`]: place, day and name.
pub fn event_key(place: &str, h: &Holiday) -> String {
    format!("{place}:{}:{}", time::code(h.date), h.name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    fn days(list: &[Holiday]) -> Vec<String> {
        list.iter()
            .map(|h| format!("{} {}", time::code(h.date), h.name))
            .collect()
    }

    #[test]
    fn queensland_2026_matches_the_government_list() {
        let q = days(&public("Australia/QLD", 2026));
        for want in [
            "20260101 New Year's Day",
            "20260126 Australia Day",
            "20260403 Good Friday",
            "20260404 Easter Saturday",
            "20260405 Easter Sunday",
            "20260406 Easter Monday",
            "20260425 Anzac Day",
            "20260504 Labour Day",
            "20260812 Royal Queensland Show (Brisbane)",
            "20261005 King's Birthday",
            "20261224 Christmas Eve (from 6 pm)",
            "20261225 Christmas Day",
            "20261226 Boxing Day",
            "20261228 Boxing Day (extra day)",
        ] {
            assert!(q.contains(&want.to_string()), "missing {want}: {q:?}");
        }
        assert_eq!(q.len(), 14);
    }

    #[test]
    fn queensland_2027_matches_the_government_list() {
        let q = days(&public("Australia/QLD", 2027));
        for want in [
            "20270101 New Year's Day",
            "20270126 Australia Day",
            "20270326 Good Friday",
            "20270327 Easter Saturday",
            "20270328 Easter Sunday",
            "20270329 Easter Monday",
            "20270425 Anzac Day",
            "20270426 Anzac Day (extra day)",
            "20270503 Labour Day",
            "20270811 Royal Queensland Show (Brisbane)",
            "20271004 King's Birthday",
            "20271224 Christmas Eve (from 6 pm)",
            "20271225 Christmas Day",
            "20271226 Boxing Day",
            "20271227 Christmas Day (extra day)",
            "20271228 Boxing Day (extra day)",
        ] {
            assert!(q.contains(&want.to_string()), "missing {want}: {q:?}");
        }
    }

    #[test]
    fn countries_and_other_days() {
        let all = countries("AU");
        assert_eq!(all[0].name, "Australia");
        assert!(all.len() > 50);
        assert!(!public("Germany", 2026).is_empty());
        assert!(public("Nowhere", 2026).is_empty());
        let o = other_days("Australia/QLD", 2026);
        assert_eq!(o[0].date, date(2026, 5, 10));
        assert_eq!(o[1].date, date(2026, 9, 6));
        assert_eq!(place_name("Australia/QLD"), "Queensland");
        assert_eq!(regions("Australia").len(), 8);
    }
}
