//! Linked calendars kept on this phone (0.20.4's `CalendarLinks`, `shared_prefs/plenty_calendar_links.xml` key
//! `links`): a web address fetched every hour, day or week, its events replacing its calendar's each time. Fetching
//! is the phone's (Plenty Core's checked network); this holds the rules.
//!
//! ```
//! use calendar::links::{clean, shown};
//! assert_eq!(clean(" webcal://example.org/a.ics "), "https://example.org/a.ics");
//! assert_eq!(shown("https://me:secret@example.org/a.ics"), "https://me:••••@example.org/a.ics");
//! ```

use serde_json::{json, Value};

/// The most a link's file may be (handover §9).
pub const MAX_BYTES: usize = 10 * 1024 * 1024;

/// One linked calendar.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Link {
    /// Its own id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// The address (https, or http at home).
    pub url: String,
    /// Its calendar's colour.
    pub color: i32,
    /// Hours between fetches.
    pub every: i64,
    /// Its calendar here.
    pub calendar_id: i64,
    /// When it was last fetched (ms), or 0.
    pub fetched: i64,
    /// The last fetch's problem.
    pub problem: Option<String>,
    /// How many events it gave.
    pub events: i64,
}

impl Link {
    /// As 0.20.4 kept it (kotlinx.serialization's names).
    pub fn to_json(&self) -> Value {
        json!({
            "id": self.id, "name": self.name, "url": self.url, "color": self.color, "every": self.every,
            "calendarId": self.calendar_id, "fetched": self.fetched, "problem": self.problem, "events": self.events,
        })
    }

    /// From what 0.20.4 kept (or None).
    pub fn from_json(v: &Value) -> Option<Link> {
        let s = |k: &str| v.get(k).and_then(Value::as_str).map(str::to_string);
        Some(Link {
            id: s("id")?,
            name: s("name").unwrap_or_default(),
            url: s("url")?,
            color: v.get("color").and_then(Value::as_i64).unwrap_or(0) as i32,
            every: v.get("every").and_then(Value::as_i64).unwrap_or(24),
            calendar_id: v.get("calendarId").and_then(Value::as_i64).unwrap_or(0),
            fetched: v.get("fetched").and_then(Value::as_i64).unwrap_or(0),
            problem: s("problem"),
            events: v.get("events").and_then(Value::as_i64).unwrap_or(0),
        })
    }

    /// Whether it's due to be fetched again.
    pub fn due(&self, now_ms: i64) -> bool {
        now_ms - self.fetched > self.every.max(1) * 3_600_000
    }
}

/// Every link in 0.20.4's JSON list (bad entries left out).
pub fn read_all(text: &str) -> Vec<Link> {
    serde_json::from_str::<Value>(text)
        .ok()
        .and_then(|v| v.as_array().cloned())
        .map(|a| a.iter().filter_map(Link::from_json).collect())
        .unwrap_or_default()
}

/// `webcal://` and `webcals://` are https underneath.
pub fn clean(url: &str) -> String {
    let u = url.trim();
    let lower = u.to_ascii_lowercase();
    if lower.starts_with("webcal://") {
        format!("https://{}", u.get(9..).unwrap_or(""))
    } else if lower.starts_with("webcals://") {
        format!("https://{}", u.get(10..).unwrap_or(""))
    } else {
        u.to_string()
    }
}

/// Whether it looks like a web address (https or http, after webcal's turned into https).
pub fn looks_like_link(url: &str) -> bool {
    let c = clean(url).to_ascii_lowercase();
    (c.starts_with("https://") || c.starts_with("http://")) && c.len() > 10
}

/// A link as shown: a password in it is hidden.
pub fn shown(url: &str) -> String {
    let Some(rest_at) = url.find("://").map(|i| i + 3) else {
        return url.to_string();
    };
    let rest = url.get(rest_at..).unwrap_or("");
    let host_end = rest.find('/').unwrap_or(rest.len());
    let auth = rest.get(..host_end).unwrap_or("");
    match auth.rfind('@') {
        Some(at) => {
            let info = auth.get(..at).unwrap_or("");
            match info.split_once(':') {
                Some((user, _)) => format!(
                    "{}{user}:••••{}",
                    url.get(..rest_at).unwrap_or(""),
                    rest.get(at..).unwrap_or("")
                ),
                None => url.to_string(),
            }
        }
        None => url.to_string(),
    }
}

/// How often, as the server says it, for hours between fetches.
pub fn refresh_word(every: i64) -> &'static str {
    if every <= 1 {
        "hourly"
    } else if every >= 168 {
        "weekly"
    } else {
        "daily"
    }
}

/// Hours between fetches for the server's word.
pub fn every_of(word: &str) -> i64 {
    match word {
        "hourly" => 1,
        "weekly" => 168,
        _ => 24,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_0_20_4_s_links() {
        let text = r#"[{"id":"a","name":"Footy","url":"https://x.org/f.ics","color":-65536,"every":24,"calendarId":9,"fetched":5,"problem":null,"events":38},{"bad":1}]"#;
        let all = read_all(text);
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].calendar_id, 9);
        assert_eq!(Link::from_json(&all[0].to_json()), Some(all[0].clone()));
        assert!(all[0].due(5 + 25 * 3_600_000));
        assert!(!all[0].due(5 + 3_600_000));
    }

    #[test]
    fn addresses() {
        assert!(looks_like_link("webcal://x.org/a.ics"));
        assert!(!looks_like_link("ftp://x.org/a.ics"));
        assert!(!looks_like_link("hello"));
        assert_eq!(shown("https://x.org/a.ics"), "https://x.org/a.ics");
        assert_eq!(refresh_word(1), "hourly");
        assert_eq!(every_of(refresh_word(168)), 168);
    }
}
