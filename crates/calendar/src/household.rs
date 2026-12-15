//! What 0.20.4 kept about calendars on Plenty Connect (`shared_prefs/plenty_calendar_household.xml`, 0.20.4's
//! `HouseholdCalendars`), carried across so the first sync after the update changes nothing (handover §9):
//!
//! - who each of your calendars is shared with (`shares`, and 0.6's `shared` set: household, view only);
//! - which are kept on this phone only (`local_only`);
//! - the server's calendars shown here (`mirrors`: record id → calendar here), what each lets you do
//!   (`house_caps`), Home Assistant's (`ha_caps`, `ha_seen`), their colours (`server_colours`);
//! - what was last sent or seen of each event (`events_seen`: calendar record → event record → `print|rev`);
//! - whether you're an admin, the server's features, and that all-day days went the 0.10 way (`all_day_utc_v10`).

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Map, Value};

/// Nobody: private.
pub const PRIVATE: &str = "private";
/// The household, view only (0.6's sharing).
pub const HOUSEHOLD_VIEW: &str = "household:view";

/// What Home Assistant lets one of its calendars do.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HaCaps {
    /// The server's record for it.
    pub record: String,
    /// Events can be added.
    pub add: bool,
    /// Changed.
    pub change: bool,
    /// Deleted.
    pub delete: bool,
}

impl HaCaps {
    /// Two-way at all.
    pub fn any(&self) -> bool {
        self.add || self.change || self.delete
    }
}

/// A calendar from the server shown here.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HouseCaps {
    /// Its record.
    pub record: String,
    /// How it's shared.
    pub share: String,
    /// You can add, change and delete its events.
    pub edit: bool,
    /// Whose it is ("" yours, from another of your phones; "household"; a person id).
    pub owner: String,
    /// "link" for a calendar link the server fetches, else "".
    pub kind: String,
    /// A server link's refresh ("hourly", "daily", "weekly").
    pub refresh: String,
}

/// Everything about calendars on Plenty Connect.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Household {
    /// Calendar here → who it's shared with.
    pub shares: BTreeMap<i64, String>,
    /// Calendars kept on this phone only.
    pub local_only: BTreeSet<i64>,
    /// Server record → calendar here.
    pub mirrors: BTreeMap<String, i64>,
    /// Calendar here → Home Assistant's caps.
    pub ha_caps: BTreeMap<i64, HaCaps>,
    /// Home Assistant's two-way calendars: record → import id → fingerprint.
    pub ha_seen: Map<String, Value>,
    /// Calendar here → the server calendar's caps.
    pub house_caps: BTreeMap<i64, HouseCaps>,
    /// Calendar record → event record → `print|rev`.
    pub events_seen: Map<String, Value>,
    /// Server record → its last colour from the server.
    pub server_colours: BTreeMap<String, i32>,
    /// You're an admin on the server.
    pub admin: bool,
    /// What the server said it can do.
    pub features: BTreeSet<String>,
    /// Collections the server offers (`hello.collections`; `shifts` among them on newer servers).
    pub collections: BTreeSet<String>,
    /// All-day days already went as midnight UTC (0.10).
    pub all_day_v10: bool,
    /// The first full pull was done (0.7 and 0.8).
    pub pulled_v08: bool,
}

fn obj(text: Option<&str>) -> Map<String, Value> {
    text.and_then(|t| serde_json::from_str::<Value>(t).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default()
}

impl Household {
    /// From 0.20.4's preferences (`key` → its value as text; string sets as their items).
    pub fn from_prefs(
        text: &dyn Fn(&str) -> Option<String>,
        set: &dyn Fn(&str) -> Vec<String>,
        flag: &dyn Fn(&str) -> bool,
    ) -> Household {
        let mut h = Household::default();
        for id in set("shared") {
            if let Ok(n) = id.parse() {
                h.shares.insert(n, HOUSEHOLD_VIEW.into());
            }
        }
        for (k, v) in obj(text("shares").as_deref()) {
            if let (Ok(n), Some(s)) = (k.parse(), v.as_str()) {
                h.shares.insert(n, s.to_string());
            }
        }
        h.local_only = set("local_only")
            .iter()
            .filter_map(|s| s.parse().ok())
            .collect();
        for (k, v) in obj(text("mirrors").as_deref()) {
            if let Some(n) = v.as_i64() {
                h.mirrors.insert(k, n);
            }
        }
        for (k, v) in obj(text("ha_caps").as_deref()) {
            if let Ok(n) = k.parse() {
                h.ha_caps.insert(n, ha_from(&v));
            }
        }
        h.ha_seen = obj(text("ha_seen").as_deref());
        for (k, v) in obj(text("house_caps").as_deref()) {
            if let Ok(n) = k.parse() {
                h.house_caps.insert(n, house_from(&v));
            }
        }
        h.events_seen = obj(text("events_seen").as_deref());
        for (k, v) in obj(text("server_colours").as_deref()) {
            if let Some(c) = v.as_i64() {
                h.server_colours.insert(k, c as i32);
            }
        }
        h.admin = flag("admin");
        h.features = set("server_features").into_iter().collect();
        h.all_day_v10 = flag("all_day_utc_v10");
        h.pulled_v08 = flag("pulled_v08");
        h
    }

    /// As kept by the rewrite.
    pub fn to_json(&self) -> Value {
        json!({
            "shares": self.shares.iter().map(|(k, v)| (k.to_string(), json!(v))).collect::<Map<_, _>>(),
            "local_only": self.local_only.iter().collect::<Vec<_>>(),
            "mirrors": self.mirrors.iter().map(|(k, v)| (k.clone(), json!(v))).collect::<Map<_, _>>(),
            "ha_caps": self.ha_caps.iter().map(|(k, c)| (k.to_string(), json!({"r": c.record, "a": c.add, "c": c.change, "d": c.delete}))).collect::<Map<_, _>>(),
            "ha_seen": self.ha_seen,
            "house_caps": self.house_caps.iter().map(|(k, c)| (k.to_string(), json!({"r": c.record, "s": c.share, "e": c.edit, "o": c.owner, "k": c.kind, "f": c.refresh}))).collect::<Map<_, _>>(),
            "events_seen": self.events_seen,
            "server_colours": self.server_colours.iter().map(|(k, v)| (k.clone(), json!(v))).collect::<Map<_, _>>(),
            "admin": self.admin,
            "features": self.features.iter().collect::<Vec<_>>(),
            "collections": self.collections.iter().collect::<Vec<_>>(),
            "all_day_v10": self.all_day_v10,
            "pulled_v08": self.pulled_v08,
        })
    }

    /// From what the rewrite kept.
    pub fn from_json(v: &Value) -> Household {
        let m = |k: &str| {
            v.get(k)
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default()
        };
        let list = |k: &str| -> Vec<Value> {
            v.get(k)
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default()
        };
        Household {
            shares: m("shares")
                .iter()
                .filter_map(|(k, v)| Some((k.parse().ok()?, v.as_str()?.to_string())))
                .collect(),
            local_only: list("local_only")
                .iter()
                .filter_map(Value::as_i64)
                .collect(),
            mirrors: m("mirrors")
                .iter()
                .filter_map(|(k, v)| Some((k.clone(), v.as_i64()?)))
                .collect(),
            ha_caps: m("ha_caps")
                .iter()
                .filter_map(|(k, v)| Some((k.parse().ok()?, ha_from(v))))
                .collect(),
            ha_seen: m("ha_seen"),
            house_caps: m("house_caps")
                .iter()
                .filter_map(|(k, v)| Some((k.parse().ok()?, house_from(v))))
                .collect(),
            events_seen: m("events_seen"),
            server_colours: m("server_colours")
                .iter()
                .filter_map(|(k, v)| Some((k.clone(), v.as_i64()? as i32)))
                .collect(),
            admin: v.get("admin").and_then(Value::as_bool).unwrap_or(false),
            features: list("features")
                .iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect(),
            collections: list("collections")
                .iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect(),
            all_day_v10: v
                .get("all_day_v10")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            pulled_v08: v
                .get("pulled_v08")
                .and_then(Value::as_bool)
                .unwrap_or(false),
        }
    }

    /// Who one of your calendars is shared with (`private` when nobody).
    pub fn share_of(&self, id: i64) -> String {
        self.shares
            .get(&id)
            .cloned()
            .unwrap_or_else(|| PRIVATE.into())
    }

    /// The calendars here showing the server's (others', the household's, yours from another phone).
    pub fn mirror_ids(&self) -> BTreeSet<i64> {
        self.mirrors.values().copied().collect()
    }

    /// The server record a calendar here shows, or its own record when it's this phone's.
    pub fn record_of(&self, id: i64, prefix: &str) -> Option<String> {
        if let Some((r, _)) = self.mirrors.iter().find(|(_, v)| **v == id) {
            return Some(r.clone());
        }
        if self.local_only.contains(&id) {
            None
        } else {
            Some(format!("{prefix}{id}"))
        }
    }

    /// Forgets a deleted calendar of yours (who it was shared with, where it was kept).
    pub fn forget_calendar(&mut self, id: i64) {
        self.shares.remove(&id);
        self.local_only.remove(&id);
    }

    /// Forgets a server calendar shown here.
    pub fn forget_server_calendar(&mut self, record: &str) -> Option<i64> {
        let local = self.mirrors.remove(record)?;
        self.ha_caps.remove(&local);
        self.house_caps.remove(&local);
        Some(local)
    }

    /// Why a change can't be made here (a word key), or None: `from` the event's calendar before (None: new), `to`
    /// after (None: deleted). A calendar shared with you to view can't change; Home Assistant's only as it allows.
    pub fn why_not(&self, from: Option<i64>, to: Option<i64>) -> Option<&'static str> {
        let mirrors = self.mirror_ids();
        let editable: BTreeSet<i64> = self
            .house_caps
            .iter()
            .filter(|(_, c)| c.edit)
            .map(|(k, _)| *k)
            .collect();
        let reason = |id: i64| {
            if self.ha_caps.contains_key(&id) {
                "ch_ha_read_only"
            } else {
                "ch_theirs_read_only"
            }
        };
        let ha = |id: i64| self.ha_caps.get(&id).cloned().unwrap_or_default();
        if let (Some(f), Some(t)) = (from, to) {
            if f == t {
                if mirrors.contains(&f) && !editable.contains(&f) && !ha(f).change {
                    return Some(reason(f));
                }
                return None;
            }
        }
        if let Some(f) = from {
            if mirrors.contains(&f) && !editable.contains(&f) && !ha(f).delete {
                return Some(reason(f));
            }
        }
        if let Some(t) = to {
            if mirrors.contains(&t) && !editable.contains(&t) && !ha(t).add {
                return Some(reason(t));
            }
        }
        None
    }

    /// Whether a server calendar link here is yours to change: one you added, or the household's when you're an admin.
    pub fn owns_server_link(&self, id: i64, me: &str) -> bool {
        match self.house_caps.get(&id) {
            Some(c) if c.kind == "link" => {
                (!me.is_empty() && c.owner == me) || (c.owner == "household" && self.admin)
            }
            _ => false,
        }
    }

    /// What was last seen of an event in a calendar record: (fingerprint, rev).
    pub fn seen(&self, calendar: &str, event: &str) -> Option<(String, i64)> {
        let s = self.events_seen.get(calendar)?.get(event)?.as_str()?;
        let (p, r) = s.split_once('|').unwrap_or((s, "0"));
        Some((p.to_string(), r.parse().unwrap_or(0)))
    }

    /// Notes what was sent or seen of an event.
    pub fn note_seen(&mut self, calendar: &str, event: &str, print: &str, rev: i64) {
        let entry = self
            .events_seen
            .entry(calendar.to_string())
            .or_insert_with(|| Value::Object(Map::new()));
        if let Some(o) = entry.as_object_mut() {
            o.insert(event.to_string(), json!(format!("{print}|{rev}")));
        }
    }

    /// Forgets an event everywhere it was noted.
    pub fn forget_seen(&mut self, event: &str) {
        for v in self.events_seen.values_mut() {
            if let Some(o) = v.as_object_mut() {
                o.remove(event);
            }
        }
    }

    /// The events noted in one calendar record.
    pub fn seen_in(&self, calendar: &str) -> Vec<String> {
        self.events_seen
            .get(calendar)
            .and_then(Value::as_object)
            .map(|o| o.keys().cloned().collect())
            .unwrap_or_default()
    }
}

fn ha_from(v: &Value) -> HaCaps {
    HaCaps {
        record: v.get("r").and_then(Value::as_str).unwrap_or("").into(),
        add: v.get("a").and_then(Value::as_bool).unwrap_or(false),
        change: v.get("c").and_then(Value::as_bool).unwrap_or(false),
        delete: v.get("d").and_then(Value::as_bool).unwrap_or(false),
    }
}

fn house_from(v: &Value) -> HouseCaps {
    let s = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    HouseCaps {
        record: s("r"),
        share: s("s"),
        edit: v.get("e").and_then(Value::as_bool).unwrap_or(false),
        owner: s("o"),
        kind: s("k"),
        refresh: s("f"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Household {
        let text = |k: &str| -> Option<String> {
            match k {
                "shares" => Some(r#"{"3":"people:p2=edit"}"#.into()),
                "mirrors" => Some(r#"{"abc.9":11,"ha.cal":12,"p2dev.4":13}"#.into()),
                "ha_caps" => Some(r#"{"12":{"r":"ha.cal","a":true,"c":false,"d":false}}"#.into()),
                "house_caps" => Some(
                    r#"{"11":{"r":"abc.9","s":"household:view","e":false,"o":"p9","k":"","f":""},"13":{"r":"p2dev.4","s":"people:me=edit","e":true,"o":"p2","k":"","f":""}}"#
                        .into(),
                ),
                "events_seen" => Some(r#"{"dev.3":{"dev.40":"2:abc|7"}}"#.into()),
                _ => None,
            }
        };
        let set = |k: &str| -> Vec<String> {
            match k {
                "shared" => vec!["2".into()],
                "local_only" => vec!["5".into()],
                "server_features" => vec!["links".into()],
                _ => vec![],
            }
        };
        let flag = |k: &str| k == "all_day_utc_v10";
        Household::from_prefs(&text, &set, &flag)
    }

    #[test]
    fn reads_0_20_4_s_preferences() {
        let h = sample();
        assert_eq!(h.share_of(2), HOUSEHOLD_VIEW);
        assert_eq!(h.share_of(3), "people:p2=edit");
        assert_eq!(h.share_of(4), PRIVATE);
        assert!(h.local_only.contains(&5));
        assert_eq!(h.mirrors.get("abc.9"), Some(&11));
        assert!(h.features.contains("links"));
        assert!(h.all_day_v10);
        assert_eq!(h.seen("dev.3", "dev.40"), Some(("2:abc".into(), 7)));
        assert_eq!(Household::from_json(&h.to_json()), h);
    }

    #[test]
    fn what_can_change_where() {
        let h = sample();
        assert_eq!(h.why_not(Some(11), Some(11)), Some("ch_theirs_read_only"));
        assert_eq!(h.why_not(Some(13), Some(13)), None);
        assert_eq!(h.why_not(None, Some(12)), None);
        assert_eq!(h.why_not(Some(12), None), Some("ch_ha_read_only"));
        assert_eq!(h.why_not(Some(1), Some(1)), None);
        assert_eq!(h.record_of(11, "dev."), Some("abc.9".into()));
        assert_eq!(h.record_of(1, "dev."), Some("dev.1".into()));
        assert_eq!(h.record_of(5, "dev."), None);
    }
}
