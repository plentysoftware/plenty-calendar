//! One round with Plenty Connect (protocol v1, unchanged; 0.20.4's `CalendarSync.maybeSync` and
//! `HouseholdCalendars`): learn what the server can do; send your own calendars (names, colours, who they're shared
//! with) as this phone's records (`<device>.<number>`); send what changed in every calendar you can edit (your own,
//! and others' shared with you to edit), noticed by 0.20.4's own fingerprints so moving over sends nothing again;
//! send what changed in Home Assistant calendars as far as Home Assistant allows; then take everything from the server:
//! calendars shared with you, the household's, yours from your other phones, server links and Home Assistant's, each
//! shown here as a calendar of its own ("Footy · Sam"), and their events. The last change wins. Saved shifts go too,
//! as private records in their own collection, when the server offers it (family answer 51).

use calendar::household::{HaCaps, HouseCaps};
use calendar::model::{Calendar, Event};
use calendar::wire::{self, CALENDARS, EVENTS, IMPORT_PREFIX, SHIFTS};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::keep::Kept;
use crate::phone::{tz, Phone};
use crate::{count, fill, w};

/// The server, as a round needs it (plenty-sync's `Client` on the phone, a fake in tests).
pub trait Server {
    /// A signed call.
    fn call(&self, method: &str, path: &str, body: Option<&Value>) -> Result<Value, String>;
    /// What the server says about itself (`hello`).
    fn hello(&self) -> Option<Value> {
        None
    }
    /// Your person id.
    fn person(&self) -> Option<String>;
    /// This device's id.
    fn device(&self) -> Option<String>;
    /// The household's people: (person id, name).
    fn people(&self) -> Vec<(String, String)> {
        Vec::new()
    }
}

/// The most pages one pull takes.
pub const MAX_PAGES: usize = 50;
/// Changes in one send (0.20.4's 400).
pub const BATCH: usize = 400;

fn hash(v: &Value) -> String {
    let d = Sha256::digest(v.to_string().as_bytes());
    d.iter().take(12).map(|b| format!("{b:02x}")).collect()
}

/// What a refusal says, in words.
pub fn refused_words(problem: &str) -> String {
    match problem {
        "too-big" => w("plenty_sync_too_big"),
        "full" => w("plenty_sync_full"),
        _ => w("plenty_sync_refused"),
    }
}

/// The first calendar or event the server didn't keep, by name with why, and how many more (0.20.4's `summary`).
pub fn summary(refused: &[(String, String)]) -> Option<String> {
    let (name, why) = refused.first()?;
    let first = if name.trim().is_empty() {
        why.clone()
    } else {
        fill("cs_sync_named", &[name, why])
    };
    let more = refused.len() as i64 - 1;
    Some(if more == 0 {
        first
    } else {
        format!("{first} {}", count("cs_sync_more", more))
    })
}

/// This phone's own calendars that go to the server: not phone accounts', links, others' or this-phone-only ones.
pub fn own_calendars(k: &Kept) -> Vec<Calendar> {
    let links: Vec<i64> = k.state.links.iter().map(|l| l.calendar_id).collect();
    let mirrors = k.state.household.mirror_ids();
    k.calendars
        .iter()
        .filter(|c| {
            !c.is_account()
                && !links.contains(&c.id)
                && !mirrors.contains(&c.id)
                && !k.state.household.local_only.contains(&c.id)
                && c.kind != calendar::model::CAL_HOLIDAYS
        })
        .cloned()
        .collect()
}

struct Round<'a> {
    k: &'a mut Kept,
    phone: &'a dyn Phone,
    server: &'a dyn Server,
    me: String,
    prefix: String,
    refused: Vec<(String, String)>,
}

fn results(answer: &Value) -> Vec<Value> {
    answer
        .get("results")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

impl Round<'_> {
    fn send(&mut self, changes: Vec<(Value, String)>) -> Result<Vec<Value>, String> {
        let mut out = Vec::new();
        for chunk in changes.chunks(BATCH) {
            let list: Vec<Value> = chunk.iter().map(|(c, _)| c.clone()).collect();
            let answer = self.server.call(
                "POST",
                "/api/v1/sync",
                Some(&json!({"lastWins": true, "changes": list})),
            )?;
            let r = results(&answer);
            for (i, (_, title)) in chunk.iter().enumerate() {
                let res = r.get(i).cloned().unwrap_or(Value::Null);
                if res.get("ok").and_then(Value::as_bool) != Some(true) {
                    if let Some(p) = res
                        .get("problem")
                        .or_else(|| res.get("error"))
                        .and_then(Value::as_str)
                    {
                        self.refused.push((title.clone(), refused_words(p)));
                    }
                }
                out.push(res);
            }
        }
        Ok(out)
    }

    fn push_calendars(&mut self) -> Result<(), String> {
        let own = own_calendars(self.k);
        let mut changes = Vec::new();
        let mut keys = Vec::new();
        for c in &own {
            let id = format!("{}{}", self.prefix, c.id);
            let data = wire::calendar_data(&c.title, c.color);
            let share = self.k.state.household.share_of(c.id);
            let h = format!("{}|{share}", hash(&data));
            let sent = self
                .k
                .state
                .own
                .sent
                .get(&id)
                .cloned()
                .unwrap_or(Value::Null);
            let base = sent.get(0).and_then(Value::as_i64).unwrap_or(0);
            if sent.get(1).and_then(Value::as_str) == Some(h.as_str()) {
                continue;
            }
            changes.push((
                json!({"c": CALENDARS, "id": id, "base": base, "data": data, "share": share}),
                c.title.clone(),
            ));
            keys.push((id, h));
        }
        // calendars gone here that the server still has
        let present: Vec<String> = own
            .iter()
            .map(|c| format!("{}{}", self.prefix, c.id))
            .collect();
        let gone: Vec<(String, i64)> = self
            .k
            .state
            .own
            .sent
            .iter()
            .filter(|(id, _)| {
                id.starts_with(&self.prefix) && !id.contains(".shift.") && !present.contains(id)
            })
            .map(|(id, v)| (id.clone(), v.get(0).and_then(Value::as_i64).unwrap_or(0)))
            .collect();
        for (id, base) in &gone {
            changes.push((
                json!({"c": CALENDARS, "id": id, "base": base, "deleted": true}),
                String::new(),
            ));
            keys.push((id.clone(), String::new()));
        }
        let res = self.send(changes)?;
        for ((id, h), r) in keys.into_iter().zip(res) {
            if r.get("ok").and_then(Value::as_bool) == Some(true) {
                if h.is_empty() {
                    self.k.state.own.sent.remove(&id);
                } else {
                    let rev = r.get("rev").and_then(Value::as_i64).unwrap_or(0);
                    self.k.state.own.sent.insert(id, json!([rev, h]));
                }
            }
        }
        Ok(())
    }

    /// Calendars whose events go both ways: (here, record, own, share, the household's).
    fn targets(&self) -> Vec<(i64, String, bool, Option<String>, bool)> {
        let mut out: Vec<(i64, String, bool, Option<String>, bool)> = own_calendars(self.k)
            .iter()
            .map(|c| {
                (
                    c.id,
                    format!("{}{}", self.prefix, c.id),
                    true,
                    Some(self.k.state.household.share_of(c.id)),
                    false,
                )
            })
            .collect();
        for (local, cap) in &self.k.state.household.house_caps {
            if cap.edit {
                out.push((
                    *local,
                    cap.record.clone(),
                    false,
                    None,
                    cap.owner == "household",
                ));
            }
        }
        out
    }

    fn send_events(&mut self) -> Result<(), String> {
        let z = tz(self.phone);
        let resend_all_day = !self.k.state.household.all_day_v10;
        let calendars: Vec<i64> = self.k.calendars.iter().map(|c| c.id).collect();
        let mut changes = Vec::new();
        // (record, event record, print, new local id to mark)
        let mut notes: Vec<(String, String, String, Option<i64>)> = Vec::new();
        for (local, record, own, share, household) in self.targets() {
            if !calendars.contains(&local) {
                continue; // removed here: never "delete everything"
            }
            let events: Vec<Event> = self
                .k
                .events
                .iter()
                .filter(|e| e.calendar == local)
                .cloned()
                .collect();
            let mut present = Vec::new();
            for e in &events {
                let rid = match e.record() {
                    Some(r) => r.to_string(),
                    None if own => format!("{}{}", self.prefix, e.id),
                    None => {
                        let mut seed = self.phone.seed();
                        seed.extend_from_slice(&e.id.to_le_bytes());
                        wire::new_event_id(&seed)
                    }
                };
                present.push(rid.clone());
                let print = wire::sync_print(e);
                let seen = self.k.state.household.seen(&record, &rid);
                if let Some((p, rev)) = &seen {
                    if wire::print_matches(p, &wire::sync_parts(e))
                        && !(resend_all_day && own && e.all_day())
                    {
                        if p != &print {
                            self.k
                                .state
                                .household
                                .note_seen(&record, &rid, &print, *rev);
                        }
                        continue;
                    }
                }
                let base = seen.map(|(_, r)| r).unwrap_or(0);
                let mut ch = json!({"c": EVENTS, "id": rid, "base": base, "data": wire::event_data(e, &record, &z)});
                if household {
                    crate::put(&mut ch, "owner", json!("household"));
                }
                if let Some(s) = &share {
                    crate::put(&mut ch, "share", json!(s));
                }
                let mark = (e.record().is_none() && !own).then_some(e.id);
                changes.push((ch, e.title.clone()));
                notes.push((record.clone(), rid, print, mark));
            }
            for rid in self.k.state.household.seen_in(&record) {
                if present.contains(&rid) {
                    continue;
                }
                let base = self
                    .k
                    .state
                    .household
                    .seen(&record, &rid)
                    .map(|(_, r)| r)
                    .unwrap_or(0);
                changes.push((
                    json!({"c": EVENTS, "id": rid, "base": base, "deleted": true}),
                    String::new(),
                ));
                notes.push((record.clone(), rid, String::new(), None));
            }
        }
        if changes.is_empty() {
            self.k.state.household.all_day_v10 = true;
            return Ok(());
        }
        let res = self.send(changes)?;
        let now = self.phone.now();
        for ((record, rid, print, mark), r) in notes.into_iter().zip(res) {
            if r.get("ok").and_then(Value::as_bool) != Some(true) {
                continue;
            }
            if print.is_empty() {
                if let Some(o) = self
                    .k
                    .state
                    .household
                    .events_seen
                    .get_mut(&record)
                    .and_then(Value::as_object_mut)
                {
                    o.remove(&rid);
                }
                continue;
            }
            let rev = r.get("rev").and_then(Value::as_i64).unwrap_or(0);
            self.k.state.household.note_seen(&record, &rid, &print, rev);
            if let Some(id) = mark {
                if let Some(mut e) = self.k.event(id).cloned() {
                    e.import_id = format!("{IMPORT_PREFIX}{rid}");
                    let _ = self.k.save_event(e, now);
                }
            }
        }
        self.k.state.household.all_day_v10 = true;
        Ok(())
    }

    fn send_ha(&mut self) -> Result<(), String> {
        let z = tz(self.phone);
        let caps: Vec<(i64, HaCaps)> = self
            .k
            .state
            .household
            .ha_caps
            .iter()
            .filter(|(_, c)| c.any())
            .map(|(k, c)| (*k, c.clone()))
            .collect();
        let mut problem = None;
        for (local, cap) in caps {
            if self.k.calendar(local).is_none() {
                continue;
            }
            let events: Vec<Event> = self
                .k
                .events
                .iter()
                .filter(|e| e.calendar == local)
                .cloned()
                .collect();
            let Some(known) = self
                .k
                .state
                .household
                .ha_seen
                .get(&cap.record)
                .and_then(Value::as_object)
                .cloned()
            else {
                // the first look: note what's there
                let mut o = serde_json::Map::new();
                for e in events
                    .iter()
                    .filter(|e| e.import_id.starts_with(IMPORT_PREFIX))
                {
                    o.insert(
                        e.import_id.clone(),
                        json!(wire::print_of(&wire::ha_parts(e))),
                    );
                }
                self.k
                    .state
                    .household
                    .ha_seen
                    .insert(cap.record.clone(), Value::Object(o));
                continue;
            };
            let mut known = known;
            let call = |op: &str, id: Option<&str>, e: Option<&Event>| -> Result<(), String> {
                let mut body = json!({"op": op, "calendar": cap.record});
                if let Some(i) = id {
                    crate::put(&mut body, "id", json!(i));
                }
                if let Some(e) = e {
                    crate::put(&mut body, "event", wire::ha_event(e, &z));
                }
                self.server
                    .call("POST", "/api/v1/ha/calendar", Some(&body))
                    .map(|_| ())
            };
            let tracked: Vec<Event> = events
                .iter()
                .filter(|e| known.contains_key(&e.import_id))
                .cloned()
                .collect();
            for e in &tracked {
                let stored = known
                    .get(&e.import_id)
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                if wire::print_matches(&stored, &wire::ha_parts(e)) {
                    continue;
                }
                if cap.change {
                    match call("update", e.record(), Some(e)) {
                        Ok(()) => {
                            known.insert(
                                e.import_id.clone(),
                                json!(wire::print_of(&wire::ha_parts(e))),
                            );
                        }
                        Err(p) => problem = problem.or(Some(p)),
                    }
                }
            }
            let here: Vec<String> = events.iter().map(|e| e.import_id.clone()).collect();
            for id in known.keys().cloned().collect::<Vec<_>>() {
                if here.contains(&id) {
                    continue;
                }
                if cap.delete {
                    match call("delete", id.strip_prefix(IMPORT_PREFIX), None) {
                        Ok(()) => {
                            known.remove(&id);
                        }
                        Err(p) => problem = problem.or(Some(p)),
                    }
                } else {
                    known.remove(&id);
                }
            }
            let mut made = Vec::new();
            for e in events.iter().filter(|e| {
                !e.import_id.starts_with(IMPORT_PREFIX) || !known.contains_key(&e.import_id)
            }) {
                if !cap.add {
                    continue;
                }
                match call("create", None, Some(e)) {
                    Ok(()) => made.push(e.id),
                    Err(p) => problem = problem.or(Some(p)),
                }
            }
            for id in made {
                let _ = self.k.forget_event(id); // Home Assistant's own copy comes back on the pull
            }
            self.k
                .state
                .household
                .ha_seen
                .insert(cap.record.clone(), Value::Object(known));
        }
        match problem {
            Some(p) => Err(p),
            None => Ok(()),
        }
    }

    fn since(&self, c: &str) -> i64 {
        self.k
            .state
            .own
            .sent
            .get(&format!("~since~{c}"))
            .and_then(Value::as_i64)
            .unwrap_or(0)
    }

    fn pull(&mut self, c: &str) -> Result<(), String> {
        for _ in 0..MAX_PAGES {
            let since = self.since(c);
            let answer = self.server.call(
                "GET",
                &format!("/api/v1/sync?c={c}&since={since}&limit=500"),
                None,
            )?;
            let changes = answer
                .get("changes")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            for ch in changes {
                match c {
                    CALENDARS => self.take_calendar(&ch),
                    EVENTS => self.take_event(&ch),
                    _ => self.take_shift(&ch),
                }
            }
            let until = answer.get("until").and_then(Value::as_i64).unwrap_or(since);
            self.k
                .state
                .own
                .sent
                .insert(format!("~since~{c}"), json!(until));
            if !(answer.get("more").and_then(Value::as_bool) == Some(true) && until > since) {
                break;
            }
        }
        Ok(())
    }

    fn take_calendar(&mut self, ch: &Value) {
        let now = self.phone.now();
        let Some(id) = ch.get("id").and_then(Value::as_str) else {
            return;
        };
        let owner = ch
            .get("owner")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let share = ch
            .get("share")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let mine = owner == self.me;
        if mine && id.starts_with(&self.prefix) {
            return; // this phone's own are made here
        }
        let data = ch.get("data").filter(|d| d.is_object());
        let deleted = ch.get("deleted").and_then(Value::as_bool) == Some(true);
        let local = self.k.state.household.mirrors.get(id).copied();
        let Some(d) = data.filter(|_| !deleted) else {
            if let Some(l) = local {
                let _ = self.k.forget_calendar(l);
                self.k.state.household.forget_server_calendar(id);
                let _ = now;
            }
            self.k.state.household.ha_seen.remove(id);
            self.k.state.household.events_seen.remove(id);
            return;
        };
        let kind = d.get("kind").and_then(Value::as_str).unwrap_or("");
        let is_link = kind == "link";
        let from_ha = kind == "ha";
        let name = d
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("Calendar")
            .to_string();
        let colour = if from_ha {
            self.k
                .state
                .settings
                .values
                .get("plenty_ha_colour")
                .and_then(Value::as_i64)
                .map(|n| n as i32)
                .unwrap_or(0xFF41_BDF5u32 as i32)
        } else {
            wire::colour_from(d)
        };
        let names = self.server.people();
        let title = if from_ha {
            format!("{name} · Home Assistant")
        } else if owner == "household" {
            format!("{name} · {}", w("cs_the_household_name"))
        } else if mine {
            format!("{name} · {}", w("cs_other_phone_suffix"))
        } else {
            let who = names
                .iter()
                .find(|(p, _)| *p == owner)
                .map(|(_, n)| n.clone())
                .unwrap_or_else(|| w("ca_someone"));
            format!("{name} · {who}")
        };
        let existing = local.and_then(|l| self.k.calendar(l).cloned());
        let last_server = self
            .k
            .state
            .household
            .server_colours
            .get(id)
            .copied()
            .unwrap_or(colour);
        let keep_colour = existing
            .as_ref()
            .map(|c| c.color != last_server)
            .unwrap_or(false);
        let cal = match existing {
            Some(mut c) => {
                c.title = title;
                if !keep_colour {
                    c.color = colour;
                }
                c
            }
            None => {
                let n = self.k.new_calendar_id();
                self.k.state.settings.set_shown(n, true);
                Calendar::new(n, &title, colour)
            }
        };
        let cid = cal.id;
        let _ = self.k.save_calendar(cal, now);
        self.k
            .state
            .household
            .server_colours
            .insert(id.to_string(), colour);
        self.k.state.household.mirrors.insert(id.to_string(), cid);
        if from_ha {
            self.k.state.household.house_caps.remove(&cid);
            let can = |k: &str| d.get(k).and_then(Value::as_bool) == Some(true);
            let caps = HaCaps {
                record: id.to_string(),
                add: can("canAdd"),
                change: can("canChange"),
                delete: can("canDelete"),
            };
            if !caps.any() {
                self.k.state.household.ha_seen.remove(id);
            }
            self.k.state.household.ha_caps.insert(cid, caps);
        } else {
            let admin = self.k.state.household.admin;
            let edit = !is_link
                && (mine
                    || (owner == "household" && admin)
                    || plenty_model::share::Share::parse(Some(&share)).right_of(&self.me)
                        == Some(plenty_model::share::Right::Edit));
            self.k.state.household.house_caps.insert(
                cid,
                HouseCaps {
                    record: id.to_string(),
                    share,
                    edit,
                    owner: if mine && !is_link {
                        String::new()
                    } else {
                        owner
                    },
                    kind: if is_link {
                        "link".into()
                    } else {
                        String::new()
                    },
                    refresh: if is_link {
                        d.get("refresh")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string()
                    } else {
                        String::new()
                    },
                },
            );
            self.k.state.household.ha_caps.remove(&cid);
        }
    }

    fn take_event(&mut self, ch: &Value) {
        let z = tz(self.phone);
        let now = self.phone.now();
        let Some(rid) = ch.get("id").and_then(Value::as_str) else {
            return;
        };
        let rev = ch.get("rev").and_then(Value::as_i64).unwrap_or(0);
        let deleted = ch.get("deleted").and_then(Value::as_bool) == Some(true);
        let own_id = rid
            .strip_prefix(&self.prefix)
            .and_then(|n| n.parse::<i64>().ok());
        let import = format!("{IMPORT_PREFIX}{rid}");
        let old_id = own_id.filter(|n| self.k.event(*n).is_some()).or_else(|| {
            self.k
                .events
                .iter()
                .find(|e| e.import_id == import)
                .map(|e| e.id)
        });
        let Some(d) = ch.get("data").filter(|d| d.is_object() && !deleted) else {
            if let Some(o) = old_id {
                let _ = self.k.forget_event(o);
            }
            self.k.state.household.forget_seen(rid);
            for v in self.k.state.household.ha_seen.values_mut() {
                if let Some(o) = v.as_object_mut() {
                    o.remove(&import);
                }
            }
            return;
        };
        let named = d
            .get("calendar")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let record = if self.k.state.household.mirrors.contains_key(&named) || named.contains('.') {
            named
        } else {
            format!("{}.{named}", rid.split('.').next().unwrap_or(""))
        };
        let own_cals: Vec<i64> = own_calendars(self.k).iter().map(|c| c.id).collect();
        let calendar = self
            .k
            .state
            .household
            .mirrors
            .get(&record)
            .copied()
            .or_else(|| {
                record
                    .strip_prefix(&self.prefix)
                    .and_then(|n| n.parse::<i64>().ok())
                    .filter(|n| own_cals.contains(n))
            });
        let Some(calendar) = calendar else { return };
        let old = old_id.and_then(|i| self.k.event(i).cloned());
        if let (Some(o), Some((p, _))) = (&old, self.k.state.household.seen(&record, rid)) {
            if !wire::print_matches(&p, &wire::sync_parts(o)) {
                return; // changed here and not sent yet: this phone's change goes up next
            }
        }
        let import_id = match (&old, own_id) {
            (Some(o), Some(_)) => o.import_id.clone(),
            _ => import.clone(),
        };
        let mut e = wire::event_from(d, calendar, &import_id, now, &z);
        match &old {
            Some(o) => {
                e.id = o.id;
                e.source = o.source.clone();
                e.color = o.color;
                e.repetition_exceptions = o.repetition_exceptions.clone();
                e.attendees = o.attendees.clone();
            }
            None => e.id = self.k.new_event_id(),
        }
        let changed = old
            .as_ref()
            .map(|o| {
                wire::sync_print(o) != wire::sync_print(&e)
                    || o.calendar != e.calendar
                    || o.shift != e.shift
            })
            .unwrap_or(true);
        if changed {
            let _ = self.k.save_event(e.clone(), now);
        }
        self.k
            .state
            .household
            .note_seen(&record, rid, &wire::sync_print(&e), rev);
        if let Some(o) = self
            .k
            .state
            .household
            .ha_seen
            .get_mut(&record)
            .and_then(Value::as_object_mut)
        {
            o.insert(import, json!(wire::print_of(&wire::ha_parts(&e))));
        }
    }

    fn push_shifts(&mut self) -> Result<(), String> {
        if !self.k.state.household.collections.contains(SHIFTS) {
            return Ok(());
        }
        let mut changes = Vec::new();
        let mut keys = Vec::new();
        let shifts = self.k.shifts.clone();
        for (i, s) in shifts.iter().enumerate() {
            let id = format!("{}shift.{}", self.prefix, s.id);
            let mut data = s.to_json();
            crate::put(&mut data, "order", json!(i));
            let h = hash(&data);
            let sent = self
                .k
                .state
                .own
                .sent
                .get(&id)
                .cloned()
                .unwrap_or(Value::Null);
            if sent.get(1).and_then(Value::as_str) == Some(h.as_str()) {
                continue;
            }
            let base = sent.get(0).and_then(Value::as_i64).unwrap_or(0);
            changes.push((
                json!({"c": SHIFTS, "id": id, "base": base, "data": data, "share": "private"}),
                s.name.clone(),
            ));
            keys.push((id, h));
        }
        let present: Vec<String> = shifts
            .iter()
            .map(|s| format!("{}shift.{}", self.prefix, s.id))
            .collect();
        let gone: Vec<(String, i64)> = self
            .k
            .state
            .own
            .sent
            .iter()
            .filter(|(id, _)| {
                id.contains(".shift.") || id.starts_with(&format!("{}shift.", self.prefix))
            })
            .filter(|(id, _)| !present.contains(id))
            .map(|(id, v)| (id.clone(), v.get(0).and_then(Value::as_i64).unwrap_or(0)))
            .collect();
        for (id, base) in gone {
            changes.push((
                json!({"c": SHIFTS, "id": id, "base": base, "deleted": true}),
                String::new(),
            ));
            keys.push((id, String::new()));
        }
        let res = self.send(changes)?;
        for ((id, h), r) in keys.into_iter().zip(res) {
            if r.get("ok").and_then(Value::as_bool) == Some(true) {
                if h.is_empty() {
                    self.k.state.own.sent.remove(&id);
                } else {
                    self.k.state.own.sent.insert(
                        id,
                        json!([r.get("rev").and_then(Value::as_i64).unwrap_or(0), h]),
                    );
                }
            }
        }
        Ok(())
    }

    fn take_shift(&mut self, ch: &Value) {
        let owner = ch.get("owner").and_then(Value::as_str).unwrap_or("");
        let Some(id) = ch.get("id").and_then(Value::as_str) else {
            return;
        };
        if owner != self.me || id.starts_with(&self.prefix) {
            return;
        }
        let deleted = ch.get("deleted").and_then(Value::as_bool) == Some(true);
        let Some(s) = ch.get("data").and_then(calendar::shifts::Shift::from_json) else {
            return;
        };
        let mut list = self.k.shifts.clone();
        list.retain(|x| x.id != s.id);
        if !deleted && list.len() < calendar::shifts::MAX {
            list.push(s);
        }
        let _ = self.k.save_shifts(list, self.phone.now());
    }
}

/// One round. Returns the problem to show (the first thing the server didn't keep, by name), or None.
pub fn round(
    k: &mut Kept,
    phone: &dyn Phone,
    server: &dyn Server,
) -> Result<Option<String>, String> {
    let (Some(me), Some(device)) = (server.person(), server.device()) else {
        return Ok(None);
    };
    if let Some(h) = server.hello() {
        k.state.household.admin =
            h.pointer("/you/person/admin").and_then(Value::as_bool) == Some(true);
        k.state.household.features = h
            .get("features")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();
        k.state.household.collections = h
            .get("collections")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|x| {
                        x.as_str()
                            .or_else(|| x.get("name").and_then(Value::as_str))
                            .map(str::to_string)
                    })
                    .collect()
            })
            .unwrap_or_default();
    }
    let mut r = Round {
        k,
        phone,
        server,
        me,
        prefix: wire::prefix_of(&device),
        refused: Vec::new(),
    };
    if !r.k.state.own.send_events {
        r.k.state.own.last_sync = phone.now();
        return Ok(None);
    }
    r.push_calendars()?;
    let ha = r.send_ha();
    r.send_events()?;
    r.push_shifts()?;
    r.pull(CALENDARS)?;
    r.pull(EVENTS)?;
    if r.k.state.household.collections.contains(SHIFTS) {
        r.pull(SHIFTS)?;
    }
    r.k.state.own.last_sync = phone.now();
    let refused = std::mem::take(&mut r.refused);
    let _ = r.k.save_state();
    ha?;
    Ok(summary(&refused))
}

/// After leaving the server: others' calendars go from this phone (0.20.4's `forget`).
pub fn forget(k: &mut Kept, phone: &dyn Phone) {
    let ids: Vec<i64> = k.state.household.mirror_ids().into_iter().collect();
    for id in ids {
        let _ = k.forget_calendar(id);
    }
    let _ = phone.now();
    let h = &mut k.state.household;
    h.mirrors.clear();
    h.ha_caps.clear();
    h.ha_seen.clear();
    h.house_caps.clear();
    h.server_colours.clear();
    h.events_seen.clear();
    k.state
        .own
        .sent
        .retain(|key, _| !key.starts_with("~since~"));
    let _ = k.save_state();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::phone::fake::Fake;
    use std::cell::RefCell;

    struct Fs {
        sent: RefCell<Vec<Value>>,
        pull: Vec<Value>,
    }

    impl Server for Fs {
        fn call(&self, method: &str, path: &str, body: Option<&Value>) -> Result<Value, String> {
            if method == "POST" {
                let b = body.cloned().unwrap_or(Value::Null);
                let n = b["changes"].as_array().map(|a| a.len()).unwrap_or(0);
                self.sent.borrow_mut().push(b);
                return Ok(
                    json!({"results": (0..n).map(|i| json!({"ok": true, "rev": i + 10})).collect::<Vec<_>>()}),
                );
            }
            if path.contains("c=calendars") {
                return Ok(json!({"changes": [self.pull[0].clone()], "until": 5}));
            }
            if path.contains("c=events") {
                return Ok(json!({"changes": [self.pull[1].clone()], "until": 5}));
            }
            Ok(json!({"changes": [], "until": 0}))
        }
        fn person(&self) -> Option<String> {
            Some("me".into())
        }
        fn device(&self) -> Option<String> {
            Some("dev000000000xyz".into())
        }
        fn people(&self) -> Vec<(String, String)> {
            vec![("p2".into(), "Sam".into())]
        }
    }

    #[test]
    fn a_round_sends_and_takes_and_a_second_sends_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let phone = Fake::new(dir.path().to_path_buf());
        let mut k = Kept::open(&phone).unwrap();
        k.ensure_first_calendar(1).unwrap();
        let mut e = Event::new();
        e.id = 7;
        e.title = "Dentist".into();
        e.start_ts = 1_797_204_600;
        e.end_ts = e.start_ts + 1800;
        k.save_event(e, 1).unwrap();
        let s = Fs {
            sent: RefCell::new(Vec::new()),
            pull: vec![
                json!({"id": "p2dev.3", "owner": "p2", "share": "people:me=view", "rev": 3, "data": {"name": "Footy", "color": "#FF0000", "kind": "own"}}),
                json!({"id": "p2dev.30", "owner": "p2", "rev": 4, "data": {"calendar": "p2dev.3", "title": "Game", "start": 1_797_300_000_000i64, "end": 1_797_303_600_000i64, "allDay": false}}),
            ],
        };
        assert_eq!(round(&mut k, &phone, &s).unwrap(), None);
        let first = s.sent.borrow().clone();
        assert_eq!(first.len(), 2); // the calendar, then its event
        assert_eq!(first[1]["changes"][0]["id"], json!("dev000000000.7"));
        let mirror = k
            .calendars
            .iter()
            .find(|c| c.title == "Footy · Sam")
            .unwrap()
            .id;
        assert_eq!(k.events.iter().filter(|e| e.calendar == mirror).count(), 1);
        assert!(k
            .state
            .household
            .why_not(Some(mirror), Some(mirror))
            .is_some());
        round(&mut k, &phone, &s).unwrap();
        assert_eq!(s.sent.borrow().len(), 2);
    }
}
