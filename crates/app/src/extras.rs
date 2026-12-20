//! What part A2 of the rewrite added to the screens (handover §5, §7.3, §8): the three widgets' set-up screens, the
//! event form's full time zone list, Link for any calendar app, Print through Android's print screen, and the snooze
//! picker a reminder opens when "Always snooze the same time" is off. Each is one of Calendar's own pages (screen
//! 14, `screens::show_page`), with what it needs kept here on the screen's thread.

use std::cell::RefCell;

use calendar_logic::{fill, w};
use serde_json::Value;
use slint::{Color, ComponentHandle, ModelRc, SharedString, VecModel};

use crate::{choose, confirm, push, say, AppPhone, CalendarWindow, PRow, Place, Ui};

/// What the server said about a calendar's link: the link, none, or why it couldn't say.
type Answer = Result<Option<Value>, String>;

/// What these pages remember while they're open.
#[derive(Default)]
struct Here {
    /// The widget being set up: its number and its provider.
    widget: Option<(i32, String)>,
    /// Link for any calendar app: the calendar, and what the server last said (None: still asking).
    feed: Option<(i64, Option<Answer>)>,
    /// The reminder being snoozed: (event, start).
    snooze: Option<(i64, i64)>,
}

thread_local! {
    static HERE: RefCell<Here> = RefCell::new(Here::default());
}

fn here<R>(f: impl FnOnce(&mut Here) -> R) -> R {
    HERE.with(|h| f(&mut h.borrow_mut()))
}

fn prow(kind: i32, label: &str, line: &str) -> PRow {
    PRow {
        kind,
        label: label.into(),
        line: line.into(),
        value: SharedString::new(),
        colour: Color::default(),
        on: false,
        danger: false,
        has_more: false,
        info: SharedString::new(),
        ink: Color::default(),
    }
}

fn frame(win: &CalendarWindow, title: &str, searchable: bool, hint: &str, main: &str) {
    win.set_page_title(title.into());
    win.set_page_searchable(searchable);
    win.set_page_search_hint(hint.into());
    win.set_page_has_more(false);
    win.set_page_main(main.into());
    win.set_page_empty(SharedString::new());
}

fn show(win: &CalendarWindow, st: &mut Ui, rows: Vec<PRow>, keys: Vec<String>) {
    st.v.rows = keys;
    win.set_page_rows(ModelRc::new(VecModel::from(rows)));
    win.set_screen(14);
}

/// Shows one of these pages. True when `key` was one.
pub(crate) fn show_page(
    win: &CalendarWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    key: &str,
) -> bool {
    match key {
        "widget" => show_widget(win, st),
        "zones" => show_zones(win, st),
        "feed" => show_feed(win, st, phone),
        _ => return false,
    }
    true
}

// ---------------------------------------------------------------- the widgets' set-up screens

fn alpha_words(a: Option<i64>) -> String {
    match a {
        None => w("plenty_core_widget_style"),
        Some(100) => w("ca_widget_solid"),
        Some(0) => w("ca_widget_clear"),
        Some(n) => format!("{n}%"),
    }
}

fn period_words(p: i64) -> String {
    w(match p {
        -1 => "ca_widget_today",
        n if n <= 7 * 86_400 => "ca_widget_week",
        n if n <= 31 * 86_400 => "ca_widget_month_ahead",
        n if n <= 92 * 86_400 => "ca_widget_three_months",
        _ => "ca_widget_year",
    })
}

/// A widget being placed (the home screen opened `widget_setup:<id>`): its set-up screen.
pub(crate) fn open_widget_setup(win: &CalendarWindow, st: &mut Ui, phone: &dyn AppPhone, id: i32) {
    let provider = phone.widget_provider(id);
    here(|h| h.widget = Some((id, provider)));
    crate::to_views(win, st, phone);
    push(st, Place::Page("widget".into()));
    show_widget(win, st);
}

fn show_widget(win: &CalendarWindow, st: &mut Ui) {
    let Some((id, provider)) = here(|h| h.widget.clone()) else {
        return;
    };
    let t = st.t();
    let kind = if provider.ends_with("MyWidgetListProvider") {
        w("ca_widget_list")
    } else if provider.ends_with("MyWidgetDateProvider") {
        w("ca_widget_date")
    } else {
        w("ca_widget_month")
    };
    let mut rows = vec![prow(2, &kind, "")];
    let mut keys = vec![String::new()];
    let mut r = prow(
        3,
        &w("ca_widget_background"),
        &w("ca_widget_background_info"),
    );
    r.value =
        alpha_words(calendar_logic::widgets::setting(&t, id, "alpha").and_then(|v| v.as_i64()))
            .into();
    rows.push(r);
    keys.push("wset_alpha".into());
    if provider.ends_with("MyWidgetListProvider") {
        let mut r = prow(3, &w("ca_widget_shows"), "");
        r.value = period_words(calendar_logic::widgets::period(&t, id)).into();
        rows.push(r);
        keys.push("wset_period".into());
        let mut r = prow(5, &w("ca_widget_header"), "");
        r.on = calendar_logic::widgets::header(&t, id);
        rows.push(r);
        keys.push("wset_header".into());
    }
    drop(t);
    frame(
        win,
        &w("ca_widget_setup_title"),
        false,
        "",
        &w("ca_widget_done"),
    );
    show(win, st, rows, keys);
}

fn widget_done(win: &CalendarWindow, st: &mut Ui, phone: &dyn AppPhone) {
    here(|h| h.widget = None);
    phone.widgets_changed();
    crate::go_back(win, st, phone);
    phone.done_setting_up();
}

// ---------------------------------------------------------------- the time zone list

/// The event form's Time zone row: the full list (jiff's bundled database), searchable.
pub(crate) fn open_zones(win: &CalendarWindow, st: &mut Ui) {
    st.v.page_search.clear();
    win.set_page_search(SharedString::new());
    push(st, Place::Page("zones".into()));
    show_zones(win, st);
}

fn show_zones(win: &CalendarWindow, st: &mut Ui) {
    let q = st.v.page_search.trim().to_lowercase();
    let chosen =
        st.v.form
            .as_ref()
            .map(|f| f.e.time_zone.clone())
            .unwrap_or_default();
    let mut rows = Vec::new();
    let mut keys = Vec::new();
    if q.is_empty() {
        let mut r = prow(3, &w("ca_zone_phone"), "");
        if chosen.is_empty() {
            r.value = w("ca_zone_chosen").into();
        }
        rows.push(r);
        keys.push("zone:".to_string());
    }
    for z in calendar::time::all_zones() {
        let label = calendar::time::zone_label(&z);
        if !q.is_empty() && !label.to_lowercase().contains(&q) && !z.to_lowercase().contains(&q) {
            continue;
        }
        let mut r = prow(3, &label, "");
        if z == chosen {
            r.value = w("ca_zone_chosen").into();
        }
        rows.push(r);
        keys.push(format!("zone:{z}"));
    }
    frame(win, &w("ca_time_zone"), true, &w("ca_zone_search"), "");
    show(win, st, rows, keys);
}

fn back_to_form(win: &CalendarWindow, st: &mut Ui, phone: &dyn AppPhone) {
    st.v.page_search.clear();
    st.here = st.places.pop().unwrap_or(Place::Views);
    crate::screens::show_form(win, st, phone);
    win.set_screen(12);
}

// ---------------------------------------------------------------- Link for any calendar app

/// Whether a calendar can have a link for any calendar app: one of yours on the server.
pub(crate) fn feed_possible(st: &Ui, phone: &dyn AppPhone, id: i64) -> bool {
    if !Ui::joined(phone) {
        return false;
    }
    let t = st.t();
    calendar_logic::connect::own_calendars(&t)
        .iter()
        .any(|c| c.id == id)
}

fn record_of(st: &Ui, phone: &dyn AppPhone, id: i64) -> Option<String> {
    let prefix = phone.client().and_then(|c| c.prefix())?;
    st.t().state.household.record_of(id, &prefix)
}

/// Opens Link for any calendar app for a calendar, asking the server what link it has.
pub(crate) fn open_feed(win: &CalendarWindow, st: &mut Ui, phone: &dyn AppPhone, id: i64) {
    here(|h| h.feed = Some((id, None)));
    push(st, Place::Page("feed".into()));
    show_feed(win, st, phone);
    ask_feed(win, st, phone, "GET", None);
}

fn ask_feed(
    win: &CalendarWindow,
    st: &Ui,
    phone: &dyn AppPhone,
    method: &str,
    body: Option<Value>,
) {
    let Some((id, _)) = here(|h| h.feed.clone()) else {
        return;
    };
    let (Some(c), Some(record)) = (phone.client(), record_of(st, phone, id)) else {
        here(|h| h.feed = Some((id, Some(Err(w("ca_feed_none"))))));
        return;
    };
    let path = format!("/api/v1/feeds/calendars/{record}");
    let method = method.to_string();
    let weak = win.as_weak();
    std::thread::spawn(move || {
        let r = c
            .call(&method, &path, body.as_ref())
            .map(|v| {
                // turned off, or never made: no link
                v.get("url")
                    .or_else(|| v.get("token"))
                    .and_then(Value::as_str)
                    .filter(|_| method != "DELETE")
                    .map(|_| v.clone())
            })
            .map_err(|e| e.message);
        let off = method == "DELETE" && r.is_ok();
        let _ = slint::invoke_from_event_loop(move || {
            here(|h| {
                if let Some((fid, _)) = &h.feed {
                    if *fid == id {
                        h.feed = Some((id, Some(r)));
                    }
                }
            });
            if let Some(win) = weak.upgrade() {
                if off {
                    win.set_message(w("cs_link_is_off").into());
                }
                win.invoke_tick();
            }
        });
    });
}

fn note_row(rows: &mut Vec<PRow>, keys: &mut Vec<String>, text: &str) {
    rows.push(prow(2, text, ""));
    keys.push(String::new());
}

fn show_feed(win: &CalendarWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some((id, got)) = here(|h| h.feed.clone()) else {
        return;
    };
    let mut rows = Vec::new();
    let mut keys = Vec::new();
    let name = st.t().calendar(id).map(|c| c.shown()).unwrap_or_default();
    match got {
        None => note_row(&mut rows, &mut keys, &w("cs_link_getting")),
        Some(Err(e)) => note_row(&mut rows, &mut keys, &e),
        Some(Ok(None)) => {
            note_row(&mut rows, &mut keys, &w("cs_link_explain"));
            rows.push(prow(3, &w("cs_link_make"), ""));
            keys.push("feed_make".into());
        }
        Some(Ok(Some(link))) => {
            let url = link.get("url").and_then(Value::as_str).unwrap_or("");
            note_row(&mut rows, &mut keys, &w("cs_link_explain_short"));
            rows.push(prow(2, url, ""));
            keys.push(String::new());
            let outside = match link.get("outside") {
                Some(Value::Bool(b)) => *b,
                Some(Value::String(s)) => s == "true",
                _ => false,
            };
            if !outside {
                note_row(&mut rows, &mut keys, &w("cs_link_home_only"));
            }
            let expires = link.get("expires").and_then(|v| match v {
                Value::Number(n) => n.as_i64(),
                Value::String(s) => s.parse::<i64>().ok(),
                _ => None,
            });
            if let Some(ms) = expires {
                let d = calendar::time::date_of(ms / 1000, &calendar_logic::phone::tz(phone));
                note_row(
                    &mut rows,
                    &mut keys,
                    &fill("cs_link_until", &[&calendar::format::day_long(d, 0)]),
                );
            }
            for (label, key, danger) in [
                ("cs_link_copy", "feed_copy", false),
                ("cs_link_send", "feed_send", false),
                ("cs_link_new", "feed_new", false),
                ("cs_link_off", "feed_off", true),
            ] {
                let mut r = prow(3, &w(label), "");
                r.danger = danger;
                rows.push(r);
                keys.push(key.into());
            }
        }
    }
    let title = if name.is_empty() {
        w("cs_link_title")
    } else {
        format!("{} · {name}", w("cs_link_title"))
    };
    frame(win, &title, false, "", "");
    show(win, st, rows, keys);
}

fn feed_url() -> Option<String> {
    here(|h| match &h.feed {
        Some((_, Some(Ok(Some(v))))) => v.get("url").and_then(Value::as_str).map(str::to_string),
        _ => None,
    })
}

/// How long a new link works (when the server can end links), then makes it.
fn how_long(win: &CalendarWindow, st: &mut Ui, phone: &dyn AppPhone, renew: bool) {
    let can_end = st
        .t()
        .state
        .household
        .features
        .contains(calendar::wire::FEATURE_FEED_EXPIRY);
    let what = if renew {
        "feed_days_renew"
    } else {
        "feed_days"
    };
    if !can_end {
        let body = if renew {
            serde_json::json!({"renew": true})
        } else {
            serde_json::json!({})
        };
        asking_again();
        show_feed(win, st, phone);
        ask_feed(win, st, phone, "POST", Some(body));
        return;
    }
    let options = [
        (0, "cs_link_never"),
        (1, "cs_link_1_day"),
        (7, "cs_link_7_days"),
        (30, "cs_link_30_days"),
        (90, "cs_link_90_days"),
        (365, "cs_link_1_year"),
    ]
    .iter()
    .map(|(d, k)| (d.to_string(), w(k)))
    .collect();
    choose(win, st, what, &w("cs_link_how_long"), options, "0");
}

/// The link is being asked for again (made, renewed or turned off).
fn asking_again() {
    here(|h| {
        if let Some((id, _)) = h.feed {
            h.feed = Some((id, None));
        }
    });
}

// ---------------------------------------------------------------- Print

/// Print: the view on screen as a PDF through Android's print screen.
pub(crate) fn print(win: &CalendarWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let title = {
        let p = win.get_period_spoken().to_string();
        if p.is_empty() {
            w("ca_print_title")
        } else {
            p
        }
    };
    let h24 = st.region(phone).use_24_hour();
    let z = calendar_logic::phone::tz(phone);
    let r = calendar_logic::print::pdf(&title, &st.v.occ, &z, h24)
        .and_then(|pdf| phone.print_pdf(&title, &pdf));
    if let Err(e) = r {
        say(win, Some(e));
    }
}

// ---------------------------------------------------------------- Snooze

/// A reminder's Snooze when "Always snooze the same time" is off: the app opens with the picker.
pub(crate) fn open_snooze(win: &CalendarWindow, st: &mut Ui, phone: &dyn AppPhone, place: &str) {
    let mut p = place.split(':');
    let event = p.next().and_then(|x| x.parse::<i64>().ok()).unwrap_or(0);
    let start = p.next().and_then(|x| x.parse::<i64>().ok()).unwrap_or(0);
    here(|h| h.snooze = Some((event, start)));
    crate::to_views(win, st, phone);
    let last = st.t().state.settings.int("snooze_delay");
    let options = calendar_logic::remind::SNOOZE_CHOICES
        .iter()
        .map(|m| (m.to_string(), calendar::format::duration(*m)))
        .collect();
    choose(
        win,
        st,
        "snooze",
        &w("ca_snooze_for"),
        options,
        &last.to_string(),
    );
}

// ---------------------------------------------------------------- taps and answers

/// A row tapped (or toggled) on one of these pages. True when it was one of theirs.
pub(crate) fn page_tapped(
    win: &CalendarWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    key: &str,
    toggled: Option<bool>,
) -> bool {
    if let Some(z) = key.strip_prefix("zone:") {
        if let Some(f) = st.v.form.as_mut() {
            f.e.time_zone = z.to_string();
        }
        back_to_form(win, st, phone);
        return true;
    }
    let widget = here(|h| h.widget.clone()).map(|(id, _)| id);
    match key {
        "wset_alpha" => {
            let now = widget
                .and_then(|id| calendar_logic::widgets::setting(&st.t(), id, "alpha"))
                .and_then(|v| v.as_i64())
                .map(|a| a.to_string())
                .unwrap_or_default();
            let options = calendar_logic::widgets::ALPHAS
                .iter()
                .map(|a| (a.to_string(), alpha_words(Some(*a))))
                .collect();
            choose(
                win,
                st,
                "wset_alpha",
                &w("ca_widget_background"),
                options,
                &now,
            );
        }
        "wset_period" => {
            let now = widget
                .map(|id| calendar_logic::widgets::period(&st.t(), id))
                .unwrap_or(-1);
            let options = calendar_logic::widgets::PERIODS
                .iter()
                .map(|p| (p.to_string(), period_words(*p)))
                .collect();
            choose(
                win,
                st,
                "wset_period",
                &w("ca_widget_shows"),
                options,
                &now.to_string(),
            );
        }
        "wset_header" => {
            if let Some(id) = widget {
                let on = toggled.unwrap_or_else(|| !calendar_logic::widgets::header(&st.t(), id));
                calendar_logic::widgets::set(&mut st.t(), id, "header", Value::Bool(on));
                phone.widgets_changed();
            }
            show_widget(win, st);
        }
        "feed_make" => how_long(win, st, phone, false),
        "feed_copy" => {
            if let Some(url) = feed_url() {
                phone.copy(&url);
                say(win, Some(w("cs_link_copied")));
            }
        }
        "feed_send" => {
            if let Some(url) = feed_url() {
                phone.share_text(&w("cs_link_send"), &url);
            }
        }
        "feed_new" => confirm(
            win,
            st,
            "feed_new",
            &w("cs_link_new"),
            &w("cs_link_new_info"),
            &w("cs_link_new"),
            &w("cancel"),
            false,
        ),
        "feed_off" => confirm(
            win,
            st,
            "feed_off",
            &w("cs_link_off"),
            &w("cs_link_off_info"),
            &w("cs_link_off"),
            &w("cancel"),
            true,
        ),
        _ => return false,
    }
    true
}

/// The page's Back. True when it was one of these pages.
pub(crate) fn page_back(win: &CalendarWindow, st: &mut Ui, phone: &dyn AppPhone) -> bool {
    match st.here.clone() {
        Place::Page(k) if k == "zones" => back_to_form(win, st, phone),
        Place::Page(k) if k == "widget" => widget_done(win, st, phone),
        Place::Page(k) if k == "feed" => {
            here(|h| h.feed = None);
            crate::go_back(win, st, phone);
        }
        _ => return false,
    }
    true
}

/// The page's main button. True when it was one of these pages.
pub(crate) fn main_pressed(win: &CalendarWindow, st: &mut Ui, phone: &dyn AppPhone) -> bool {
    match st.here.clone() {
        Place::Page(k) if k == "widget" => widget_done(win, st, phone),
        _ => return false,
    }
    true
}

/// A choice made. True when it was one of these.
pub(crate) fn chose(
    win: &CalendarWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    v: &str,
) -> bool {
    let widget = here(|h| h.widget.clone()).map(|(id, _)| id);
    match what {
        "wset_alpha" | "wset_period" => {
            if let (Some(id), Ok(n)) = (widget, v.parse::<i64>()) {
                let key = if what == "wset_alpha" {
                    "alpha"
                } else {
                    "period"
                };
                calendar_logic::widgets::set(&mut st.t(), id, key, serde_json::json!(n));
                phone.widgets_changed();
            }
            show_widget(win, st);
        }
        "feed_days" | "feed_days_renew" => {
            let days: i64 = v.parse().unwrap_or(0);
            let body = if what == "feed_days_renew" {
                serde_json::json!({ "expiresDays": days, "renew": true })
            } else {
                serde_json::json!({ "expiresDays": days })
            };
            asking_again();
            show_feed(win, st, phone);
            ask_feed(win, st, phone, "POST", Some(body));
        }
        "snooze" => {
            let minutes: i64 = v.parse().unwrap_or(10);
            if let Some((event, start)) = here(|h| h.snooze.take()) {
                {
                    let mut t = st.t();
                    t.state
                        .settings
                        .set("snooze_delay", serde_json::json!(minutes));
                    calendar_logic::remind::snooze(&mut t, phone, event, start, minutes);
                }
                phone.cancel_note(calendar_logic::remind::note_for(event, start));
                crate::changed(st, phone);
                say(
                    win,
                    Some(fill("ca_snoozed", &[&calendar::format::duration(minutes)])),
                );
            }
        }
        _ => return false,
    }
    true
}

/// A confirm dialog's main button. True when it was one of these.
pub(crate) fn confirmed(
    win: &CalendarWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
) -> bool {
    match what {
        "feed_new" => how_long(win, st, phone, true),
        "feed_off" => {
            asking_again();
            show_feed(win, st, phone);
            ask_feed(win, st, phone, "DELETE", None);
        }
        _ => return false,
    }
    true
}
