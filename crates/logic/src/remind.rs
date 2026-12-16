//! Reminders (handover §8.1): the event's title, time and place; a tap opens event details; Snooze (the same time,
//! or asks, per the setting); tasks add Mark as done. Planned with Plenty Core's reminders (exact alarms, set again
//! after a restart, an update or a clock change), the soonest [`plenty_shell::remind::MAX`] at once, on 0.20.4's
//! own channels (`simple_calendar_<last channel>_<stream>_<calendar>`, one per calendar), so Android's per-calendar
//! sound and importance choices stay.

use calendar::repeat;
use plenty_shell::remind::{Button, Reminder, MAX};

use crate::keep::Kept;
use crate::phone::{now_secs, tz, Phone};
use crate::views;
use crate::{fill, w};

/// How far ahead reminders are planned (a week; the plan is made again at every change and when one goes off).
pub const AHEAD_SECS: i64 = 8 * 86_400;

/// 0.20.4's channel for a calendar's reminders.
pub fn channel(k: &Kept, calendar: i64) -> String {
    format!(
        "simple_calendar_{}_{}_{}",
        k.state.settings.int("last_reminder_channel_ID"),
        k.state.settings.int("reminder_audio_stream"),
        calendar
    )
}

/// A reminder's id: the event, the time and the minutes before.
pub fn id_of(event: i64, start: i64, minutes: i32) -> String {
    format!("ev:{event}:{start}:{minutes}")
}

/// Reads a reminder's (or button's) id back: (event, start).
pub fn parse_id(id: &str) -> Option<(i64, i64)> {
    let mut p = id.split(':').skip(1);
    Some((p.next()?.parse().ok()?, p.next()?.parse().ok()?))
}

/// The notification number of an event's reminder at `start` (to take it away after Snooze).
pub fn note_for(event: i64, start: i64) -> i32 {
    note_of(&format!("{event}:{start}"))
}

/// Snooze's choices (minutes), as 0.20.4's picker offered them.
pub const SNOOZE_CHOICES: [i64; 7] = [5, 10, 15, 20, 30, 60, 1440];

fn note_of(id: &str) -> i32 {
    // Java's hash code, as the shell's other apps use for notification numbers
    id.encode_utf16()
        .fold(0i32, |h, c| h.wrapping_mul(31).wrapping_add(i32::from(c)))
}

/// The whole plan from now on: every reminder of every event (the phone accounts' too) and every snoozed one.
pub fn plan(
    k: &Kept,
    phone: &dyn Phone,
    accounts: &(Vec<calendar::model::Calendar>, Vec<calendar::model::Event>),
) -> Vec<Reminder> {
    let z = tz(phone);
    let now = now_secs(phone);
    // the clock the person sees: their Format choice, else the phone's
    let h24 = match k.state.shared.region.hours.as_str() {
        "24" => true,
        "12" => false,
        _ => phone.clock_24().unwrap_or(false),
    };
    let src = views::source(k, accounts);
    let mut out = Vec::new();
    for e in src.events.iter().filter(|e| !e.reminders().is_empty()) {
        let longest = e
            .reminders()
            .iter()
            .map(|r| i64::from(r.minutes.max(0)))
            .max()
            .unwrap_or(0)
            * 60;
        for o in repeat::occurrences(e, now, now + AHEAD_SECS + longest, &z) {
            if e.is_task() && repeat::ticked(e, o.start, &k.ticked) {
                continue;
            }
            for r in e.reminders() {
                if r.kind != calendar::model::REMINDER_NOTIFICATION {
                    continue;
                }
                let at = o.start - i64::from(r.minutes) * 60;
                if at <= now || at > now + AHEAD_SECS {
                    continue;
                }
                let id = id_of(e.id, o.start, r.minutes);
                if k.state.shown.contains(&id) {
                    continue;
                }
                out.push(reminder_for(k, e, o.start, at, &id, h24, &z));
            }
        }
    }
    for (event, start, at) in &k.state.snoozed {
        if let Some(e) = src.events.iter().find(|e| e.id == *event) {
            if *at > phone.now() {
                let id = format!("sn:{event}:{start}");
                out.push(reminder_for(k, e, *start, at / 1000, &id, h24, &z));
            }
        }
    }
    out.sort_by_key(|r| r.at);
    out.truncate(MAX);
    out
}

fn reminder_for(
    k: &Kept,
    e: &calendar::model::Event,
    start: i64,
    at: i64,
    id: &str,
    h24: bool,
    z: &jiff::tz::TimeZone,
) -> Reminder {
    let mut r = Reminder::new(id, at * 1000, note_of(&format!("{}:{start}", e.id)));
    r.title = e.title.clone();
    let when = calendar::format::when(
        e,
        start,
        start + (e.end_ts - e.start_ts),
        h24,
        z,
        crate::phone::today_year(z, at),
    );
    r.text = if e.location.is_empty() {
        when
    } else {
        fill("ca_reminder_text", &[&when, &e.location])
    };
    r.channel = channel(k, e.calendar);
    r.open = format!("event:{}:{start}", e.id);
    let snooze_id = format!("snooze:{}:{start}", e.id);
    // Always snooze the same time: straight from the notification; otherwise the app opens with the picker
    let mut buttons = vec![if k.state.settings.on("use_same_snooze") {
        Button::new(&snooze_id, &w("ca_snooze"))
    } else {
        Button::opens(&snooze_id, &w("ca_snooze"), &snooze_id)
    }];
    if e.is_task() {
        buttons.push(Button::new(
            &format!("done:{}:{start}", e.id),
            &w("ca_mark_done"),
        ));
    }
    r.buttons = buttons;
    r
}

/// Snoozes a reminder for `minutes`.
pub fn snooze(k: &mut Kept, phone: &dyn Phone, event: i64, start: i64, minutes: i64) {
    k.state
        .snoozed
        .retain(|(e, s, _)| !(*e == event && *s == start));
    k.state
        .snoozed
        .push((event, start, phone.now() + minutes.max(1) * 60_000));
    let _ = k.save_state();
}

/// A reminder went off: never again (and old ones are forgotten).
pub fn shown(k: &mut Kept, phone: &dyn Phone, id: &str) {
    if !k.state.shown.iter().any(|x| x == id) {
        k.state.shown.push(id.to_string());
    }
    let now = now_secs(phone);
    k.state.shown.retain(|x| {
        parse_id(x)
            .map(|(_, s)| s > now - 2 * 86_400)
            .unwrap_or(false)
    });
    let ms = phone.now();
    k.state.snoozed.retain(|(_, _, at)| *at > ms);
    let _ = k.save_state();
}

/// Makes every calendar's channel (named after the calendar, as 0.20.4).
/// Each on the stream chosen in Plays as, vibrating or not, as 0.20.4 made them; channels of older choices go.
pub fn make_channels(k: &Kept, phone: &dyn Phone) {
    let stream = k.state.settings.int("reminder_audio_stream");
    let vibrate = k.state.settings.on("vibrate");
    let mut keep = Vec::new();
    for c in &k.calendars {
        let id = channel(k, c.id);
        phone.reminder_channel(&id, &c.shown(), stream, vibrate, c.color);
        keep.push(id);
    }
    phone.tidy_channels(CHANNEL_PREFIX, &keep);
}

/// The start of every reminder channel's id.
pub const CHANNEL_PREFIX: &str = "simple_calendar_";

/// A new Plays as or Vibrate choice: Android keeps a channel's sound as first made, so the channels get new ids (as
/// 0.20.4 did).
pub fn new_channels(k: &mut Kept) {
    let n = k.state.settings.int("last_reminder_channel_ID");
    k.state
        .settings
        .set("last_reminder_channel_ID", serde_json::json!(n + 1));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::phone::fake::Fake;

    #[test]
    fn plans_the_next_reminders() {
        let dir = tempfile::tempdir().unwrap();
        let phone = Fake::new(dir.path().to_path_buf());
        let mut k = Kept::open(&phone).unwrap();
        k.ensure_first_calendar(1).unwrap();
        let mut e = calendar::model::Event::new();
        e.id = 4;
        e.title = "Dentist".into();
        e.start_ts = 1_797_204_600 + 3600;
        e.end_ts = e.start_ts + 1800;
        e.reminder_minutes = [10, 60 * 24, -1];
        k.save_event(e, 1).unwrap();
        let p = plan(&k, &phone, &(Vec::new(), Vec::new()));
        assert_eq!(p.len(), 1); // the day-before one has gone by
        assert_eq!(p[0].at, (1_797_204_600 + 3000) * 1000);
        assert!(p[0].channel.starts_with("simple_calendar_0_5_1"));
        assert_eq!(parse_id(&p[0].id), Some((4, 1_797_208_200)));
        shown(&mut k, &phone, &p[0].id);
        assert!(plan(&k, &phone, &(Vec::new(), Vec::new())).is_empty());
    }
}
