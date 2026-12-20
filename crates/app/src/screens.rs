//! Calendar's screens (handover §5): Month and Month with the day, Week, Day, Agenda, Year, search, the bar of actions
//! and its three menus; the Calendars screen with New calendar, Edit, linked calendars and Show in other apps; event
//! details; the event and task form (one pinned Save, "Save your changes?" on leaving); Add shifts and the shift form;
//! Calendar's own pages (Shifts, Manage holidays, Which calendars, a link's settings, Save events to a file).

use std::cell::RefCell;
use std::rc::Rc;

use calendar::model::{Calendar, Event, Reminder, REMINDER_NOTIFICATION};
use calendar::settings::{
    DAILY_VIEW, EVENTS_LIST_VIEW, MONTHLY_DAILY_VIEW, MONTHLY_VIEW, WEEKLY_VIEW, YEARLY_VIEW,
};
use calendar::shifts::Shift;
use calendar::time;
use calendar_logic::act::{self, Which};
use calendar_logic::keep::Kept;
use calendar_logic::phone::{jobs, tz};
use calendar_logic::views::{self, Occ};
use calendar_logic::{count, fill, w};
use jiff::civil::{Date, Time};
use slint::{Color, ComponentHandle, Model, ModelRc, SharedString, VecModel};

use crate::{
    ask_date, ask_text, ask_time, changed, choose, confirm, menu, on, push, say, say_undo, take,
    AppPhone, BarItem, CalAllDay, CalBlock, CalChip, CalDay, CalEvent, CalGroup, CalHead, CalMonth,
    CalendarWindow, Detail, FField, PRow, Place, ShiftPair, ShiftTile, Tab, Ui,
};

/// The calendars' colours to pick from.
pub(crate) const PALETTE: [u32; 16] = [
    0x2E2A6B, 0xFF6B5B, 0xE53935, 0xD81B60, 0x8E24AA, 0x5E35B1, 0x3949AB, 0x1E88E5, 0x039BE5,
    0x00ACC1, 0x00897B, 0x43A047, 0x7CB342, 0xFDD835, 0xFB8C00, 0x6D4C41,
];

fn col(argb: i32) -> Color {
    let c = (argb as u32) & 0xFF_FFFF;
    Color::from_rgb_u8((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

fn col_rgb(c: u32) -> Color {
    Color::from_rgb_u8((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

fn model<T: Clone + 'static>(v: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(v))
}

/// A field on the form.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Key {
    Title,
    AllDay,
    StartDate,
    StartTime,
    EndDate,
    EndTime,
    Zone,
    Repeat,
    Reminder(usize),
    AddReminder,
    Calendar,
    Colour,
    Place,
    Description,
    Status,
    ShowAs,
    Privacy,
    Label,
    ShName,
    ShStart,
    ShEnd,
    ShBreak,
    ShCalendar,
    ShColour,
    ShReminder,
    ShPlace,
    ShDelete,
}

/// The form on screen: an event (or task), or a shift.
pub(crate) struct Form {
    pub(crate) e: Event,
    /// The time being changed (its start), or 0 for a new event.
    pub(crate) at: i64,
    pub(crate) original: Event,
    pub(crate) shift: Option<Shift>,
    pub(crate) shift_original: Option<Shift>,
    pub(crate) keys: Vec<Key>,
    pub(crate) problem: String,
}

/// Add shifts' state.
#[derive(Debug, Clone, Default)]
pub(crate) struct Shifting {
    pub(crate) picked: usize,
    pub(crate) month: Option<Date>,
    pub(crate) picks: Vec<(Date, String)>,
    pub(crate) calendar: Option<i64>,
    pub(crate) cells: Vec<Date>,
}

/// What the views are showing.
pub(crate) struct ViewState {
    pub(crate) at: Date,
    pub(crate) view: i64,
    pub(crate) query: String,
    pub(crate) occ: Vec<Occ>,
    pub(crate) cells: Vec<Date>,
    pub(crate) columns: Vec<Date>,
    pub(crate) months: Vec<(i16, i8)>,
    pub(crate) form: Option<Form>,
    pub(crate) details: (i64, i64),
    pub(crate) rows: Vec<String>,
    pub(crate) page_search: String,
    pub(crate) shifts: Shifting,
    pub(crate) files: Vec<crate::Picked>,
    pub(crate) export_calendars: Vec<i64>,
    pub(crate) export_flags: (bool, bool, bool),
    pub(crate) link_draft: (String, String),
    pub(crate) calendar_draft: Option<(i64, String, i32, bool)>,
    pub(crate) accounts: (Vec<Calendar>, Vec<Event>),
}

impl ViewState {
    pub(crate) fn new(today: Date, k: &Kept) -> ViewState {
        let mut view = k.state.settings.int("view");
        if view == MONTHLY_VIEW && !k.state.settings.on("month_full") {
            view = MONTHLY_DAILY_VIEW;
        }
        ViewState {
            at: today,
            view: if view == 0 { MONTHLY_VIEW } else { view },
            query: String::new(),
            occ: Vec::new(),
            cells: Vec::new(),
            columns: Vec::new(),
            months: Vec::new(),
            form: None,
            details: (0, 0),
            rows: Vec::new(),
            page_search: String::new(),
            shifts: Shifting::default(),
            files: Vec::new(),
            export_calendars: Vec::new(),
            export_flags: (true, true, true),
            link_draft: (String::new(), String::new()),
            calendar_draft: None,
            accounts: (Vec::new(), Vec::new()),
        }
    }
}

/// Changes the view (remembered on this phone).
pub(crate) fn set_view(st: &mut Ui, n: i64) {
    st.v.view = n;
    let mut t = st.t();
    let kept_view = if n == MONTHLY_DAILY_VIEW {
        MONTHLY_VIEW
    } else {
        n
    };
    t.state.settings.set("view", serde_json::json!(kept_view));
    if n == MONTHLY_VIEW || n == MONTHLY_DAILY_VIEW {
        t.state
            .settings
            .set("month_full", serde_json::json!(n == MONTHLY_VIEW));
    }
    let _ = t.save_state();
}

fn h24(st: &Ui, phone: &dyn AppPhone) -> bool {
    st.region(phone).use_24_hour()
}

fn first_day(st: &Ui, phone: &dyn AppPhone) -> u32 {
    let _ = st.region(phone);
    st.first_day.get().unwrap_or(2).clamp(1, 7) as u32
}

fn view_name(view: i64) -> (String, &'static str) {
    match view {
        DAILY_VIEW => (w("ca_day"), "cal-view-day"),
        WEEKLY_VIEW => (w("ca_week"), "cal-view-week"),
        EVENTS_LIST_VIEW => (w("ca_agenda"), "cal-view-agenda"),
        YEARLY_VIEW => (w("ca_year"), "cal-view-year"),
        _ => (w("ca_month"), "cal-view-month"),
    }
}

pub(crate) fn words(win: &CalendarWindow) {
    win.set_w_earlier("Earlier".into());
    win.set_w_later("Later".into());
}

fn bar(win: &CalendarWindow, view: i64) {
    let (vname, vicon) = view_name(view);
    let items: Vec<Tab> = [
        (w("ca_calendars"), "cal-calendars"),
        (vname, vicon),
        (w("ca_add"), "plus"),
        (w("ca_today"), "cal-today"),
        (w("ca_menu"), "cal-menu"),
    ]
    .into_iter()
    .map(|(label, i)| Tab {
        label: label.into(),
        icon: crate::icon(i),
        action: false,
    })
    .collect();
    win.set_bar_items(model(items));
    win.set_bar_pill(1);
}

fn occ_event(
    o: &Occ,
    i: usize,
    st: &Ui,
    z: &jiff::tz::TimeZone,
    h24: bool,
    today: Date,
) -> CalEvent {
    let t = st.t();
    let dim = (o.past && t.state.settings.on("dim_past_events"))
        || (o.done && t.state.settings.on("dim_completed_tasks"));
    let when = if o.all_day {
        w("fm_all_day")
    } else if o.task || o.start == o.end {
        calendar::format::time_of(time::zoned(o.start, z).time(), h24)
    } else {
        format!(
            "{} – {}",
            calendar::format::time_of(time::zoned(o.start, z).time(), h24),
            calendar::format::time_of(time::zoned(o.end, z).time(), h24)
        )
    };
    let _ = today;
    CalEvent {
        title: o.title.clone().into(),
        when: when.clone().into(),
        line: o.line.clone().into(),
        colour: col(o.colour),
        dim,
        task: o.task,
        done: o.done,
        spoken: format!(
            "{}, {when}{}",
            o.title,
            if o.line.is_empty() {
                String::new()
            } else {
                format!(", {}", o.line)
            }
        )
        .into(),
        index: i as i32,
    }
}

fn day_cell(
    d: Date,
    list: &[Occ],
    z: &jiff::tz::TimeZone,
    today: Date,
    in_month: bool,
    small: bool,
) -> CalDay {
    let on = views::on_day(list, d, z);
    let chips: Vec<CalChip> = on
        .iter()
        .take(3)
        .map(|o| CalChip {
            title: o.title.clone().into(),
            colour: col(o.colour),
            ink: col_rgb(calendar::model::text_on(o.colour)),
            done: o.done,
        })
        .collect();
    let more = if on.len() > 3 {
        fill("ca_more_n", &[&(on.len() - 3).to_string()])
    } else {
        String::new()
    };
    let wd = time::iso_day(d);
    CalDay {
        day: d.day().to_string().into(),
        // what's on the day, for a screen reader (it said "0 events" for every day and never what was on)
        spoken: if on.is_empty() {
            format!(
                "{}, {}",
                calendar::format::day_long(d, today.year()),
                w("ca_nothing_on")
            )
        } else {
            let titles: Vec<String> = on.iter().take(3).map(|o| o.title.clone()).collect();
            let extra = if on.len() > 3 {
                format!(", {}", fill("ca_more_n", &[&(on.len() - 3).to_string()]))
            } else {
                String::new()
            };
            format!(
                "{}: {}{extra}",
                calendar::format::day_long(d, today.year()),
                titles.join(", ")
            )
        }
        .into(),
        muted: !in_month,
        today: d == today,
        weekend: wd >= 6,
        chosen: false,
        chips: model(if small { Vec::new() } else { chips }),
        more: if small {
            SharedString::new()
        } else {
            more.into()
        },
        dot: !on.is_empty(),
        mark: SharedString::new(),
        mark_colour: Color::default(),
        mark_ink: Color::default(),
        has_mark: false,
        mark_muted: false,
    }
}

fn month_cells(at: Date, first: u32) -> Vec<Date> {
    plenty_ui::calendar::month_days(i32::from(at.year()), at.month() as u32, first, (2000, 1, 1))
        .iter()
        .filter_map(|c| Date::new(c.year as i16, c.month as i8, c.day as i8).ok())
        .collect()
}

/// Shows the views as they are now.
pub(crate) fn show_main(win: &CalendarWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let z = tz(phone);
    let today = crate::today_date();
    let h24 = h24(st, phone);
    let first = first_day(st, phone);
    st.v.accounts = {
        let t = st.t();
        calendar_logic::accounts::account_events(&t, phone)
    };
    let view = st.v.view;
    bar(win, view);
    let d = st.v.at;
    let title = calendar::format::title(today);
    // the room beside the back space, Search and Settings (about 136 px), at the bar title's own size (1.571rem,
    // about 22 px): the long date wrapped onto two lines on the Pixel 3a's narrow screen (20 Dec)
    let room = plenty_ui::calendar::room(
        win.window().size().width as f32 / win.window().scale_factor() - 136.0,
        22.0,
    );
    let short = calendar::format::title_short(today);
    win.set_main_title(
        plenty_ui::calendar::fit(&title, &short, room)
            .to_string()
            .into(),
    );
    let (
        scale,
        weekend_on,
        weekend_colour,
        grid,
        week_numbers,
        start_hour,
        midnight_top,
        day_count,
    ) = {
        let t = st.t();
        let s = &t.state.settings;
        (
            [0.85f32, 1.0, 1.2, 1.4]
                .get(s.int("font_size").clamp(0, 3) as usize)
                .copied()
                .unwrap_or(1.0),
            s.on("highlight_weekends"),
            s.int("highlight_weekends_color") as i32,
            s.on("show_grid"),
            s.on("week_numbers"),
            s.int("start_weekly_at"),
            s.on("show_midnight_spanning_events_at_top"),
            if s.on("allow_customise_day_count") {
                s.int("weekly_view_days").clamp(1, 14)
            } else {
                7
            },
        )
    };
    win.set_text_scale(scale);
    win.set_weekend_tint(if weekend_on {
        col(weekend_colour).with_alpha(0.15)
    } else {
        Color::default()
    });
    win.set_grid_lines(grid);
    win.set_show_week_numbers(week_numbers);
    let letters: Vec<String> = plenty_ui::calendar::letters(first)
        .iter()
        .map(|s| s.to_string())
        .collect();
    win.set_weekdays(crate::strings(letters));
    let today_col = (0..7)
        .find(|i| ((first as i32 - 1 + i) % 7) + 1 == time::android_day(today))
        .unwrap_or(-1);
    let query = st.v.query.clone();
    if !query.trim().is_empty() {
        // search: from a year back to two years on
        let a = time::start_of_day(time::add_days(today, -366), &z);
        let b = time::start_of_day(time::add_days(today, 730), &z);
        let list = {
            let t = st.t();
            let src = views::source(&t, &st.v.accounts);
            views::occurrences(&t, &src, a, b, &query, phone)
        };
        st.v.occ = list.clone();
        let groups = group_list(st, &list, &z, h24, today, time::add_days(today, -366), 1096);
        win.set_groups(model(groups));
        win.set_empty_line(w("ca_no_match").into());
        win.set_empty_button(SharedString::new());
        win.set_view(5);
        return;
    }
    match view {
        MONTHLY_VIEW | MONTHLY_DAILY_VIEW => {
            let small = view == MONTHLY_DAILY_VIEW;
            let cells = month_cells(d, first);
            let a = cells
                .first()
                .map(|x| time::start_of_day(*x, &z))
                .unwrap_or(0);
            let b = cells.last().map(|x| time::end_of_day(*x, &z)).unwrap_or(0);
            let list = {
                let t = st.t();
                let src = views::source(&t, &st.v.accounts);
                views::occurrences(&t, &src, a, b, "", phone)
            };
            let mut days: Vec<CalDay> = cells
                .iter()
                .map(|c| day_cell(*c, &list, &z, today, c.month() == d.month(), small))
                .collect();
            if small {
                if let Some(i) = cells.iter().position(|c| *c == d) {
                    if let Some(x) = days.get_mut(i) {
                        x.chosen = true;
                    }
                }
            }
            win.set_days(model(days));
            let numbers: Vec<String> = cells
                .chunks(7)
                .map(|w| {
                    w.first()
                        .map(|x| time::week_number(*x).to_string())
                        .unwrap_or_default()
                })
                .collect();
            win.set_week_numbers(crate::strings(numbers));
            win.set_today_column(if today.year() == d.year() && today.month() == d.month() {
                today_col
            } else {
                -1
            });
            win.set_period(calendar::format::month_title(d.year(), d.month(), today.year()).into());
            win.set_period_spoken(calendar::format::month_title(d.year(), d.month(), 0).into());
            st.v.cells = cells;
            if small {
                let on = views::on_day(&list, d, &z);
                win.set_day_label(calendar::format::day_label(d, today).into());
                st.v.occ = on.clone();
                let ev: Vec<CalEvent> = on
                    .iter()
                    .enumerate()
                    .map(|(i, o)| occ_event(o, i, st, &z, h24, today))
                    .collect();
                win.set_day_events(model(ev));
                win.set_empty_line(w("ca_nothing_today").into());
                win.set_empty_button(w("ca_add_event").into());
                win.set_view(1);
            } else {
                st.v.occ = list;
                win.set_view(0);
            }
        }
        WEEKLY_VIEW | DAILY_VIEW => {
            let n = if view == DAILY_VIEW { 1 } else { day_count };
            let start = if view == DAILY_VIEW
                || n != 7
                || st.t().state.settings.on("start_week_with_current_day")
            {
                d
            } else {
                time::week_start(d, first as i32)
            };
            let columns: Vec<Date> = (0..n).map(|i| time::add_days(start, i)).collect();
            let a = time::start_of_day(start, &z);
            let b = columns
                .last()
                .map(|x| time::end_of_day(*x, &z))
                .unwrap_or(a);
            let list = {
                let t = st.t();
                let src = views::source(&t, &st.v.accounts);
                views::occurrences(&t, &src, a, b + 59, "", phone)
            };
            let heads: Vec<CalHead> = columns
                .iter()
                .map(|c| CalHead {
                    name: calendar::format::day_name(time::iso_day(*c))
                        .get(..3)
                        .unwrap_or("")
                        .into(),
                    number: c.day().to_string().into(),
                    today: *c == today,
                    spoken: calendar::format::day_long(*c, today.year()).into(),
                })
                .collect();
            let mut all_day = Vec::new();
            let mut spans = Vec::new();
            let mut blocks = Vec::new();
            for (ci, c) in columns.iter().enumerate() {
                let on: Vec<(usize, &Occ)> = list
                    .iter()
                    .enumerate()
                    .filter(|(_, o)| !views::in_all_day_row(o, midnight_top, &z))
                    .filter(|(_, o)| {
                        time::date_of(o.start, &z) == *c
                            || (o.start < time::start_of_day(*c, &z)
                                && o.end > time::start_of_day(*c, &z))
                    })
                    .collect();
                let day0 = time::start_of_day(*c, &z);
                let mins: Vec<(i64, i64)> = on
                    .iter()
                    .map(|(_, o)| {
                        (
                            ((o.start - day0) / 60).max(0),
                            ((o.end.max(o.start + 900) - day0) / 60).min(1440),
                        )
                    })
                    .collect();
                let lanes = plenty_ui::calendar::lanes(&mins);
                for ((idx, o), ((top, end), (lane, lanes))) in
                    on.iter().zip(mins.iter().zip(lanes.iter()))
                {
                    blocks.push(CalBlock {
                        column: ci as i32,
                        top: *top as f32,
                        length: (*end - *top).max(15) as f32,
                        lane: *lane as f32,
                        lanes: *lanes as f32,
                        title: o.title.clone().into(),
                        line: o.line.clone().into(),
                        colour: col(o.colour),
                        ink: col_rgb(calendar::model::text_on(o.colour)),
                        dim: o.past && st.t().state.settings.on("dim_past_events"),
                        spoken: format!(
                            "{}, {}",
                            o.title,
                            calendar::format::time_of(time::zoned(o.start, &z).time(), h24)
                        )
                        .into(),
                        index: *idx as i32,
                    });
                }
            }
            for (idx, o) in list
                .iter()
                .enumerate()
                .filter(|(_, o)| views::in_all_day_row(o, midnight_top, &z))
            {
                let s = time::date_of(o.start, &z);
                let e = time::date_of((o.end - 1).max(o.start), &z);
                let first_col = columns.iter().position(|c| *c >= s).unwrap_or(0);
                let last_col = columns.iter().rposition(|c| *c <= e).unwrap_or(first_col);
                if last_col < first_col {
                    continue;
                }
                spans.push((first_col, last_col));
                all_day.push((idx, o, first_col, last_col));
            }
            let (rows, nrows) = plenty_ui::calendar::all_day_rows(&spans);
            let alls: Vec<CalAllDay> = all_day
                .iter()
                .zip(rows.iter())
                .map(|((idx, o, a, b), r)| CalAllDay {
                    column: *a as i32,
                    span: (*b - *a + 1) as i32,
                    row: *r as i32,
                    title: o.title.clone().into(),
                    colour: col(o.colour),
                    ink: col_rgb(calendar::model::text_on(o.colour)),
                    spoken: format!("{}, {}", o.title, w("fm_all_day")).into(),
                    index: *idx as i32,
                })
                .collect();
            win.set_heads(model(heads));
            win.set_all_day(model(alls));
            win.set_all_day_rows(nrows.min(4) as i32);
            win.set_blocks(model(blocks));
            win.set_hours(crate::strings(
                (0..24)
                    .map(|h| calendar::format::hour_label(h, h24))
                    .collect(),
            ));
            win.set_start_hour(start_hour as i32);
            let now = time::zoned(calendar_logic::phone::now_secs(phone), &z);
            win.set_now_column(
                columns
                    .iter()
                    .position(|c| *c == today)
                    .map(|i| i as i32)
                    .unwrap_or(-1),
            );
            win.set_now_minute((i32::from(now.hour()) * 60 + i32::from(now.minute())) as f32);
            win.set_period(
                if view == DAILY_VIEW {
                    calendar::format::day_long(d, today.year())
                } else {
                    let last = columns.last().copied().unwrap_or(start);
                    calendar::format::range_title(start, last, today.year())
                }
                .into(),
            );
            win.set_period_spoken(win.get_period());
            st.v.columns = columns;
            st.v.occ = list;
            win.set_view(2);
        }
        EVENTS_LIST_VIEW => {
            let past = st.t().state.settings.int("display_past_events");
            let a = calendar_logic::phone::now_secs(phone) - past * 60;
            let from = time::date_of(a, &z);
            let b = time::start_of_day(time::add_days(today, 366), &z);
            let list = {
                let t = st.t();
                let src = views::source(&t, &st.v.accounts);
                views::occurrences(&t, &src, a, b, "", phone)
            };
            st.v.occ = list.clone();
            let days = (time::add_days(today, 366) - from).get_days() as i64;
            let groups = group_list(st, &list, &z, h24, today, from, days.max(1));
            win.set_groups(model(groups));
            win.set_empty_line(w("ca_nothing_coming").into());
            win.set_empty_button(w("ca_add_event").into());
            win.set_view(3);
        }
        _ => {
            let months: Vec<CalMonth> = (1..=12)
                .map(|m| {
                    let at = Date::new(d.year(), m, 1).unwrap_or(d);
                    let cells = month_cells(at, first);
                    CalMonth {
                        title: calendar::format::month_name(m).into(),
                        spoken: format!("{} {}", calendar::format::month_name(m), d.year()).into(),
                        current: today.year() == d.year() && today.month() == m,
                        days: model(
                            cells
                                .iter()
                                .map(|c| {
                                    let mut x = day_cell(*c, &[], &z, today, c.month() == m, true);
                                    x.today = x.today && c.month() == m;
                                    x
                                })
                                .collect(),
                        ),
                    }
                })
                .collect();
            st.v.months = (1..=12).map(|m| (d.year(), m)).collect();
            win.set_months(model(months));
            win.set_period(d.year().to_string().into());
            win.set_period_spoken(d.year().to_string().into());
            win.set_view(4);
        }
    }
}

fn group_list(
    st: &Ui,
    list: &[Occ],
    z: &jiff::tz::TimeZone,
    h24: bool,
    today: Date,
    from: Date,
    days: i64,
) -> Vec<CalGroup> {
    let mut groups = Vec::new();
    let mut seen = 0usize;
    for (d, items) in views::by_day(list, from, days, z) {
        let ev: Vec<CalEvent> = items
            .iter()
            .map(|o| {
                let i = list.iter().position(|x| x == o).unwrap_or(0);
                occ_event(o, i, st, z, h24, today)
            })
            .collect();
        seen += ev.len();
        groups.push(CalGroup {
            label: calendar::format::day_label(d, today).into(),
            events: model(ev),
        });
        if seen > 600 {
            break;
        }
    }
    groups
}

fn step(st: &mut Ui, by: i64) {
    let d = st.v.at;
    st.v.at = match st.v.view {
        MONTHLY_VIEW | MONTHLY_DAILY_VIEW => d
            .checked_add(jiff::Span::new().months(by))
            .map(|x| x.first_of_month())
            .unwrap_or(d),
        WEEKLY_VIEW => {
            let n = {
                let t = st.t();
                if t.state.settings.on("allow_customise_day_count") {
                    t.state.settings.int("weekly_view_days").clamp(1, 14)
                } else {
                    7
                }
            };
            time::add_days(d, by * n)
        }
        DAILY_VIEW => time::add_days(d, by),
        YEARLY_VIEW => d.checked_add(jiff::Span::new().years(by)).unwrap_or(d),
        _ => d,
    };
}

// ---------------------------------------------------------------- the bar's menus

fn bar_menu(
    win: &CalendarWindow,
    st: &mut Ui,
    what: &str,
    title: &str,
    items: Vec<(String, String, &'static str, bool, String)>,
) {
    st.menu_for = what.into();
    st.menu_values = items.iter().map(|i| i.4.clone()).collect();
    let rows: Vec<BarItem> = items
        .iter()
        .map(|(label, line, icon, ticked, _)| BarItem {
            icon: crate::icon(icon),
            label: label.clone().into(),
            line: line.clone().into(),
            ticked: *ticked,
        })
        .collect();
    win.set_bar_menu_title(title.into());
    win.set_bar_menu_items(model(rows));
    win.set_dialog(30);
}

fn add_menu(win: &CalendarWindow, st: &mut Ui) {
    let tasks = st.t().state.settings.on("allow_creating_tasks");
    let mut items = vec![(
        w("ca_new_event"),
        String::new(),
        "cal-event-new",
        false,
        "new_event".to_string(),
    )];
    if tasks {
        items.push((
            w("ca_new_task"),
            String::new(),
            "cal-task",
            false,
            "new_task".into(),
        ));
    }
    items.push((
        w("ca_add_shifts"),
        w("ca_add_shifts_line"),
        "clock",
        false,
        "add_shifts".into(),
    ));
    items.push((
        w("ca_new_calendar"),
        w("ca_new_calendar_line"),
        "cal-calendar-new",
        false,
        "new_calendar".into(),
    ));
    items.push((
        w("ca_add_link"),
        w("ca_add_link_line"),
        "cal-link",
        false,
        "add_link".into(),
    ));
    items.push((
        w("ca_bring_in"),
        w("ca_bring_in_line"),
        "cal-import",
        false,
        "bring_in".into(),
    ));
    bar_menu(win, st, "add", &w("ca_add"), items);
}

fn view_menu(win: &CalendarWindow, st: &mut Ui) {
    let v = st.v.view;
    let items = vec![
        (
            w("ca_day"),
            String::new(),
            "cal-view-day",
            v == DAILY_VIEW,
            DAILY_VIEW.to_string(),
        ),
        (
            w("ca_week"),
            String::new(),
            "cal-view-week",
            v == WEEKLY_VIEW,
            WEEKLY_VIEW.to_string(),
        ),
        (
            w("ca_month"),
            String::new(),
            "cal-view-month",
            v == MONTHLY_VIEW || v == MONTHLY_DAILY_VIEW,
            MONTHLY_VIEW.to_string(),
        ),
        (
            w("ca_agenda"),
            String::new(),
            "cal-view-agenda",
            v == EVENTS_LIST_VIEW,
            EVENTS_LIST_VIEW.to_string(),
        ),
        (
            w("ca_year"),
            String::new(),
            "cal-view-year",
            v == YEARLY_VIEW,
            YEARLY_VIEW.to_string(),
        ),
    ];
    bar_menu(win, st, "view", &w("ca_view"), items);
}

fn main_menu(win: &CalendarWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let v = st.v.view;
    let mut items = Vec::new();
    if v != EVENTS_LIST_VIEW {
        items.push((
            w("ca_go_to_date"),
            String::new(),
            "cal-go-to-date",
            false,
            "go_to_date".to_string(),
        ));
    }
    let syncs = crate::Ui::joined(phone)
        || st.t().state.settings.on("caldav_sync")
        || !st.t().state.links.is_empty();
    if syncs {
        items.push((
            w("ca_sync_now"),
            String::new(),
            "cal-refresh",
            false,
            "sync_now".into(),
        ));
    }
    if v != MONTHLY_DAILY_VIEW {
        items.push((
            w("ca_print"),
            String::new(),
            "cal-print",
            false,
            "print".into(),
        ));
    }
    items.push((
        w("ca_holidays"),
        String::new(),
        "cal-holidays",
        false,
        "holidays".into(),
    ));
    items.push((
        w("ca_birthdays"),
        String::new(),
        "cal-birthday",
        false,
        "birthdays".into(),
    ));
    items.push((
        w("ca_anniversaries"),
        String::new(),
        "cal-anniversary",
        false,
        "anniversaries".into(),
    ));
    bar_menu(win, st, "menu", &w("ca_menu"), items);
}

fn bar_picked(win: &CalendarWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str, v: &str) {
    match (what, v) {
        ("add", "new_event") => new_event(win, st, phone, false, None),
        ("add", "new_task") => new_event(win, st, phone, true, None),
        ("add", "add_shifts") => {
            push(st, Place::Shifts);
            show_shifts(win, st, phone);
        }
        ("add", "new_calendar") => new_calendar(win, st, phone),
        ("add", "add_link") => add_link(win, st),
        ("add", "bring_in") => bring_in(win, phone),
        ("view", n) => {
            if let Ok(n) = n.parse::<i64>() {
                let n = if n == MONTHLY_VIEW && !st.t().state.settings.on("month_full") {
                    MONTHLY_DAILY_VIEW
                } else {
                    n
                };
                set_view(st, n);
                show_main(win, st, phone);
            }
        }
        ("menu", "go_to_date") => {
            let d = st.v.at;
            ask_date(win, st, phone, "go_to", d, &w("ca_go_to_date"));
        }
        ("menu", "sync_now") => {
            phone.run_job(jobs::SYNC, true);
            phone.run_job(jobs::LINKS, true);
            phone.store_sync();
            say(win, Some(w("cb_syncing")));
        }
        ("menu", "print") => print_view(win, st, phone),
        ("menu", "holidays") => {
            push(st, Place::Page("holidays".into()));
            show_page(win, st, phone, "holidays");
        }
        ("menu", "birthdays") | ("menu", "anniversaries") => {
            let ann = v == "anniversaries";
            if !phone.allowed("contacts") {
                phone.ask("contacts");
                say(win, Some(w("ca_contacts_why")));
                return;
            }
            let words = {
                let mut t = st.t();
                act::add_contact_days(&mut t, phone, ann).unwrap_or_else(|e| e.0)
            };
            say(win, Some(words));
            changed(st, phone);
            show_main(win, st, phone);
        }
        _ => {}
    }
}

fn print_view(win: &CalendarWindow, st: &mut Ui, phone: &dyn AppPhone) {
    crate::extras::print(win, st, phone);
}

// ---------------------------------------------------------------- the form

fn writable_calendars(st: &Ui) -> Vec<(i64, String)> {
    let t = st.t();
    let mut out: Vec<(i64, String)> = t.writable().iter().map(|c| (c.id, c.shown())).collect();
    out.extend(st.v.accounts.0.iter().map(|c| (c.id, c.shown())));
    out
}

/// A new event or task (from the bar, a shortcut, the tile, holding a day or a time, or another app's "add event").
pub(crate) fn new_event(
    win: &CalendarWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    task: bool,
    insert: Option<String>,
) {
    new_event_at(win, st, phone, task, None, insert);
}

fn new_event_at(
    win: &CalendarWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    task: bool,
    at: Option<i64>,
    insert: Option<String>,
) {
    let z = tz(phone);
    let mut e = Event::new();
    let (start_setting, duration, reminders, cal) = {
        let t = st.t();
        (
            t.state.settings.int("default_start_time"),
            t.state.settings.int("default_duration"),
            t.state.settings.new_reminders(),
            t.default_calendar(),
        )
    };
    let now = calendar_logic::phone::now_secs(phone);
    let day = st.v.at;
    let start = match at {
        Some(t) => t,
        None => {
            let base = if day == crate::today_date() {
                now
            } else {
                time::at(day, Time::constant(9, 0, 0, 0), &z)
            };
            match start_setting {
                calendar::settings::START_NOW => base,
                calendar::settings::START_NEXT_HOUR => {
                    let zt = time::zoned(base, &z);
                    time::at(zt.date(), Time::constant(zt.hour(), 0, 0, 0), &z) + 3600
                }
                m => time::at(
                    day,
                    Time::new((m / 60).clamp(0, 23) as i8, (m % 60) as i8, 0, 0)
                        .unwrap_or(Time::midnight()),
                    &z,
                ),
            }
        }
    };
    e.start_ts = start;
    e.end_ts = start + duration.max(0) * 60;
    e.calendar = cal;
    e.reminder_minutes = reminders;
    if task {
        e.kind = calendar::model::TYPE_TASK;
        e.end_ts = start;
    }
    if let Some(fields) = insert {
        // title=…&place=…&begin=ms&end=ms&notes=…&all_day=1 (another app's "add event")
        for part in fields.split('&') {
            let (k, v) = part.split_once('=').unwrap_or((part, ""));
            let v = v.replace("%20", " ").replace('+', " ");
            match k {
                "title" => e.title = v,
                "place" => e.location = v,
                "notes" => e.description = v,
                "begin" => {
                    if let Ok(ms) = v.parse::<i64>() {
                        e.start_ts = ms / 1000;
                        e.end_ts = e.start_ts + duration.max(0) * 60;
                    }
                }
                "end" => {
                    if let Ok(ms) = v.parse::<i64>() {
                        e.end_ts = ms / 1000;
                    }
                }
                "all_day" => e.set_all_day(v == "1" || v == "true"),
                _ => {}
            }
        }
    }
    open_form(win, st, phone, e, 0, None);
}

fn open_form(
    win: &CalendarWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    e: Event,
    at: i64,
    shift: Option<Shift>,
) {
    // Back (and Save) from the form return to where it was opened: an event's details after Edit, the shifts after
    // New shift (before, Back went past the details to the views)
    let here = st.here.clone();
    crate::push(st, here);
    st.v.form = Some(Form {
        original: e.clone(),
        e,
        at,
        shift_original: shift.clone(),
        shift,
        keys: Vec::new(),
        problem: String::new(),
    });
    show_form(win, st, phone);
    win.set_f_asking(false);
    win.set_screen(12);
}

fn field(kind: i32, label: &str, text: &str, value: &str) -> FField {
    FField {
        kind,
        label: label.into(),
        text: text.into(),
        value: value.into(),
        on: false,
        problem: SharedString::new(),
        colour: Color::default(),
        has_colour: false,
    }
}

pub(crate) fn show_form(win: &CalendarWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let z = tz(phone);
    let h24 = h24(st, phone);
    let today = crate::today_date();
    let cals = writable_calendars(st);
    let (zones_on, cal_names): (bool, Vec<(i64, String, i32)>) = {
        let t = st.t();
        let mut names: Vec<(i64, String, i32)> = t
            .calendars
            .iter()
            .map(|c| (c.id, c.shown(), c.color))
            .collect();
        names.extend(st.v.accounts.0.iter().map(|c| (c.id, c.shown(), c.color)));
        (t.state.settings.on("allow_changing_time_zones"), names)
    };
    let Some(f) = st.v.form.as_mut() else { return };
    let mut keys = Vec::new();
    let mut out = Vec::new();
    if let Some(s) = &f.shift {
        win.set_f_title(
            w(if s.id.is_empty() {
                "ca_new_shift"
            } else {
                "ca_change_shift"
            })
            .into(),
        );
        let mut name = field(0, &w("ca_shift_name"), &s.name, "");
        if f.problem == "sh_needs_name" {
            name.problem = w("sh_needs_name").into();
        }
        out.push(name);
        keys.push(Key::ShName);
        out.push(field(
            2,
            &w("ca_shift_starts"),
            "",
            s.hours(h24).split(" – ").next().unwrap_or(""),
        ));
        keys.push(Key::ShStart);
        let fin = s.hours(h24).split(" – ").nth(1).unwrap_or("").to_string();
        let mut f2 = field(2, &w("ca_shift_finishes"), "", &fin);
        if s.overnight() {
            f2.problem = w("sh_next_day").into();
        }
        out.push(f2);
        keys.push(Key::ShEnd);
        out.push(field(
            0,
            &w("ca_shift_break"),
            &if s.break_minutes > 0 {
                s.break_minutes.to_string()
            } else {
                String::new()
            },
            "",
        ));
        keys.push(Key::ShBreak);
        let cal_words = cal_names
            .iter()
            .find(|c| c.0 == s.calendar)
            .map(|c| c.1.clone())
            .unwrap_or_else(|| w("ca_shift_calendar"));
        out.push(field(2, &w("ca_calendar"), "", &cal_words));
        keys.push(Key::ShCalendar);
        let mut colour = field(
            2,
            &w("ca_colour"),
            "",
            &if s.colour == 0 {
                w("ca_calendar_colour")
            } else {
                w("ca_own_colour")
            },
        );
        if s.colour != 0 {
            colour.colour = col(s.colour);
            colour.has_colour = true;
        }
        out.push(colour);
        keys.push(Key::ShColour);
        out.push(field(
            2,
            &w("ca_reminders"),
            "",
            &if s.reminder < 0 {
                w("ca_shift_reminder")
            } else {
                calendar::format::reminder(s.reminder)
            },
        ));
        keys.push(Key::ShReminder);
        out.push(field(0, &w("ca_place"), &s.place, ""));
        keys.push(Key::ShPlace);
        if !s.id.is_empty() {
            out.push(field(7, &w("ca_delete"), "", ""));
            keys.push(Key::ShDelete);
        }
        f.keys = keys;
        win.set_f_fields(model(out));
        return;
    }
    let e = &f.e;
    let task = e.is_task();
    win.set_f_title(
        w(match (task, f.original.id == 0) {
            (false, true) => "ca_new_event",
            (false, false) => "ca_change_event",
            (true, true) => "ca_new_task",
            (true, false) => "ca_change_task",
        })
        .into(),
    );
    let mut title = field(0, &w("ca_title"), &e.title, "");
    if f.problem == "ca_needs_title" {
        title.problem = w("ca_needs_title").into();
    }
    out.push(title);
    keys.push(Key::Title);
    out.push(field(4, &w("ca_when"), "", ""));
    keys.push(Key::Label);
    let mut ad = field(3, &w("all_day"), "", "");
    ad.on = e.all_day();
    out.push(ad);
    keys.push(Key::AllDay);
    let ezone = if zones_on && time::known_zone(&e.time_zone) {
        time::zone(&e.time_zone)
    } else {
        z.clone()
    };
    let s = time::zoned(e.start_ts, &ezone);
    out.push(field(
        2,
        &w("ca_starts"),
        "",
        &calendar::format::day_long(s.date(), today.year()),
    ));
    keys.push(Key::StartDate);
    if !e.all_day() {
        // no words on the screen (it sits under Starts); a screen reader says "Start time, 18:00"
        out.push(field(
            2,
            "",
            &w("ca_start_time_spoken"),
            &calendar::format::time_of(s.time(), h24),
        ));
        keys.push(Key::StartTime);
    }
    if !task {
        let en = time::zoned(e.end_ts, &ezone);
        let mut ed = field(
            2,
            &w("ca_ends"),
            "",
            &calendar::format::day_long(en.date(), today.year()),
        );
        if f.problem == "ca_end_before_start" {
            ed.problem = w("ca_end_before_start").into();
        }
        out.push(ed);
        keys.push(Key::EndDate);
        if !e.all_day() {
            out.push(field(
                2,
                "",
                &w("ca_end_time_spoken"),
                &calendar::format::time_of(en.time(), h24),
            ));
            keys.push(Key::EndTime);
        }
    }
    if zones_on && !e.all_day() {
        out.push(field(
            2,
            &w("ca_time_zone"),
            "",
            if e.time_zone.is_empty() {
                "—"
            } else {
                &e.time_zone
            },
        ));
        keys.push(Key::Zone);
    }
    out.push(field(
        2,
        &w("ca_repeat"),
        "",
        &calendar::format::repeat(e, &z),
    ));
    keys.push(Key::Repeat);
    out.push(field(4, &w("ca_reminders"), "", ""));
    keys.push(Key::Label);
    for (i, r) in e.reminders().iter().enumerate() {
        let mut words = calendar::format::reminder(r.minutes);
        if r.kind == calendar::model::REMINDER_EMAIL {
            words = format!("{words} · {}", w("ca_email"));
        }
        out.push(field(6, &words, "", "Remove"));
        keys.push(Key::Reminder(i));
    }
    if e.reminders().len() < 3 {
        out.push(field(2, &w("ca_add_reminder"), "", ""));
        keys.push(Key::AddReminder);
    }
    let cal_name = cals
        .iter()
        .find(|c| c.0 == e.calendar)
        .map(|c| c.1.clone())
        .unwrap_or_default();
    let mut c = field(2, &w("ca_calendar"), "", &cal_name);
    if let Some(x) = cal_names.iter().find(|x| x.0 == e.calendar) {
        c.colour = col(x.2);
        c.has_colour = true;
    }
    out.push(c);
    keys.push(Key::Calendar);
    let mut colour = field(
        2,
        &w("ca_colour"),
        "",
        &if e.color == 0 {
            w("ca_calendar_colour")
        } else {
            w("ca_own_colour")
        },
    );
    if e.color != 0 {
        colour.colour = col(e.color);
        colour.has_colour = true;
    }
    out.push(colour);
    keys.push(Key::Colour);
    if !task {
        out.push(field(0, &w("ca_place"), &e.location, ""));
        keys.push(Key::Place);
    }
    out.push(field(1, &w("ca_description"), &e.description, ""));
    keys.push(Key::Description);
    if e.calendar < 0 && !task {
        out.push(field(
            2,
            &w("ca_status"),
            "",
            &w(match e.status {
                0 => "ca_tentative",
                2 => "ca_cancelled",
                _ => "ca_confirmed",
            }),
        ));
        keys.push(Key::Status);
        out.push(field(
            2,
            &w("ca_show_me_as"),
            "",
            &w(if e.availability == 1 {
                "ca_free"
            } else {
                "ca_busy"
            }),
        ));
        keys.push(Key::ShowAs);
        out.push(field(
            2,
            &w("ca_privacy"),
            "",
            &w(match e.access_level {
                2 => "ca_private",
                3 => "ca_public",
                _ => "ca_default",
            }),
        ));
        keys.push(Key::Privacy);
        if !e.attendees.is_empty() {
            let names: Vec<&str> = e.attendees.iter().map(|a| a.shown()).collect();
            out.push(field(
                5,
                &format!("{}: {}", w("ca_people"), names.join(", ")),
                "",
                "",
            ));
            keys.push(Key::Label);
        }
    }
    f.keys = keys;
    win.set_f_fields(model(out));
}

fn form_dirty(st: &Ui) -> bool {
    st.v.form
        .as_ref()
        .map(|f| f.e != f.original || f.shift != f.shift_original)
        .unwrap_or(false)
}

fn form_key(st: &Ui, i: i32) -> Option<Key> {
    st.v.form
        .as_ref()
        .and_then(|f| f.keys.get(usize::try_from(i).ok()?).cloned())
}

fn save_form(win: &CalendarWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let Some(f) = st.v.form.as_ref() else { return };
    if let Some(s) = f.shift.clone() {
        if let Some(p) = s.problem() {
            if let Some(f) = st.v.form.as_mut() {
                f.problem = p.into();
            }
            show_form(win, st, phone);
            return;
        }
        {
            let mut t = st.t();
            let mut list = t.shifts.clone();
            let mut s = s;
            if s.id.is_empty() {
                s.id = format!("s{}", phone.now());
                list.push(s);
            } else if let Some(x) = list.iter_mut().find(|x| x.id == s.id) {
                *x = s;
            }
            let _ = t.save_shifts(list, phone.now());
        }
        st.v.form = None;
        say(win, Some(w("ca_saved")));
        changed(st, phone);
        crate::go_back(win, st, phone);
        return;
    }
    let e = f.e.clone();
    let at = f.at;
    let orig = f.original.clone();
    if let Some(p) = act::problem(&e) {
        if let Some(f) = st.v.form.as_mut() {
            f.problem = p.into();
        }
        show_form(win, st, phone);
        return;
    }
    if e.calendar < 0 || orig.calendar < 0 {
        // a phone account's calendar: written to Android's store, its own app syncs it
        let r = calendar_logic::accounts::save_to_account(phone, &e, -e.calendar);
        if let Err(p) = r {
            say(win, Some(p));
            return;
        }
        st.v.form = None;
        say(win, Some(w("ca_saved")));
        changed(st, phone);
        crate::go_back(win, st, phone);
        return;
    }
    if orig.repeats() && orig.id != 0 && at != 0 {
        st.confirming = Some("save_which".into());
        win.set_confirm_title(w("ca_change_which").into());
        win.set_confirm_body(SharedString::new());
        win.set_confirm_button(w("ca_this_event").into());
        win.set_confirm_other(w("ca_this_and_after").into());
        win.set_confirm_cancel(w("ca_every_one").into());
        win.set_confirm_danger(false);
        win.set_dialog(5);
        return;
    }
    finish_save(win, st, phone, Which::All);
}

fn finish_save(win: &CalendarWindow, st: &mut Ui, phone: &dyn AppPhone, which: Which) {
    let Some(f) = st.v.form.take() else { return };
    let r = {
        let mut t = st.t();
        act::save(&mut t, phone, f.e, which)
    };
    match r {
        Ok(_) => {
            say(win, Some(w("ca_saved")));
            changed(st, phone);
            crate::go_back(win, st, phone);
        }
        Err(p) => say(win, Some(p.0)),
    }
}

fn form_row(win: &CalendarWindow, st: &mut Ui, phone: &dyn AppPhone, key: Key) {
    let z = tz(phone);
    let Some(f) = st.v.form.as_ref() else { return };
    let e = f.e.clone();
    let shift = f.shift.clone();
    match key {
        Key::StartDate | Key::EndDate => {
            let ts = if key == Key::StartDate {
                e.start_ts
            } else {
                e.end_ts
            };
            ask_date(
                win,
                st,
                phone,
                if key == Key::StartDate {
                    "f_start"
                } else {
                    "f_end"
                },
                time::date_of(ts, &z),
                &w(if key == Key::StartDate {
                    "ca_starts"
                } else {
                    "ca_ends"
                }),
            );
        }
        Key::StartTime | Key::EndTime => {
            let ts = if key == Key::StartTime {
                e.start_ts
            } else {
                e.end_ts
            };
            let zt = time::zoned(ts, &z);
            ask_time(
                win,
                st,
                phone,
                if key == Key::StartTime {
                    "f_start"
                } else {
                    "f_end"
                },
                zt.hour() as u32,
                zt.minute() as u32,
                &w(if key == Key::StartTime {
                    "ca_starts"
                } else {
                    "ca_ends"
                }),
            );
        }
        Key::Zone => crate::extras::open_zones(win, st),
        Key::Repeat => {
            let opts = vec![
                ("0".to_string(), w("fm_no_repeat")),
                ("day".into(), w("ca_repeat_every_day")),
                ("week".into(), w("ca_repeat_every_week")),
                ("month".into(), w("ca_repeat_every_month")),
                (
                    "month_weekday".into(),
                    format!(
                        "{} ({})",
                        w("ca_repeat_every_month"),
                        w("ca_repeat_same_weekday").to_lowercase()
                    ),
                ),
                (
                    "month_last".into(),
                    format!(
                        "{} ({})",
                        w("ca_repeat_every_month"),
                        w("ca_repeat_last_day").to_lowercase()
                    ),
                ),
                ("year".into(), w("ca_repeat_every_year")),
                ("custom".into(), w("ca_repeat_custom")),
            ];
            choose(win, st, "f_repeat", &w("ca_repeat"), opts, "");
        }
        Key::Reminder(i) => {
            st.text_for = format!("f_reminder:{i}");
            reminder_choice(win, st, &format!("f_reminder:{i}"));
        }
        Key::AddReminder => reminder_choice(win, st, "f_reminder:new"),
        Key::Calendar => {
            let cals = writable_calendars(st);
            choose(
                win,
                st,
                "f_calendar",
                &w("ca_calendar"),
                cals.iter()
                    .map(|(id, n)| (id.to_string(), n.clone()))
                    .collect(),
                &e.calendar.to_string(),
            );
        }
        Key::Colour | Key::ShColour => {
            let now = shift.as_ref().map(|s| s.colour).unwrap_or(e.color);
            crate::open_colour(
                win,
                &w("ca_colour"),
                "cal_event_colour",
                &PALETTE,
                (now as u32) & 0xFF_FFFF,
            );
        }
        Key::Status => choose(
            win,
            st,
            "f_status",
            &w("ca_status"),
            vec![
                ("1".into(), w("ca_confirmed")),
                ("0".into(), w("ca_tentative")),
                ("2".into(), w("ca_cancelled")),
            ],
            &e.status.to_string(),
        ),
        Key::ShowAs => choose(
            win,
            st,
            "f_show_as",
            &w("ca_show_me_as"),
            vec![("0".into(), w("ca_busy")), ("1".into(), w("ca_free"))],
            &e.availability.to_string(),
        ),
        Key::Privacy => choose(
            win,
            st,
            "f_privacy",
            &w("ca_privacy"),
            vec![
                ("0".into(), w("ca_default")),
                ("2".into(), w("ca_private")),
                ("3".into(), w("ca_public")),
            ],
            &e.access_level.to_string(),
        ),
        Key::ShStart | Key::ShEnd => {
            let s = shift.unwrap_or_default();
            let t = calendar::shifts::parse_hm(if key == Key::ShStart {
                &s.start
            } else {
                &s.end
            })
            .unwrap_or(Time::constant(9, 0, 0, 0));
            ask_time(
                win,
                st,
                phone,
                if key == Key::ShStart {
                    "sh_start"
                } else {
                    "sh_end"
                },
                t.hour() as u32,
                t.minute() as u32,
                &w(if key == Key::ShStart {
                    "ca_shift_starts"
                } else {
                    "ca_shift_finishes"
                }),
            );
        }
        Key::ShCalendar => {
            let cals = writable_calendars(st);
            let mut opts = vec![("-1".to_string(), w("ca_shift_calendar"))];
            opts.extend(
                cals.iter()
                    .filter(|c| c.0 > 0)
                    .map(|(id, n)| (id.to_string(), n.clone())),
            );
            choose(
                win,
                st,
                "sh_calendar",
                &w("ca_calendar"),
                opts,
                &shift.map(|s| s.calendar).unwrap_or(-1).to_string(),
            );
        }
        Key::ShReminder => reminder_choice(win, st, "sh_reminder"),
        Key::ShDelete => {
            let name = shift.map(|s| s.name).unwrap_or_default();
            confirm(
                win,
                st,
                "delete_shift",
                &fill("ca_shift_delete_title", &[&name]),
                &w("ca_shift_delete_body"),
                &w("ca_delete"),
                &w("cancel"),
                true,
            );
        }
        _ => {}
    }
}

fn reminder_choice(win: &CalendarWindow, st: &mut Ui, what: &str) {
    let mut opts: Vec<(String, String)> = Vec::new();
    if what.ends_with(":new") || what == "sh_reminder" || what.starts_with("f_reminder") {
        opts.push(("-1".into(), w("ca_reminder_off")));
    }
    for m in [0i32, 5, 10, 15, 30, 60, 120, 1440, 2880, 10080] {
        opts.push((m.to_string(), calendar::format::reminder(m)));
    }
    choose(win, st, what, &w("ca_reminders"), opts, "10");
}

fn set_form_time(
    st: &mut Ui,
    phone: &dyn AppPhone,
    start: bool,
    date: Option<Date>,
    hm: Option<(i8, i8)>,
) {
    let z = tz(phone);
    let Some(f) = st.v.form.as_mut() else { return };
    let e = &mut f.e;
    let ts = if start { e.start_ts } else { e.end_ts };
    let cur = time::zoned(ts, &z);
    let d = date.unwrap_or(cur.date());
    let t = hm
        .and_then(|(h, m)| Time::new(h, m, 0, 0).ok())
        .unwrap_or(cur.time());
    let new = if e.all_day() {
        if start {
            time::start_of_day(d, &z)
        } else {
            time::noon(d, &z)
        }
    } else {
        time::at(d, t, &z)
    };
    if start {
        let length = e.end_ts - e.start_ts;
        e.start_ts = new;
        e.end_ts = if e.is_task() {
            new
        } else {
            new + length.max(0)
        };
    } else {
        e.end_ts = new;
    }
}

// ---------------------------------------------------------------- event details

/// Opens an event's details.
pub(crate) fn show_details(
    win: &CalendarWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    id: i64,
    start: i64,
) {
    let z = tz(phone);
    let today = crate::today_date();
    let h24 = h24(st, phone);
    if id < 0 && st.v.accounts.1.is_empty() {
        st.v.accounts = {
            let t = st.t();
            calendar_logic::accounts::account_events(&t, phone)
        };
    }
    let found = {
        let t = st.t();
        t.event(id)
            .cloned()
            .or_else(|| st.v.accounts.1.iter().find(|e| e.id == id).cloned())
    };
    let Some(e) = found else {
        crate::go_back(win, st, phone);
        return;
    };
    st.v.details = (id, start);
    let start = if start == 0 { e.start_ts } else { start };
    let end = start + (e.end_ts - e.start_ts);
    let (cal, why, can_edit, done, status_line) = {
        let t = st.t();
        let cal = t
            .calendar(e.calendar)
            .cloned()
            .or_else(|| st.v.accounts.0.iter().find(|c| c.id == e.calendar).cloned());
        let why = t
            .state
            .household
            .why_not(Some(e.calendar), Some(e.calendar));
        let link = t.state.links.iter().any(|l| l.calendar_id == e.calendar)
            || t.state
                .household
                .house_caps
                .get(&e.calendar)
                .map(|c| c.kind == "link")
                .unwrap_or(false);
        let owner = t
            .state
            .household
            .house_caps
            .get(&e.calendar)
            .map(|c| c.owner.clone())
            .unwrap_or_default();
        let names = phone.client().map(|c| c.people()).unwrap_or_default();
        let who = names
            .iter()
            .find(|(p, _)| *p == owner)
            .map(|(_, n)| n.clone())
            .unwrap_or_else(|| w("ca_someone"));
        let why_words = if link {
            w("ca_link_why")
        } else {
            match why {
                Some("ch_ha_read_only") => w("ca_ha_why"),
                Some(_) => fill("ca_view_only_why", &[&who]),
                None => String::new(),
            }
        };
        let can = why.is_none() && !link;
        let done = calendar::repeat::ticked(&e, start, &t.ticked);
        let facts = calendar::status::Facts {
            joined: crate::Ui::joined(phone),
            synced: t.state.own.last_sync > 0,
            house: Some(&t.state.household),
            links: t.state.links.iter().map(|l| l.calendar_id).collect(),
            names,
            share_label: None,
        };
        let line = cal
            .as_ref()
            .map(|c| {
                if c.id < 0 {
                    calendar::status::of_account(&c.caldav_email)
                } else {
                    calendar::status::of(&facts, c)
                }
            })
            .unwrap_or_default();
        (cal, why_words, can, done, line)
    };
    win.set_d_title(e.title.clone().into());
    win.set_d_date(calendar::format::day_long(time::date_of(start, &z), today.year()).into());
    win.set_d_when(calendar::format::when(&e, start, end, h24, &z, today.year()).into());
    win.set_d_colour(col(if e.color != 0 {
        e.color
    } else {
        cal.as_ref().map(|c| c.color).unwrap_or(0)
    }));
    win.set_d_can_edit(can_edit);
    win.set_d_why(why.into());
    let mut cards = Vec::new();
    let card = |label: &str, text: &str, tap: bool| Detail {
        label: label.into(),
        text: text.into(),
        colour: Color::default(),
        has_colour: false,
        tap,
    };
    if !e.location.is_empty() {
        cards.push(card(&w("ca_place"), &e.location, true));
    }
    if e.repeats() {
        cards.push(card(
            &w("ca_repeat"),
            &calendar::format::repeat(&e, &z),
            false,
        ));
    }
    if !e.reminders().is_empty() {
        let list: Vec<String> = e
            .reminders()
            .iter()
            .map(|r| calendar::format::reminder(r.minutes))
            .collect();
        cards.push(card(&w("ca_reminders"), &list.join(", "), false));
    }
    if !e.attendees.is_empty() {
        let list: Vec<&str> = e.attendees.iter().map(|a| a.shown()).collect();
        cards.push(card(&w("ca_people"), &list.join(", "), false));
    }
    if let Some(c) = &cal {
        let mut d = card(
            &w("ca_calendar"),
            &format!("{}\n{status_line}", c.shown()),
            false,
        );
        d.colour = col(c.color);
        d.has_colour = true;
        cards.push(d);
    }
    if !e.description.is_empty() {
        let has_link = e.description.contains("http://") || e.description.contains("https://");
        cards.push(card(&w("ca_description"), &e.description, has_link));
    }
    win.set_d_cards(model(cards));
    win.set_d_task(e.is_task() && can_edit);
    win.set_d_done_label(
        w(if done {
            "ca_mark_not_done"
        } else {
            "ca_mark_done"
        })
        .into(),
    );
    win.set_screen(11);
}

fn delete_event(win: &CalendarWindow, st: &mut Ui, phone: &dyn AppPhone, which: Which) {
    let (id, _) = st.v.details;
    if id < 0 {
        let e = st.v.accounts.1.iter().find(|e| e.id == id).cloned();
        if let Some(e) = e {
            if let Err(p) = calendar_logic::accounts::delete_from_account(phone, &e) {
                say(win, Some(p));
                return;
            }
        }
        changed(st, phone);
        crate::go_back(win, st, phone);
        return;
    }
    let r = {
        let mut t = st.t();
        act::delete(&mut t, phone, id, which)
    };
    crate::go_back(win, st, phone);
    match r {
        Ok(u) => {
            say_undo(win, st, &w("ca_moved_to_bin"), u);
            changed(st, phone);
        }
        Err(p) => say(win, Some(p.0)),
    }
}

// ---------------------------------------------------------------- Calendars and Calendar's pages

fn page_frame(
    win: &CalendarWindow,
    title: &str,
    searchable: bool,
    hint: &str,
    more: bool,
    main: &str,
    empty: &str,
) {
    win.set_page_title(title.into());
    win.set_page_searchable(searchable);
    win.set_page_search_hint(hint.into());
    win.set_page_has_more(more);
    win.set_page_main(main.into());
    win.set_page_empty(empty.into());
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

/// The tick's colour on a calendar's square: white on a dark colour, near-black on a light one, so it always shows.
pub(crate) fn tick_ink(argb: i32) -> Color {
    let c = (argb as u32) & 0xFF_FFFF;
    let (r, g, b) = ((c >> 16) & 0xFF, (c >> 8) & 0xFF, c & 0xFF);
    // perceived brightness (ITU-R BT.601), 0 to 255
    let light = (299 * r + 587 * g + 114 * b) / 1000;
    if light > 160 {
        Color::from_rgb_u8(0x1C, 0x1B, 0x1F)
    } else {
        Color::from_rgb_u8(0xFF, 0xFF, 0xFF)
    }
}

/// The one Calendars screen (handover §5.6).
pub(crate) fn show_calendars(win: &CalendarWindow, st: &mut Ui, phone: &dyn AppPhone) {
    st.v.accounts = {
        let t = st.t();
        calendar_logic::accounts::account_events(&t, phone)
    };
    let q = st.v.page_search.trim().to_lowercase();
    let mut rows = Vec::new();
    let mut keys = Vec::new();
    {
        let t = st.t();
        let names = phone.client().map(|c| c.people()).unwrap_or_default();
        let facts = calendar::status::Facts {
            joined: crate::Ui::joined(phone),
            synced: t.state.own.last_sync > 0,
            house: Some(&t.state.household),
            links: t.state.links.iter().map(|l| l.calendar_id).collect(),
            names,
            share_label: None,
        };
        // "Synced 20 minutes ago": the last whole round with Plenty Connect
        let ago = (t.state.own.last_sync > 0)
            .then(|| plenty_ui::settings::ago(t.state.own.last_sync, phone.now()));
        let shown = t.shown_calendars();
        let picked = t.state.settings.account_calendars();
        let waiting = ticks_waiting();
        let mut all: Vec<(calendar::status::Group, Calendar, String, bool)> = t
            .calendars
            .iter()
            .map(|c| {
                (
                    calendar::status::group(&facts, c, false),
                    c.clone(),
                    calendar::status::row_line(&facts, c, false, ago.as_deref()),
                    shown.contains(&c.id),
                )
            })
            .collect();
        all.extend(st.v.accounts.0.iter().map(|c| {
            (
                calendar::status::Group::Phone,
                c.clone(),
                calendar::status::row_line(&facts, c, true, None),
                picked.contains(&-c.id),
            )
        }));
        all.sort_by(|a, b| {
            (a.0, a.1.shown().to_lowercase()).cmp(&(b.0, b.1.shown().to_lowercase()))
        });
        for g in calendar::status::Group::ALL {
            let list: Vec<&(calendar::status::Group, Calendar, String, bool)> = all
                .iter()
                .filter(|x| x.0 == g)
                .filter(|x| {
                    q.is_empty()
                        || x.1.shown().to_lowercase().contains(&q)
                        || x.2.to_lowercase().contains(&q)
                })
                .collect();
            // an empty group is left out, except Shared, Linked and Local, whose notes say how to fill them
            if list.is_empty()
                && (!q.is_empty()
                    || matches!(
                        g,
                        calendar::status::Group::Account
                            | calendar::status::Group::HomeAssistant
                            | calendar::status::Group::Phone
                    )
                    || (g == calendar::status::Group::Shared && !facts.joined))
            {
                continue;
            }
            rows.push(prow(1, &g.title(), &g.note()));
            keys.push(String::new());
            if list.is_empty() {
                let note = match g {
                    calendar::status::Group::Shared => w("cs_none_shared"),
                    calendar::status::Group::Linked => w("cl_note"),
                    calendar::status::Group::Local => w("cs_local_note"),
                    _ => String::new(),
                };
                if !note.is_empty() {
                    rows.push(prow(2, &note, ""));
                    keys.push(String::new());
                }
            }
            for (_, c, line, on) in list {
                let mut r = prow(0, &c.shown(), line);
                r.colour = col(c.color);
                r.ink = tick_ink(c.color);
                r.on = waiting
                    .iter()
                    .rev()
                    .find(|x| x.0 == c.id)
                    .map(|x| x.1)
                    .unwrap_or(*on);
                r.has_more = c.id > 0;
                rows.push(r);
                keys.push(format!("cal:{}", c.id));
            }
        }
        // "Show in other apps" is a setting now: Settings › Calendar › Calendars (CAL-08)
    }
    st.v.rows = keys;
    page_frame(
        win,
        &w("ca_calendars"),
        true,
        &w("ca_search_calendars"),
        true,
        &format!("+ {}", w("ca_new_calendar")),
        &w("ca_no_calendars_match"),
    );
    win.set_page_rows(model(rows));
    win.set_screen(10);
}

/// One of Calendar's pages: `shifts`, `holidays`, `holiday:<country>`, `accounts`, `link:<id>`, `export`.
pub(crate) fn show_page(win: &CalendarWindow, st: &mut Ui, phone: &dyn AppPhone, key: &str) {
    if crate::extras::show_page(win, st, phone, key) {
        return;
    }
    let h24 = h24(st, phone);
    let mut rows = Vec::new();
    let mut keys = Vec::new();
    let mut main = String::new();
    let mut title = String::new();
    let mut searchable = false;
    let mut hint = String::new();
    let q = st.v.page_search.trim().to_lowercase();
    match key {
        "shifts" => {
            title = w("ca_shifts");
            let t = st.t();
            rows.push(prow(2, &w("ca_shifts_line"), ""));
            keys.push(String::new());
            for s in &t.shifts {
                let mut r = prow(
                    0,
                    &s.name,
                    &format!("{} · {}", s.hours(h24), act::shift_uses(&t, &s.id)),
                );
                let colour = if s.colour != 0 {
                    s.colour
                } else {
                    t.calendar(act::shift_calendar(&t, s))
                        .map(|c| c.color)
                        .unwrap_or(0)
                };
                r.colour = col(colour);
                r.on = true;
                r.has_more = true;
                rows.push(r);
                keys.push(format!("shift:{}", s.id));
            }
            let cal = t.state.settings.int("shift_calendar");
            let cal_words = t
                .calendar(cal)
                .map(|c| c.shown())
                .unwrap_or_else(|| w("co_default_calendar"));
            let mut r = prow(3, &w("ca_shift_calendar"), "");
            r.value = cal_words.into();
            rows.push(r);
            keys.push("shift_calendar".into());
            let rem = t.state.settings.int("shift_reminder") as i32;
            let mut r = prow(3, &w("ca_shift_reminder"), "");
            r.value = if rem < 0 {
                w("ca_reminder_off")
            } else {
                calendar::format::reminder(rem)
            }
            .into();
            rows.push(r);
            keys.push("shift_reminder".into());
            if let Some(note) = calendar_logic::pages::connect_note(&t, crate::Ui::joined(phone)) {
                rows.push(prow(2, &note, ""));
                keys.push(String::new());
            }
            main = format!("+ {}", w("ca_new_shift"));
        }
        "holidays" => {
            title = w("ca_holidays");
            searchable = true;
            hint = w("ca_holidays_search");
            rows.push(prow(2, &w("ca_holidays_notice"), ""));
            keys.push(String::new());
            let chosen = st.t().state.holidays.clone();
            for (place, _) in &chosen {
                let mut r = prow(5, &calendar_logic::pages::holidays_title(place), "");
                r.on = true;
                rows.push(r);
                keys.push(format!("chosen:{place}"));
            }
            for c in calendar::holidays::countries(&st.country) {
                if !q.is_empty() && !c.name.to_lowercase().contains(&q) {
                    continue;
                }
                rows.push(prow(3, &c.name, ""));
                keys.push(format!("country:{}", c.key));
            }
        }
        k if k.starts_with("holiday:") => {
            let country = k.trim_start_matches("holiday:").to_string();
            title = country.clone();
            let chosen = st.t().state.holidays.clone();
            let on = |p: &str| chosen.iter().any(|(x, _)| x == p);
            rows.push(prow(1, &w("ca_public_holidays"), ""));
            keys.push(String::new());
            let mut r = prow(5, &country, "");
            r.on = on(&country);
            rows.push(r);
            keys.push(format!("place:{country}"));
            let regions = calendar::holidays::regions(&country);
            if !regions.is_empty() {
                rows.push(prow(1, &w("ca_regional_holidays"), ""));
                keys.push(String::new());
                // Australia's states list the national days too: said, so ticking both isn't needed
                let line = if country == "Australia" {
                    "Includes the national days"
                } else {
                    ""
                };
                for p in regions {
                    let mut r = prow(5, &p.name, line);
                    r.on = on(&p.key);
                    rows.push(r);
                    keys.push(format!("place:{}", p.key));
                }
            }
            rows.push(prow(1, &w("ca_other_days"), ""));
            keys.push(String::new());
            let other = chosen.iter().any(|(p, o)| p.starts_with(&country) && *o);
            let mut r = prow(5, &w("ca_other_days"), "Mother's Day, Father's Day");
            r.on = other;
            rows.push(r);
            keys.push(format!("other:{country}"));
        }
        "accounts" => {
            title = w("ca_which_calendars");
            let picked = st.t().state.settings.account_calendars();
            for c in calendar_logic::accounts::all_account_calendars(phone) {
                let mut r = prow(5, &c.name, &c.account);
                r.on = picked.contains(&c.id);
                r.colour = col(c.colour as i32);
                rows.push(r);
                keys.push(format!("acc:{}", c.id));
            }
            if rows.is_empty() {
                rows.push(prow(2, &w("cp_none"), ""));
                keys.push(String::new());
            }
        }
        k if k.starts_with("link:") => {
            let id = k.trim_start_matches("link:");
            let t = st.t();
            if let Some(l) = t.state.links.iter().find(|l| l.id == id) {
                title = l.name.clone();
                // the web address it's followed from, changeable here ("Change web address", decision 12)
                rows.push(prow(
                    3,
                    &w("ca_web_address"),
                    &calendar::links::shown(&l.url),
                ));
                keys.push("link_address".into());
                let last = if l.fetched == 0 {
                    w("cl_not_yet")
                } else if let Some(p) = &l.problem {
                    fill("cl_problem", &[p])
                } else {
                    count("ca_n_events", l.events)
                };
                let mut r = prow(3, &w("ca_last_fetched"), &last);
                r.value = SharedString::new();
                rows.push(r);
                keys.push(String::new());
                let mut r = prow(3, &w("ca_fetch_it"), "");
                r.value = w(match l.every {
                    e if e <= 1 => "cl_hourly",
                    e if e >= 168 => "cl_weekly",
                    _ => "cl_daily",
                })
                .into();
                rows.push(r);
                keys.push("link_every".into());
                rows.push(prow(3, &w("ca_refresh_now"), ""));
                keys.push("link_refresh".into());
                if t.state
                    .household
                    .features
                    .contains(calendar::wire::FEATURE_LINKS)
                    && crate::Ui::joined(phone)
                {
                    rows.push(prow(3, &w("cl_share_family"), &w("cl_share_family_info")));
                    keys.push("link_share".into());
                }
                let mut r = prow(3, &w("ca_remove_link"), "");
                r.danger = true;
                rows.push(r);
                keys.push("link_remove".into());
            }
        }
        "export" => {
            title = w("ca_export_what");
            let t = st.t();
            rows.push(prow(1, &w("ca_calendars"), ""));
            keys.push(String::new());
            for c in &t.calendars {
                let mut r = prow(5, &c.shown(), "");
                r.on = st.v.export_calendars.contains(&c.id);
                r.colour = col(c.color);
                rows.push(r);
                keys.push(format!("exp:{}", c.id));
            }
            let (ev, tk, past) = st.v.export_flags;
            for (label, on, k) in [
                (w("ca_export_events"), ev, "exp_events"),
                (w("ca_export_tasks"), tk, "exp_tasks"),
                (w("ca_export_past"), past, "exp_past"),
            ] {
                let mut r = prow(5, &label, "");
                r.on = on;
                rows.push(r);
                keys.push(k.into());
            }
            main = w("ca_save");
        }
        "files" => {
            title = w("ca_bring_in");
            for (i, f) in st.v.files.iter().enumerate() {
                let (n, _) =
                    calendar_logic::data::ics_preview(&String::from_utf8_lossy(&f.bytes), phone);
                rows.push(prow(
                    3,
                    &f.name,
                    &fill(
                        "ca_file_events",
                        &[&f.name, &count("ca_n_events", n as i64)],
                    ),
                ));
                keys.push(format!("file:{i}"));
            }
            main = w("ci_bring_in");
        }
        _ => {}
    }
    st.v.rows = keys;
    page_frame(win, &title, searchable, &hint, false, &main, "");
    win.set_page_rows(model(rows));
    win.set_screen(14);
}

fn new_calendar(win: &CalendarWindow, st: &mut Ui, _phone: &dyn AppPhone) {
    st.v.calendar_draft = Some((0, String::new(), 0xFF2E_2A6Bu32 as i32, false));
    ask_text(
        win,
        st,
        "new_calendar",
        &w("ca_new_calendar"),
        "",
        &w("ca_title"),
        "",
        &w("ca_next"),
        false,
    );
}

fn add_link(win: &CalendarWindow, st: &mut Ui) {
    st.v.link_draft = (String::new(), String::new());
    ask_text(
        win,
        st,
        "link_url",
        &w("ca_add_link"),
        "",
        &w("ca_calendar_link"),
        "",
        &w("ca_next"),
        false,
    );
}

fn bring_in(win: &CalendarWindow, phone: &dyn AppPhone) {
    let w3 = win.as_weak();
    phone.pick_files(
        "*/*",
        Box::new(move |got| {
            if !got.is_empty() {
                crate::hand_in(&w3, "ics", got);
            }
        }),
    );
}

/// An .ics file opened from another app.
pub(crate) fn ics_opened(win: &CalendarWindow, st: &mut Ui, phone: &dyn AppPhone, address: &str) {
    if let Some(p) = phone.read_file(address) {
        st.v.files = vec![p];
        push(st, Place::Page("files".into()));
        show_page(win, st, phone, "files");
    }
}

fn calendar_menu(win: &CalendarWindow, st: &mut Ui, phone: &dyn AppPhone, id: i64) {
    let is_link = st.t().state.links.iter().any(|l| l.calendar_id == id);
    let mut items = vec![(w("ca_edit"), format!("edit:{id}"), false)];
    if crate::extras::feed_possible(st, phone, id) {
        items.push((w("cs_link_row"), format!("feed:{id}"), false));
    }
    if is_link {
        items.push((w("ca_link_settings"), format!("link:{id}"), false));
    }
    items.push((w("ca_send_copy"), format!("send:{id}"), false));
    items.push((w("ca_delete_calendar"), format!("delete:{id}"), true));
    menu(win, st, "calendar", items);
}

// ---------------------------------------------------------------- a calendar's tick square (CAL-02)

/// The ticks not kept yet (calendar id, shown), newest last, and the quiet timer that keeps them.
type Ticks = (Vec<(i64, bool)>, Option<slint::Timer>);

thread_local! {
    static TICKS: RefCell<Ticks> = const { RefCell::new((Vec::new(), None)) };
}

/// How long after the last tap the ticks are kept and the reminders, widgets and sync brought up to date.
const TICK_QUIET_MS: u64 = 700;

/// The ticks still waiting to be kept, so a screen drawn meanwhile shows them as tapped.
fn ticks_waiting() -> Vec<(i64, bool)> {
    TICKS.with(|t| t.borrow().0.clone())
}

/// A tap on a calendar's tick square. Quick taps once crashed the app (Declan's review, CAL-02): each tap kept the
/// choice, re-planned every reminder, rebuilt the widgets, started a sync and swapped the whole list from inside the
/// tapped row's own callback, and keeping the choice waited on the lock a sync round holds over the network. Now the
/// one row flips at once, the choice waits in memory, and the work is done once, after a short quiet, never waiting
/// on a sync.
fn tick_calendar(
    win: &CalendarWindow,
    st: &Rc<RefCell<Ui>>,
    phone: &Rc<dyn AppPhone>,
    row: usize,
    id: i64,
    on: bool,
) {
    let rows = win.get_page_rows();
    if let Some(mut r) = rows.row_data(row) {
        r.on = on;
        rows.set_row_data(row, r);
    }
    let w2 = win.as_weak();
    let st2 = st.clone();
    let phone2 = phone.clone();
    TICKS.with(|t| {
        let mut t = t.borrow_mut();
        t.0.retain(|x| x.0 != id);
        t.0.push((id, on));
        let timer = t.1.get_or_insert_with(slint::Timer::default);
        timer.start(
            slint::TimerMode::SingleShot,
            std::time::Duration::from_millis(TICK_QUIET_MS),
            move || keep_ticks(&w2, &st2, &phone2),
        );
    });
}

/// Keeps the waiting ticks, then brings reminders, widgets and sync up to date once. If the screens or a sync are
/// busy, it tries again a moment later rather than waiting.
fn keep_ticks(w2: &slint::Weak<CalendarWindow>, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    let again = {
        let (w3, st3, phone3) = (w2.clone(), st.clone(), phone.clone());
        move || {
            slint::Timer::single_shot(std::time::Duration::from_millis(500), move || {
                keep_ticks(&w3, &st3, &phone3)
            })
        }
    };
    let Ok(s) = st.try_borrow() else {
        again();
        return;
    };
    let k = s.k.clone();
    let mut t = match k.try_lock() {
        Ok(t) => t,
        Err(std::sync::TryLockError::Poisoned(e)) => e.into_inner(),
        Err(std::sync::TryLockError::WouldBlock) => {
            drop(s);
            again();
            return;
        }
    };
    let ticks = TICKS.with(|x| std::mem::take(&mut x.borrow_mut().0));
    if ticks.is_empty() {
        return;
    }
    for (id, on) in ticks {
        if id < 0 {
            // a phone account's calendar: its tick is Which calendars
            let mut picked = t.state.settings.account_calendars();
            picked.retain(|x| *x != -id);
            if on {
                picked.push(-id);
            }
            let text: Vec<String> = picked.iter().map(|x| x.to_string()).collect();
            t.state.settings.set(
                "caldav_synced_calendar_ids",
                serde_json::json!(text.join(",")),
            );
        } else {
            t.set_calendar_shown(id, on);
        }
    }
    let _ = t.save_state();
    drop(t);
    changed(&s, phone.as_ref());
}

fn mirror_now(st: &Ui, phone: &dyn AppPhone) {
    let t = st.t();
    let _ = calendar_logic::accounts::mirror(&t, phone);
}

// ---------------------------------------------------------------- Add shifts

/// Add shifts (handover §5.13).
pub(crate) fn show_shifts(win: &CalendarWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let z = tz(phone);
    let h24 = h24(st, phone);
    let first = first_day(st, phone);
    let today = crate::today_date();
    let month =
        st.v.shifts
            .month
            .unwrap_or_else(|| st.v.at.first_of_month());
    st.v.shifts.month = Some(month);
    let (shifts, cal_name, existing, colours) = {
        let t = st.t();
        let cal =
            st.v.shifts
                .calendar
                .or_else(|| t.shifts.first().map(|s| act::shift_calendar(&t, s)));
        let name = cal
            .and_then(|c| t.calendar(c))
            .map(|c| c.shown())
            .unwrap_or_default();
        let existing: Vec<(Date, String, i32)> = t
            .events
            .iter()
            .filter(|e| !e.shift.is_empty())
            .map(|e| (time::date_of(e.start_ts, &z), e.title.clone(), e.color))
            .collect();
        let colours: Vec<i32> = t
            .shifts
            .iter()
            .map(|s| {
                if s.colour != 0 {
                    s.colour
                } else {
                    t.calendar(act::shift_calendar(&t, s))
                        .map(|c| c.color)
                        .unwrap_or(0)
                }
            })
            .collect();
        (t.shifts.clone(), name, existing, colours)
    };
    win.set_s_title(w("ca_add_shifts").into());
    win.set_s_pick_label(w("ca_shifts_pick").into());
    win.set_s_goes_in(fill("ca_shifts_goes_in", &[&cal_name]).into());
    win.set_s_new_label(format!("+ {}", w("ca_new_shift")).into());
    win.set_s_empty(w("ca_shifts_empty").into());
    win.set_s_usual_label(w("ca_shifts_usual").into());
    let picked = st.v.shifts.picked.min(shifts.len().saturating_sub(1));
    let tiles: Vec<ShiftTile> = shifts
        .iter()
        .enumerate()
        .map(|(i, s)| ShiftTile {
            name: s.name.clone().into(),
            hours: s.hours(h24).into(),
            colour: col(colours.get(i).copied().unwrap_or(0)),
            picked: i == picked,
        })
        .collect();
    let pairs: Vec<ShiftPair> = tiles
        .chunks(2)
        .enumerate()
        .map(|(i, c)| ShiftPair {
            left: c.first().cloned().unwrap_or(ShiftTile {
                name: SharedString::new(),
                hours: SharedString::new(),
                colour: Color::default(),
                picked: false,
            }),
            right: c.get(1).cloned().unwrap_or(ShiftTile {
                name: SharedString::new(),
                hours: SharedString::new(),
                colour: Color::default(),
                picked: false,
            }),
            two: c.len() == 2,
            at: (i * 2) as i32,
        })
        .collect();
    win.set_s_pairs(model(pairs));
    let cells = month_cells(month, first);
    let days: Vec<CalDay> = cells
        .iter()
        .map(|d| {
            let mut c = day_cell(*d, &[], &z, today, d.month() == month.month(), false);
            if let Some((_, sid)) = st.v.shifts.picks.iter().find(|(x, _)| x == d) {
                if let Some(i) = shifts.iter().position(|s| &s.id == sid) {
                    let colour = colours.get(i).copied().unwrap_or(0);
                    c.mark = shifts
                        .get(i)
                        .map(|s| s.name.clone())
                        .unwrap_or_default()
                        .into();
                    c.mark_colour = col(colour);
                    c.mark_ink = col_rgb(calendar::model::text_on(colour));
                    c.has_mark = true;
                }
            } else if let Some((_, title, colour)) = existing.iter().find(|(x, _, _)| x == d) {
                c.mark = title.clone().into();
                c.mark_colour = col(*colour);
                c.mark_ink = col_rgb(calendar::model::text_on(*colour));
                c.has_mark = true;
                c.mark_muted = true;
            }
            c
        })
        .collect();
    st.v.shifts.cells = cells;
    win.set_s_days(model(days));
    win.set_weekdays(crate::strings(
        plenty_ui::calendar::letters(first)
            .iter()
            .map(|s| s.to_string())
            .collect(),
    ));
    win.set_s_month(
        calendar::format::month_title(month.year(), month.month(), today.year()).into(),
    );
    let n = st.v.shifts.picks.len() as i64;
    win.set_s_add_label(count("ca_add_n_shifts", n).into());
    win.set_s_can_add(n > 0);
    win.set_screen(13);
}

fn edit_shift(win: &CalendarWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    let s = st.t().shifts.iter().find(|s| s.id == id).cloned();
    let s = s.unwrap_or(Shift {
        start: "09:00".into(),
        end: "17:00".into(),
        calendar: -1,
        reminder: -1,
        ..Shift::default()
    });
    let e = Event::new();
    open_form(win, st, phone, e, 0, Some(s));
}

// ---------------------------------------------------------------- what comes back from dialogs

pub(crate) fn menu_picked(
    win: &CalendarWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    v: &str,
) {
    match what {
        "add" | "view" | "menu" => bar_picked(win, st, phone, what, v),
        "held_day" => held_day(win, st, phone, v),
        "calendar" => {
            let (verb, id) = v.split_once(':').unwrap_or((v, "0"));
            let id: i64 = id.parse().unwrap_or(0);
            match verb {
                "edit" => {
                    let c = st.t().calendar(id).cloned();
                    if let Some(c) = c {
                        st.v.calendar_draft = Some((id, c.title.clone(), c.color, false));
                        ask_text(
                            win,
                            st,
                            "edit_calendar",
                            &w("ca_edit"),
                            "",
                            &w("ca_title"),
                            &c.title,
                            &w("ca_next"),
                            false,
                        );
                    }
                }
                "link" => {
                    let lid = st
                        .t()
                        .state
                        .links
                        .iter()
                        .find(|l| l.calendar_id == id)
                        .map(|l| l.id.clone());
                    if let Some(lid) = lid {
                        let key = format!("link:{lid}");
                        push(st, Place::Page(key.clone()));
                        show_page(win, st, phone, &key);
                    }
                }
                "feed" => crate::extras::open_feed(win, st, phone, id),
                "send" => {
                    // Send a copy: by QR code to another Plenty Calendar nearby, or as an .ics file (CAL-10)
                    let items = vec![
                        (w("ca_send_qr"), format!("qr:{id}"), false),
                        (w("ca_send_file"), format!("file:{id}"), false),
                    ];
                    menu(win, st, "send_how", items);
                }
                "delete" => {
                    // a whole calendar is a big delete: it asks, saying what goes with it (Standard §6.5, 20 Dec)
                    let (name, count) = {
                        let t = st.t();
                        (
                            t.calendar(id).map(|c| c.title.clone()).unwrap_or_default(),
                            t.events.iter().filter(|e| e.calendar == id).count(),
                        )
                    };
                    let body = match count {
                        0 => w("ca_delete_calendar_body_empty"),
                        1 => w("ca_delete_calendar_body_one"),
                        n => fill("ca_delete_calendar_body_many", &[&n.to_string()]),
                    };
                    confirm(
                        win,
                        st,
                        &format!("delete_calendar:{id}"),
                        &fill("ca_delete_calendar_title", &[&name]),
                        &body,
                        &w("ca_delete_calendar"),
                        &w("cancel"),
                        true,
                    );
                }
                _ => {}
            }
        }
        "send_how" => {
            let (how, id) = v.split_once(':').unwrap_or((v, ""));
            let Ok(id) = id.parse::<i64>() else {
                return;
            };
            let (text, title) = {
                let t = st.t();
                (
                    calendar_logic::data::ics_out(&t, phone, &[id], true, true, true),
                    t.calendar(id).map(|c| c.title.clone()).unwrap_or_default(),
                )
            };
            if how == "qr" {
                crate::transfer::send_nearby(
                    win,
                    phone,
                    &fill("ca_send_qr_title", &[&title]),
                    &w("ca_send_qr_hint"),
                    text.into_bytes(),
                );
            } else {
                let name = if title.is_empty() {
                    "calendar.ics".to_string()
                } else {
                    format!("{title}.ics")
                };
                if let Err(e) =
                    phone.share_files(&[(name, "text/calendar".into(), text.into_bytes())])
                {
                    say(win, Some(e));
                }
            }
        }
        "calendars_more" => {
            match v {
                "scan" => {
                    crate::transfer::scan(win, phone);
                    return;
                }
                "show_all" | "hide_all" => {
                    {
                        let mut t = st.t();
                        let _ = act::show_all(&mut t, v == "show_all");
                    }
                    changed(st, phone);
                }
                "refresh" => phone.run_job(jobs::LINKS, true),
                "accounts" => {
                    st.nav = plenty_ui::shared::Nav::default();
                    st.nav.open(calendar_logic::pages::ACCOUNTS);
                    push(st, Place::Settings);
                    crate::show_settings(win, st, phone);
                    win.set_screen(1);
                    return;
                }
                _ => {}
            }
            show_calendars(win, st, phone);
        }
        "details" => match v {
            "duplicate" => {
                let (id, _) = st.v.details;
                let e = st.t().event(id).cloned();
                if let Some(e) = e {
                    open_form(win, st, phone, act::duplicate(&e), 0, None);
                }
            }
            "send" => {
                let (id, _) = st.v.details;
                let text = {
                    let t = st.t();
                    let list: Vec<Event> = t.event(id).cloned().into_iter().collect();
                    let info = |cid: i64| {
                        t.calendar(cid).map(|c| calendar::ics::CalendarInfo {
                            title: c.title.clone(),
                            color: c.color,
                        })
                    };
                    calendar::ics::write(
                        &list,
                        &info,
                        calendar_logic::phone::now_secs(phone),
                        &tz(phone),
                    )
                };
                if let Err(e) = phone.share_files(&[(
                    "event.ics".into(),
                    "text/calendar".into(),
                    text.into_bytes(),
                )]) {
                    say(win, Some(e));
                }
            }
            "delete" => {
                let (id, _) = st.v.details;
                let repeats = st.t().event(id).map(|e| e.repeats()).unwrap_or(false);
                if repeats {
                    st.confirming = Some("delete_which".into());
                    win.set_confirm_title(w("ca_delete_which").into());
                    win.set_confirm_body(SharedString::new());
                    win.set_confirm_button(w("ca_this_event").into());
                    win.set_confirm_other(w("ca_this_and_after").into());
                    win.set_confirm_cancel(w("ca_every_one").into());
                    win.set_confirm_danger(true);
                    win.set_dialog(5);
                } else if id < 0 {
                    // a phone account's event: it can't come back (family answer 36: warn first)
                    confirm(
                        win,
                        st,
                        "delete_account_event",
                        &w("cd_delete_title"),
                        &w("cd_why_account"),
                        &w("ca_delete"),
                        &w("cancel"),
                        true,
                    );
                } else {
                    delete_event(win, st, phone, Which::All);
                }
            }
            _ => {}
        },
        "shift" => {
            let (verb, id) = v.split_once(':').unwrap_or((v, ""));
            match verb {
                "change" => edit_shift(win, st, phone, id),
                "delete" => {
                    let name = st
                        .t()
                        .shifts
                        .iter()
                        .find(|s| s.id == id)
                        .map(|s| s.name.clone())
                        .unwrap_or_default();
                    let found = st.t().shifts.iter().find(|s| s.id == id).cloned();
                    st.v.form = Some(Form {
                        e: Event::new(),
                        at: 0,
                        original: Event::new(),
                        shift: found,
                        shift_original: None,
                        keys: Vec::new(),
                        problem: String::new(),
                    });
                    confirm(
                        win,
                        st,
                        "delete_shift",
                        &fill("ca_shift_delete_title", &[&name]),
                        &w("ca_shift_delete_body"),
                        &w("ca_delete"),
                        &w("cancel"),
                        true,
                    );
                }
                _ => {}
            }
        }
        _ => {}
    }
}

pub(crate) fn chose(win: &CalendarWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str, v: &str) {
    if crate::extras::chose(win, st, phone, what, v) {
        return;
    }
    let z = tz(phone);
    if let Some(f) = st.v.form.as_mut() {
        let e = &mut f.e;
        let mut done = true;
        match what {
            "f_zone" => e.time_zone = v.to_string(),
            "f_calendar" => {
                if let Ok(c) = v.parse() {
                    e.calendar = c;
                }
            }
            "f_status" => e.status = v.parse().unwrap_or(1),
            "f_show_as" => e.availability = v.parse().unwrap_or(0),
            "f_privacy" => e.access_level = v.parse().unwrap_or(0),
            "f_repeat" => {
                let d = time::date_of(e.start_ts, &z);
                let (i, r) = match v {
                    "day" => (calendar::model::DAY, 0),
                    "week" => (calendar::model::WEEK, calendar::repeat::day_bit(d)),
                    "month" => (calendar::model::MONTH, calendar::model::REPEAT_SAME_DAY),
                    "month_weekday" => (
                        calendar::model::MONTH,
                        calendar::model::REPEAT_ORDER_WEEKDAY_USE_LAST,
                    ),
                    "month_last" => (calendar::model::MONTH, calendar::model::REPEAT_LAST_DAY),
                    "year" => (calendar::model::YEAR, calendar::model::REPEAT_SAME_DAY),
                    "custom" => {
                        st.text_for = "f_repeat_rule".into();
                        let now = calendar::rrule::to_rule(e, &z);
                        ask_text(
                            win,
                            st,
                            "f_repeat_rule",
                            &w("ca_repeat_custom"),
                            "FREQ=WEEKLY;INTERVAL=2;BYDAY=MO,WE;COUNT=10",
                            &w("ca_repeat"),
                            &now,
                            &w("ca_save"),
                            false,
                        );
                        return;
                    }
                    _ => (0, 0),
                };
                e.repeat_interval = i;
                e.repeat_rule = r;
                if i == 0 {
                    e.repeat_limit = 0;
                }
            }
            "sh_calendar" => {
                if let Some(s) = f.shift.as_mut() {
                    s.calendar = v.parse().unwrap_or(-1);
                }
            }
            "sh_reminder" => {
                if let Some(s) = f.shift.as_mut() {
                    s.reminder = v.parse().unwrap_or(-1);
                }
            }
            w2 if w2.starts_with("f_reminder:") => {
                let m: i32 = v.parse().unwrap_or(-1);
                let mut list = e.reminders();
                match w2.trim_start_matches("f_reminder:").parse::<usize>() {
                    Ok(i) => {
                        if m < 0 {
                            if i < list.len() {
                                list.remove(i);
                            }
                        } else if let Some(r) = list.get_mut(i) {
                            r.minutes = m;
                        }
                    }
                    Err(_) => {
                        if m >= 0 {
                            list.push(Reminder {
                                minutes: m,
                                kind: REMINDER_NOTIFICATION,
                            });
                        }
                    }
                }
                e.set_reminders(&list);
            }
            _ => done = false,
        }
        if done {
            show_form(win, st, phone);
            return;
        }
    }
    match what {
        "shift_calendar" | "shift_reminder" | "default_calendar" => {
            {
                let mut t = st.t();
                let key = match what {
                    "default_calendar" => "default_event_type_id",
                    k => k,
                };
                t.state
                    .settings
                    .set(key, serde_json::json!(v.parse::<i64>().unwrap_or(-1)));
                let _ = t.save_state();
            }
            if what == "default_calendar" {
                crate::show_settings(win, st, phone);
            } else {
                show_page(win, st, phone, "shifts");
            }
        }
        "s_calendar" => {
            st.v.shifts.calendar = v.parse().ok();
            show_shifts(win, st, phone);
        }
        "link_every" => {
            if let Place::Page(key) = st.here.clone() {
                let id = key.trim_start_matches("link:").to_string();
                {
                    let mut t = st.t();
                    if let Some(l) = t.state.links.iter_mut().find(|l| l.id == id) {
                        l.every = v.parse().unwrap_or(24);
                    }
                    let _ = t.save_state();
                }
                show_page(win, st, phone, &key);
            }
        }
        "calendar_where" => {
            if let Some((id, title, colour, _)) = st.v.calendar_draft.take() {
                let phone_only = v == "phone";
                let share = if v == "shared" {
                    calendar::household::HOUSEHOLD_VIEW
                } else {
                    calendar::household::PRIVATE
                };
                let r = {
                    let mut t = st.t();
                    if id == 0 {
                        act::new_calendar(&mut t, phone, &title, colour, phone_only, share)
                            .map(|_| ())
                    } else {
                        if phone_only {
                            t.state.household.local_only.insert(id);
                        } else {
                            t.state.household.local_only.remove(&id);
                        }
                        act::edit_calendar(&mut t, phone, id, &title, colour, Some(share))
                    }
                };
                say(win, Some(r.map(|_| w("ca_saved")).unwrap_or_else(|e| e.0)));
                changed(st, phone);
                show_calendars(win, st, phone);
            }
        }
        "link_where" => {
            let (url, name) = st.v.link_draft.clone();
            let name = if name.trim().is_empty() {
                url.rsplit('/')
                    .next()
                    .unwrap_or("Calendar")
                    .trim_end_matches(".ics")
                    .to_string()
            } else {
                name
            };
            if v == "server" {
                let body = serde_json::json!({"name": name, "url": url, "color": "#2E2A6B", "refresh": "daily", "share": "household:view"});
                let r = phone
                    .client()
                    .map(|c| {
                        c.call("POST", "/api/v1/links", Some(&body))
                            .map(|_| ())
                            .map_err(|e| e.message)
                    })
                    .unwrap_or_else(|| Err(w("plenty_move_failed")));
                say(
                    win,
                    Some(r.map(|_| w("cl_added_server")).unwrap_or_else(|e| e)),
                );
                phone.run_job(jobs::SYNC, true);
            } else {
                {
                    let mut t = st.t();
                    let id = t.new_calendar_id();
                    let _ = t.save_calendar(
                        Calendar::new(id, &name, 0xFF2E_2A6Bu32 as i32),
                        phone.now(),
                    );
                    t.state.settings.set_shown(id, true);
                    t.state.household.local_only.insert(id);
                    t.state.links.push(calendar::links::Link {
                        id: format!("l{}", phone.now()),
                        name,
                        url,
                        color: 0xFF2E_2A6Bu32 as i32,
                        every: 24,
                        calendar_id: id,
                        ..calendar::links::Link::default()
                    });
                    let _ = t.save_state();
                }
                phone.run_job(jobs::LINKS, true);
                say(win, Some(w("cl_added")));
            }
            show_calendars(win, st, phone);
        }
        "import_into" => {
            let into: Option<i64> = v.parse().ok().filter(|x: &i64| *x > 0);
            let files = std::mem::take(&mut st.v.files);
            let mut said = Vec::new();
            for f in files {
                let text = String::from_utf8_lossy(&f.bytes).to_string();
                let r = {
                    let mut t = st.t();
                    calendar_logic::data::ics_in(&mut t, phone, &text, &f.name, into)
                };
                said.push(r.unwrap_or_else(|e| e.0));
            }
            say(win, Some(said.join(" ")));
            changed(st, phone);
            crate::go_back(win, st, phone);
        }
        "list_widget" => {
            {
                let mut t = st.t();
                t.state.settings.set(
                    "list_widget_view_to_open",
                    serde_json::json!(v.parse::<i64>().unwrap_or(DAILY_VIEW)),
                );
                let _ = t.save_state();
            }
            phone.widgets_changed();
            crate::show_settings(win, st, phone);
        }
        _ => {}
    }
}

pub(crate) fn confirmed(
    win: &CalendarWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
) -> bool {
    if crate::extras::confirmed(win, st, phone, what) {
        return true;
    }
    if let Some(id) = what.strip_prefix("delete_calendar:") {
        let id: i64 = id.parse().unwrap_or(0);
        let r = {
            let mut t = st.t();
            act::delete_calendar(&mut t, phone, id)
        };
        if let Ok(u) = r {
            say_undo(win, st, &w("ca_moved_to_bin"), u);
        }
        changed(st, phone);
        show_calendars(win, st, phone);
        return true;
    }
    match what {
        "save_which" => {
            let at = st.v.form.as_ref().map(|f| f.at).unwrap_or(0);
            finish_save(win, st, phone, Which::This(at));
        }
        "delete_which" => {
            let (_, at) = st.v.details;
            delete_event(win, st, phone, Which::This(at));
        }
        "delete_account_event" => delete_event(win, st, phone, Which::All),
        "delete_shift" => {
            let id =
                st.v.form
                    .as_ref()
                    .and_then(|f| f.shift.as_ref().map(|s| s.id.clone()))
                    .unwrap_or_default();
            {
                let mut t = st.t();
                let list: Vec<Shift> = t.shifts.iter().filter(|s| s.id != id).cloned().collect();
                let _ = t.save_shifts(list, phone.now());
            }
            st.v.form = None;
            changed(st, phone);
            if win.get_screen() == 12 {
                crate::go_back(win, st, phone);
            } else {
                show_page(win, st, phone, "shifts");
            }
        }
        "delete_all" => {
            let n = {
                let mut t = st.t();
                t.delete_all_events(phone.now()).unwrap_or(0)
            };
            let _ = n;
            say(win, Some(w("ca_delete_every_event_done")));
            changed(st, phone);
        }
        "link_remove" => {
            if let Place::Page(key) = st.here.clone() {
                let id = key.trim_start_matches("link:").to_string();
                {
                    let mut t = st.t();
                    let cal = t
                        .state
                        .links
                        .iter()
                        .find(|l| l.id == id)
                        .map(|l| l.calendar_id);
                    t.state.links.retain(|l| l.id != id);
                    if let Some(c) = cal {
                        let _ = t.forget_calendar(c);
                    }
                    let _ = t.save_state();
                }
                changed(st, phone);
                crate::go_back(win, st, phone);
            }
        }
        "mirror_off" => {
            {
                let mut t = st.t();
                t.state.own.mirror_on = false;
                let _ = t.save_state();
            }
            mirror_now(st, phone);
            show_calendars(win, st, phone);
        }
        _ => return false,
    }
    true
}

/// The dialog's other button: "This and the ones after".
pub(crate) fn confirmed_other(win: &CalendarWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str) {
    match what {
        "save_which" => {
            let at = st.v.form.as_ref().map(|f| f.at).unwrap_or(0);
            finish_save(win, st, phone, Which::After(at));
        }
        "delete_which" => {
            let (_, at) = st.v.details;
            delete_event(win, st, phone, Which::After(at));
        }
        _ => {}
    }
}

pub(crate) fn text_done(
    win: &CalendarWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    text: &str,
) {
    match what {
        "new_calendar" | "edit_calendar" => {
            if text.trim().is_empty() {
                return;
            }
            if let Some(d) = st.v.calendar_draft.as_mut() {
                d.1 = text.trim().to_string();
            }
            let c = st.v.calendar_draft.as_ref().map(|d| d.2).unwrap_or(0);
            crate::open_colour(
                win,
                &w("cp_colour"),
                "cal_calendar_colour",
                &PALETTE,
                (c as u32) & 0xFF_FFFF,
            );
        }
        k if k.starts_with("link_address:") => {
            if !calendar::links::looks_like_link(text) {
                say(win, Some(w("cl_bad_address")));
                return;
            }
            let id = k.trim_start_matches("link_address:").to_string();
            let url = calendar::links::clean(text);
            {
                let mut t = st.t();
                if let Some(l) = t.state.links.iter_mut().find(|l| l.id == id) {
                    if l.url != url {
                        l.url = url;
                        l.fetched = 0;
                        l.problem = None;
                    }
                }
                let _ = t.save_state();
            }
            phone.run_job(jobs::LINKS, true);
            say(win, Some(w("cl_refreshing")));
            show_page(win, st, phone, &format!("link:{id}"));
        }
        "link_url" => {
            if !calendar::links::looks_like_link(text) {
                say(win, Some(w("cl_bad_address")));
                return;
            }
            st.v.link_draft.0 = calendar::links::clean(text);
            ask_text(
                win,
                st,
                "link_name",
                &w("ca_add_link"),
                "",
                &w("ca_name_optional"),
                "",
                &w("ca_next"),
                false,
            );
        }
        "link_name" => {
            st.v.link_draft.1 = text.trim().to_string();
            let server = st
                .t()
                .state
                .household
                .features
                .contains(calendar::wire::FEATURE_LINKS)
                && crate::Ui::joined(phone);
            if server {
                choose(
                    win,
                    st,
                    "link_where",
                    &w("ca_add_link"),
                    vec![
                        ("server".into(), w("cl_for_household")),
                        ("phone".into(), w("cl_for_phone")),
                    ],
                    "server",
                );
            } else {
                chose(win, st, phone, "link_where", "phone");
            }
        }
        "f_repeat_rule" => {
            if let Some(f) = st.v.form.as_mut() {
                let r = calendar::rrule::Repeat::parse(text, f.e.start_ts, &tz(phone));
                f.e.repeat_interval = r.interval;
                f.e.repeat_rule = r.rule;
                f.e.repeat_limit = r.limit;
            }
            show_form(win, st, phone);
        }
        _ => {}
    }
}

pub(crate) fn time_picked(
    win: &CalendarWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    h: u32,
    m: u32,
) {
    match what {
        "f_start" | "f_end" => {
            set_form_time(st, phone, what == "f_start", None, Some((h as i8, m as i8)));
            show_form(win, st, phone);
        }
        "sh_start" | "sh_end" => {
            if let Some(s) = st.v.form.as_mut().and_then(|f| f.shift.as_mut()) {
                let hm = calendar::shifts::hm(
                    Time::new(h as i8, m as i8, 0, 0).unwrap_or(Time::midnight()),
                );
                if what == "sh_start" {
                    s.start = hm;
                } else {
                    s.end = hm;
                }
            }
            show_form(win, st, phone);
        }
        "default_start" => {
            {
                let mut t = st.t();
                t.state.settings.set(
                    "default_start_time",
                    serde_json::json!(i64::from(h) * 60 + i64::from(m)),
                );
                let _ = t.save_state();
            }
            crate::show_settings(win, st, phone);
        }
        _ => {}
    }
}

pub(crate) fn date_picked(
    win: &CalendarWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    d: Date,
) {
    match what {
        "go_to" => {
            st.v.at = d;
            show_main(win, st, phone);
        }
        "f_start" | "f_end" => {
            set_form_time(st, phone, what == "f_start", Some(d), None);
            show_form(win, st, phone);
        }
        _ => {}
    }
}

pub(crate) fn password_given(
    _win: &CalendarWindow,
    _st: &mut Ui,
    _phone: &dyn AppPhone,
    _what: &str,
    _text: &str,
) {
}

/// Calendar's own Settings actions. True when handled.
pub(crate) fn settings_action(
    win: &CalendarWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    id: &str,
) -> bool {
    match id {
        "pick_accounts" => {
            if !phone.calendar_allowed() {
                phone.ask("calendar");
                return true;
            }
            push(st, Place::Page("accounts".into()));
            show_page(win, st, phone, "accounts");
        }
        "open_davx" => {
            phone.open_app("at.bitfire.davdroid");
        }
        "get_davx" => phone.open_link("https://f-droid.org/packages/at.bitfire.davdroid/"),
        "add_account" => phone.open_system("add_account"),
        "pick_default_calendar" => {
            let mut opts = vec![("-1".to_string(), w("ca_last_used"))];
            opts.extend(
                writable_calendars(st)
                    .into_iter()
                    .filter(|c| c.0 > 0)
                    .map(|(i, n)| (i.to_string(), n)),
            );
            let now = st
                .t()
                .state
                .settings
                .int("default_event_type_id")
                .to_string();
            choose(
                win,
                st,
                "default_calendar",
                &w("co_default_calendar"),
                opts,
                &now,
            );
        }
        "pick_default_start" => {
            ask_time(
                win,
                st,
                phone,
                "default_start",
                9,
                0,
                &w("co_default_start"),
            );
        }
        "weekend_colour" => {
            let c = st.t().state.settings.int("highlight_weekends_color") as i32;
            crate::open_colour(
                win,
                &w("co_weekend_colour"),
                "highlight_weekends_color",
                &PALETTE,
                (c as u32) & 0xFF_FFFF,
            );
        }
        "add_widget_month" | "add_widget_list" | "add_widget_date" => {
            let provider = match id {
                "add_widget_month" => calendar_logic::widgets::MONTH,
                "add_widget_list" => calendar_logic::widgets::LIST,
                _ => calendar_logic::widgets::DATE,
            };
            if !phone.add_widget(provider) {
                say(
                    win,
                    Some("Touch and hold the home screen, then Widgets, then Calendar.".into()),
                );
            }
        }
        "add_tile" => say(
            win,
            Some("Pull down Quick Settings, tap the pencil, and drag New event into place.".into()),
        ),
        "ics_export" => {
            let all: Vec<i64> = st.t().calendars.iter().map(|c| c.id).collect();
            st.v.export_calendars = all;
            push(st, Place::Page("export".into()));
            show_page(win, st, phone, "export");
        }
        "ics_import" => bring_in(win, phone),
        "whats_stored" => {
            let body = calendar_logic::data::whats_stored(&st.t());
            confirm(
                win,
                st,
                "",
                &w("plenty_whats_stored"),
                &body,
                &w("ok"),
                "",
                false,
            );
        }
        "delete_all" => confirm(
            win,
            st,
            "delete_all",
            &w("co_delete_all"),
            &w("co_delete_all_sure"),
            &w("co_delete_all"),
            &w("cancel"),
            true,
        ),
        "calendar" | "contacts" => {
            if phone.allowed(id) {
                phone.open_system("app");
            } else {
                phone.ask(id);
            }
        }
        "list_widget_opens" => {
            let now = st
                .t()
                .state
                .settings
                .int("list_widget_view_to_open")
                .to_string();
            let opts = vec![
                (DAILY_VIEW.to_string(), w("ca_day")),
                (WEEKLY_VIEW.to_string(), w("ca_week")),
                (MONTHLY_VIEW.to_string(), w("ca_month")),
                (MONTHLY_DAILY_VIEW.to_string(), w("ca_month_day")),
                (YEARLY_VIEW.to_string(), w("ca_year")),
                (EVENTS_LIST_VIEW.to_string(), w("ca_list")),
                (calendar::settings::LAST_VIEW.to_string(), w("ca_last_view")),
            ];
            choose(
                win,
                st,
                "list_widget",
                &w("ca_list_widget_opens"),
                opts,
                &now,
            );
        }
        _ => return false,
    }
    true
}

/// A colour picked for Calendar's own things. True when it was.
pub(crate) fn colour_picked(
    win: &CalendarWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    key: &str,
    c: u32,
) -> bool {
    let argb = (0xFF00_0000 | c) as i32;
    match key {
        "cal_event_colour" => {
            if let Some(f) = st.v.form.as_mut() {
                match f.shift.as_mut() {
                    Some(s) => s.colour = argb,
                    None => f.e.color = argb,
                }
            }
            show_form(win, st, phone);
            true
        }
        "cal_calendar_colour" => {
            if let Some(d) = st.v.calendar_draft.as_mut() {
                d.2 = argb;
            }
            let joined = crate::Ui::joined(phone);
            let mut opts = vec![
                ("account".to_string(), w("ca_on_account")),
                ("shared".into(), w("ca_shared_family")),
            ];
            opts.push(("phone".into(), w("ca_phone_only")));
            if !joined {
                opts.retain(|o| o.0 != "shared");
            }
            choose(
                win,
                st,
                "calendar_where",
                &w("ca_where_kept"),
                opts,
                "account",
            );
            true
        }
        "highlight_weekends_color" => {
            {
                let mut t = st.t();
                t.state
                    .settings
                    .set("highlight_weekends_color", serde_json::json!(argb));
                let _ = t.save_state();
            }
            crate::show_settings(win, st, phone);
            true
        }
        _ => false,
    }
}

/// Files handed back from a picker.
pub(crate) fn file_in(win: &CalendarWindow, st: &mut Ui, phone: &dyn AppPhone, tag: &str) {
    let got = crate::taken_in();
    match tag {
        "ics" => {
            st.v.files = got;
            push(st, Place::Page("files".into()));
            show_page(win, st, phone, "files");
        }
        // first open's Bring in a backup, and Transfer between devices' From a file and Scan another device's code
        "first:" | "move:" => {
            let Some(f) = got.into_iter().next() else {
                return;
            };
            let r = match serde_json::from_slice::<serde_json::Value>(&f.bytes) {
                Ok(v) => {
                    let mut t = st.t();
                    calendar_logic::data::import(
                        &mut t,
                        phone,
                        &v,
                        calendar_logic::data::What::default(),
                    )
                    .map_err(|e| e.0)
                }
                Err(_) => {
                    let mut t = st.t();
                    calendar_logic::data::ics_in(
                        &mut t,
                        phone,
                        &String::from_utf8_lossy(&f.bytes),
                        &f.name,
                        None,
                    )
                    .map_err(|e| e.0)
                }
            };
            say(win, Some(r.unwrap_or_else(|e| e)));
            {
                let mut t = st.t();
                t.state.welcomed = true;
                let _ = t.save_state();
            }
            changed(st, phone);
            crate::to_views(win, st, phone);
        }
        _ => {}
    }
}

// ---------------------------------------------------------------- wiring

pub(crate) fn wire(win: &CalendarWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    on!(win, st, phone, on_bar_chosen, |i| {
        let mut s = take!(st);
        match i {
            0 => {
                push(&mut s, Place::Calendars);
                s.v.page_search.clear();
                show_calendars(&win, &mut s, phone.as_ref());
            }
            1 => view_menu(&win, &mut s),
            2 => add_menu(&win, &mut s),
            3 => {
                s.v.at = crate::today_date();
                show_main(&win, &mut s, phone.as_ref());
            }
            _ => main_menu(&win, &mut s, phone.as_ref()),
        }
    });
    on!(win, st, phone, on_bar_menu_picked, |i| {
        let mut s = take!(st);
        let what = std::mem::take(&mut s.menu_for);
        let values = std::mem::take(&mut s.menu_values);
        if let Some(v) = usize::try_from(i).ok().and_then(|i| values.get(i)).cloned() {
            bar_picked(&win, &mut s, phone.as_ref(), &what, &v);
        }
    });
    on!(win, st, phone, on_main_searched, |q| {
        let mut s = take!(st);
        s.v.query = q.to_string();
        show_main(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_step, |by| {
        let mut s = take!(st);
        step(&mut s, i64::from(by));
        show_main(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_handle, || {
        let mut s = take!(st);
        let n = if s.v.view == MONTHLY_VIEW {
            MONTHLY_DAILY_VIEW
        } else {
            MONTHLY_VIEW
        };
        set_view(&mut s, n);
        show_main(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_day_tapped, |i| {
        let mut s = take!(st);
        let Some(d) = usize::try_from(i)
            .ok()
            .and_then(|i| s.v.cells.get(i))
            .copied()
        else {
            return;
        };
        s.v.at = d;
        if s.v.view == MONTHLY_VIEW {
            set_view(&mut s, DAILY_VIEW);
        }
        show_main(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_day_held, |i| {
        let mut s = take!(st);
        let Some(d) = usize::try_from(i)
            .ok()
            .and_then(|i| s.v.cells.get(i))
            .copied()
        else {
            return;
        };
        s.v.at = d;
        let has_shifts = !s.t().shifts.is_empty();
        let mut items = vec![(w("ca_new_event"), "new_event".to_string(), false)];
        if has_shifts {
            items.push((w("ca_add_a_shift"), "add_shift".into(), false));
        }
        menu(&win, &mut s, "held_day", items);
    });
    on!(win, st, phone, on_empty_add, || {
        let mut s = take!(st);
        new_event(&win, &mut s, phone.as_ref(), false, None);
    });
    on!(win, st, phone, on_event_tapped, |i| {
        let mut s = take!(st);
        let Some(o) = usize::try_from(i)
            .ok()
            .and_then(|i| s.v.occ.get(i))
            .cloned()
        else {
            return;
        };
        // two columns: another event tapped beside the details takes their place (Back still goes to the views)
        if win.get_screen() == 11 && matches!(s.here, Place::Details(..)) {
            s.here = Place::Details(o.id, o.start);
        } else {
            push(&mut s, Place::Details(o.id, o.start));
        }
        show_details(&win, &mut s, phone.as_ref(), o.id, o.start);
        win.invoke_back_focus();
    });
    on!(win, st, phone, on_block_tapped, |i| {
        let mut s = take!(st);
        let Some(o) = usize::try_from(i)
            .ok()
            .and_then(|i| s.v.occ.get(i))
            .cloned()
        else {
            return;
        };
        // two columns: another event tapped beside the details takes their place (Back still goes to the views)
        if win.get_screen() == 11 && matches!(s.here, Place::Details(..)) {
            s.here = Place::Details(o.id, o.start);
        } else {
            push(&mut s, Place::Details(o.id, o.start));
        }
        show_details(&win, &mut s, phone.as_ref(), o.id, o.start);
        win.invoke_back_focus();
    });
    on!(win, st, phone, on_event_ticked, |i| {
        let mut s = take!(st);
        let Some(o) = usize::try_from(i)
            .ok()
            .and_then(|i| s.v.occ.get(i))
            .cloned()
        else {
            return;
        };
        {
            let mut t = s.t();
            let _ = t.tick(o.id, o.start, !o.done, phone.now());
        }
        changed(&s, phone.as_ref());
        show_main(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_slot_held, |c, m| {
        let mut s = take!(st);
        let z = tz(phone.as_ref());
        let Some(d) = usize::try_from(c)
            .ok()
            .and_then(|c| s.v.columns.get(c))
            .copied()
        else {
            return;
        };
        s.v.at = d;
        let at = time::at(
            d,
            Time::new((m / 60).clamp(0, 23) as i8, (m % 60) as i8, 0, 0)
                .unwrap_or(Time::midnight()),
            &z,
        );
        new_event_at(&win, &mut s, phone.as_ref(), false, Some(at), None);
    });
    on!(win, st, phone, on_head_tapped, |c| {
        let mut s = take!(st);
        let Some(d) = usize::try_from(c)
            .ok()
            .and_then(|c| s.v.columns.get(c))
            .copied()
        else {
            return;
        };
        s.v.at = d;
        set_view(&mut s, DAILY_VIEW);
        show_main(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_month_tapped, |i| {
        let mut s = take!(st);
        let Some((y, m)) = usize::try_from(i)
            .ok()
            .and_then(|i| s.v.months.get(i))
            .copied()
        else {
            return;
        };
        s.v.at = Date::new(y, m, 1).unwrap_or(s.v.at);
        let n = if s.t().state.settings.on("month_full") {
            MONTHLY_VIEW
        } else {
            MONTHLY_DAILY_VIEW
        };
        set_view(&mut s, n);
        show_main(&win, &mut s, phone.as_ref());
    });
    // event details
    on!(win, st, phone, on_d_back, || {
        let mut s = take!(st);
        crate::go_back(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_d_edit, || {
        let mut s = take!(st);
        let (id, at) = s.v.details;
        let e = {
            let t = s.t();
            t.event(id)
                .cloned()
                .or_else(|| s.v.accounts.1.iter().find(|e| e.id == id).cloned())
        };
        if let Some(mut e) = e {
            // the form shows the time tapped
            let length = e.end_ts - e.start_ts;
            if at != 0 && e.repeats() {
                e.start_ts = at;
                e.end_ts = at + length;
            }
            let orig_at = if e.repeats() { at } else { 0 };
            st_form_open(&win, &mut s, phone.as_ref(), e, orig_at);
        }
    });
    on!(win, st, phone, on_d_more, || {
        let mut s = take!(st);
        let can = win.get_d_can_edit();
        let mut items = vec![
            (w("ca_duplicate"), "duplicate".to_string(), false),
            (w("ca_send_copy"), "send".into(), false),
        ];
        if can {
            items.push((w("ca_delete"), "delete".into(), true));
        }
        menu(&win, &mut s, "details", items);
    });
    on!(win, st, phone, on_d_card_tapped, |i| {
        let s = take!(st);
        let (id, _) = s.v.details;
        let e = s.t().event(id).cloned();
        let Some(e) = e else { return };
        let cards: Vec<String> = [(!e.location.is_empty()).then(|| "place".to_string())]
            .into_iter()
            .flatten()
            .collect();
        if i == 0 && cards.first().map(String::as_str) == Some("place") {
            phone.open_link(&format!("geo:0,0?q={}", e.location.replace(' ', "+")));
        } else if let Some(url) = e
            .description
            .split_whitespace()
            .find(|x| x.starts_with("http://") || x.starts_with("https://"))
        {
            phone.open_link(url);
        }
    });
    on!(win, st, phone, on_d_done, || {
        let mut s = take!(st);
        let (id, at) = s.v.details;
        {
            let mut t = s.t();
            let done = t
                .event(id)
                .map(|e| {
                    calendar::repeat::ticked(e, if at == 0 { e.start_ts } else { at }, &t.ticked)
                })
                .unwrap_or(false);
            let start = t
                .event(id)
                .map(|e| if at == 0 { e.start_ts } else { at })
                .unwrap_or(at);
            let _ = t.tick(id, start, !done, phone.now());
        }
        changed(&s, phone.as_ref());
        show_details(&win, &mut s, phone.as_ref(), id, at);
    });
    // the form
    on!(win, st, phone, on_f_back, || {
        let mut s = take!(st);
        if form_dirty(&s) {
            win.set_f_asking(true);
        } else {
            s.v.form = None;
            crate::go_back(&win, &mut s, phone.as_ref());
        }
    });
    on!(win, st, phone, on_f_save, || {
        let mut s = take!(st);
        save_form(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_f_thrown, || {
        let mut s = take!(st);
        s.v.form = None;
        crate::go_back(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_f_edited, |i, t| {
        let mut s = take!(st);
        let Some(k) = form_key(&s, i) else { return };
        if let Some(f) = s.v.form.as_mut() {
            let t = t.to_string();
            match (&k, f.shift.as_mut()) {
                (Key::ShName, Some(sh)) => sh.name = t,
                (Key::ShBreak, Some(sh)) => sh.break_minutes = t.trim().parse().unwrap_or(0),
                (Key::ShPlace, Some(sh)) => sh.place = t,
                (Key::Title, None) => f.e.title = t,
                (Key::Place, None) => f.e.location = t,
                (Key::Description, None) => f.e.description = t,
                _ => {}
            }
            f.problem.clear();
        }
    });
    on!(win, st, phone, on_f_row, |i| {
        let mut s = take!(st);
        if let Some(k) = form_key(&s, i) {
            form_row(&win, &mut s, phone.as_ref(), k);
        }
    });
    on!(win, st, phone, on_f_toggled, |i, v| {
        let mut s = take!(st);
        if form_key(&s, i) == Some(Key::AllDay) {
            let z = tz(phone.as_ref());
            if let Some(f) = s.v.form.as_mut() {
                f.e.set_all_day(v);
                if v {
                    let d0 = time::date_of(f.e.start_ts, &z);
                    let d1 = time::date_of(f.e.end_ts, &z);
                    f.e.start_ts = time::start_of_day(d0, &z);
                    f.e.end_ts = time::noon(d1.max(d0), &z);
                } else {
                    let d0 = time::date_of(f.e.start_ts, &z);
                    f.e.start_ts = time::at(d0, Time::constant(9, 0, 0, 0), &z);
                    f.e.end_ts = f.e.start_ts + 3600;
                }
            }
            show_form(&win, &mut s, phone.as_ref());
        }
    });
    on!(win, st, phone, on_f_removed, |i| {
        let mut s = take!(st);
        if let Some(Key::Reminder(n)) = form_key(&s, i) {
            if let Some(f) = s.v.form.as_mut() {
                let mut list = f.e.reminders();
                if n < list.len() {
                    list.remove(n);
                }
                f.e.set_reminders(&list);
            }
            show_form(&win, &mut s, phone.as_ref());
        }
    });
    // Calendars and Calendar's pages
    on!(win, st, phone, on_page_back, || {
        let mut s = take!(st);
        if crate::extras::page_back(&win, &mut s, phone.as_ref()) {
            return;
        }
        s.v.page_search.clear();
        crate::go_back(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_page_searched, |q| {
        let mut s = take!(st);
        s.v.page_search = q.to_string();
        crate::refresh(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_page_more, || {
        let mut s = take!(st);
        let items = vec![
            (w("ca_show_all"), "show_all".to_string(), false),
            (w("ca_hide_all"), "hide_all".into(), false),
            (w("ca_refresh_links"), "refresh".into(), false),
            (w("ca_scan_calendar"), "scan".into(), false),
            (w("ca_phone_accounts"), "accounts".into(), false),
        ];
        menu(&win, &mut s, "calendars_more", items);
    });
    on!(win, st, phone, on_page_main_pressed, || {
        let mut s = take!(st);
        if crate::extras::main_pressed(&win, &mut s, phone.as_ref()) {
            return;
        }
        match s.here.clone() {
            Place::Calendars => new_calendar(&win, &mut s, phone.as_ref()),
            Place::Page(k) if k == "shifts" => edit_shift(&win, &mut s, phone.as_ref(), ""),
            Place::Page(k) if k == "export" => {
                let (ev, tk, past) = s.v.export_flags;
                let cals = s.v.export_calendars.clone();
                let text = {
                    let t = s.t();
                    calendar_logic::data::ics_out(&t, phone.as_ref(), &cals, ev, tk, past)
                };
                let w3 = win.as_weak();
                phone.save_file(
                    "plenty-calendar.ics",
                    "text/calendar",
                    text.into_bytes(),
                    Box::new(move |ok| {
                        let _ = slint::invoke_from_event_loop(move || {
                            if let Some(win) = w3.upgrade() {
                                win.set_message(
                                    if ok {
                                        fill("ca_saved_file", &["plenty-calendar.ics"])
                                    } else {
                                        "That couldn't be saved.".to_string()
                                    }
                                    .into(),
                                );
                            }
                        });
                    }),
                );
            }
            Place::Page(k) if k == "files" => {
                let mut opts = vec![("0".to_string(), w("ci_into_new"))];
                opts.extend(
                    writable_calendars(&s)
                        .into_iter()
                        .filter(|c| c.0 > 0)
                        .map(|(i, n)| (i.to_string(), n)),
                );
                choose(&win, &mut s, "import_into", &w("ca_goes_to"), opts, "0");
            }
            _ => {}
        }
    });
    on!(win, st, phone, on_page_tapped, |i| {
        let mut s = take!(st);
        let Some(key) = usize::try_from(i)
            .ok()
            .and_then(|i| s.v.rows.get(i))
            .cloned()
        else {
            return;
        };
        page_tapped(&win, &mut s, phone.as_ref(), &key, None);
    });
    on!(win, st, phone, on_page_toggled, |i, v| {
        let calendar = usize::try_from(i).ok().and_then(|row| {
            let s = st.try_borrow().ok()?;
            let id =
                s.v.rows
                    .get(row)?
                    .strip_prefix("cal:")?
                    .parse::<i64>()
                    .ok()?;
            Some((row, id))
        });
        if let Some((row, id)) = calendar {
            tick_calendar(&win, &st, &phone, row, id, v);
            return;
        }
        let mut s = take!(st);
        let Some(key) = usize::try_from(i)
            .ok()
            .and_then(|i| s.v.rows.get(i))
            .cloned()
        else {
            return;
        };
        page_tapped(&win, &mut s, phone.as_ref(), &key, Some(v));
    });
    on!(win, st, phone, on_page_row_more, |i| {
        let mut s = take!(st);
        let Some(key) = usize::try_from(i)
            .ok()
            .and_then(|i| s.v.rows.get(i))
            .cloned()
        else {
            return;
        };
        if let Some(id) = key.strip_prefix("cal:").and_then(|x| x.parse::<i64>().ok()) {
            calendar_menu(&win, &mut s, phone.as_ref(), id);
        } else if let Some(id) = key.strip_prefix("shift:") {
            let items = vec![
                (w("ca_edit"), format!("change:{id}"), false),
                (w("ca_delete"), format!("delete:{id}"), true),
            ];
            menu(&win, &mut s, "shift", items);
        }
    });
    // Add shifts
    on!(win, st, phone, on_s_back, || {
        let mut s = take!(st);
        s.v.shifts = Shifting::default();
        crate::go_back(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_s_tile, |i| {
        let mut s = take!(st);
        s.v.shifts.picked = usize::try_from(i).unwrap_or(0);
        show_shifts(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_s_new, || {
        let mut s = take!(st);
        edit_shift(&win, &mut s, phone.as_ref(), "");
    });
    on!(win, st, phone, on_s_usual, || {
        let mut s = take!(st);
        {
            let mut t = s.t();
            let base = phone.now();
            let mut n = 0;
            let four = calendar::shifts::usual_four(&mut || {
                n += 1;
                format!("s{base}{n}")
            });
            let _ = t.save_shifts(four, phone.now());
        }
        changed(&s, phone.as_ref());
        show_shifts(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_s_goes_in_tapped, || {
        let mut s = take!(st);
        let opts: Vec<(String, String)> = writable_calendars(&s)
            .into_iter()
            .filter(|c| c.0 > 0)
            .map(|(i, n)| (i.to_string(), n))
            .collect();
        choose(&win, &mut s, "s_calendar", &w("ca_calendar"), opts, "");
    });
    on!(win, st, phone, on_s_step, |by| {
        let mut s = take!(st);
        let m = s.v.shifts.month.unwrap_or(s.v.at);
        s.v.shifts.month = m
            .checked_add(jiff::Span::new().months(i64::from(by)))
            .ok()
            .map(|d| d.first_of_month());
        show_shifts(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_s_day, |i| {
        let mut s = take!(st);
        let Some(d) = usize::try_from(i)
            .ok()
            .and_then(|i| s.v.shifts.cells.get(i))
            .copied()
        else {
            return;
        };
        let sid = s.t().shifts.get(s.v.shifts.picked).map(|x| x.id.clone());
        let Some(sid) = sid else { return };
        match s
            .v
            .shifts
            .picks
            .iter()
            .position(|(x, id)| *x == d && *id == sid)
        {
            Some(p) => {
                s.v.shifts.picks.remove(p);
            }
            None => {
                s.v.shifts.picks.retain(|(x, _)| *x != d);
                s.v.shifts.picks.push((d, sid));
            }
        }
        show_shifts(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_s_add, || {
        let mut s = take!(st);
        let picks: Vec<(Date, Shift)> = {
            let t = s.t();
            s.v.shifts
                .picks
                .iter()
                .filter_map(|(d, id)| {
                    t.shifts
                        .iter()
                        .find(|x| &x.id == id)
                        .map(|x| (*d, x.clone()))
                })
                .collect()
        };
        if picks.is_empty() {
            return;
        }
        let cal = s.v.shifts.calendar;
        let r = {
            let mut t = s.t();
            act::add_shifts(&mut t, phone.as_ref(), &picks, cal)
        };
        match r {
            Ok((u, first)) => {
                let n = u.remove.len() as i64;
                s.v.shifts = Shifting::default();
                if let Some(d) = first {
                    s.v.at = d;
                }
                changed(&s, phone.as_ref());
                crate::to_views(&win, &mut s, phone.as_ref());
                say_undo(&win, &mut s, &count("ca_added_n_shifts", n), u);
            }
            Err(p) => say(&win, Some(p.0)),
        }
    });
}

fn st_form_open(win: &CalendarWindow, st: &mut Ui, phone: &dyn AppPhone, e: Event, at: i64) {
    open_form(win, st, phone, e, at, None);
}

fn page_tapped(
    win: &CalendarWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    key: &str,
    toggled: Option<bool>,
) {
    if crate::extras::page_tapped(win, st, phone, key, toggled) {
        return;
    }
    if key.starts_with("cal:") {
        // a calendar's row: its tick square is answered in `tick_calendar` (wired below), and the row itself does
        // nothing: only ⋮ opens a calendar's options (CAL-03)
        return;
    }
    if let Some(id) = key.strip_prefix("shift:") {
        edit_shift(win, st, phone, id);
        return;
    }
    match key {
        "shift_calendar" => {
            let mut opts = vec![("-1".to_string(), w("co_default_calendar"))];
            opts.extend(
                writable_calendars(st)
                    .into_iter()
                    .filter(|c| c.0 > 0)
                    .map(|(i, n)| (i.to_string(), n)),
            );
            choose(win, st, "shift_calendar", &w("ca_shift_calendar"), opts, "");
        }
        "shift_reminder" => {
            let mut opts = vec![("-1".to_string(), w("ca_reminder_off"))];
            for m in [0i32, 15, 30, 60, 120] {
                opts.push((m.to_string(), calendar::format::reminder(m)));
            }
            choose(win, st, "shift_reminder", &w("ca_shift_reminder"), opts, "");
        }
        "link_every" => choose(
            win,
            st,
            "link_every",
            &w("ca_fetch_it"),
            vec![
                ("1".into(), w("cl_hourly")),
                ("24".into(), w("cl_daily")),
                ("168".into(), w("cl_weekly")),
            ],
            "24",
        ),
        "link_address" => {
            if let Place::Page(k) = st.here.clone() {
                let id = k.trim_start_matches("link:").to_string();
                let url = st
                    .t()
                    .state
                    .links
                    .iter()
                    .find(|l| l.id == id)
                    .map(|l| l.url.clone());
                if let Some(url) = url {
                    ask_text(
                        win,
                        st,
                        &format!("link_address:{id}"),
                        &w("ca_change_web_address"),
                        &w("ca_change_web_address_body"),
                        &w("cl_address"),
                        &url,
                        &w("ca_save"),
                        false,
                    );
                }
            }
        }
        "link_refresh" => {
            phone.run_job(jobs::LINKS, true);
            say(win, Some(w("cl_refreshing")));
        }
        "link_share" => {
            if let Place::Page(k) = st.here.clone() {
                let id = k.trim_start_matches("link:").to_string();
                let l = st.t().state.links.iter().find(|l| l.id == id).cloned();
                if let Some(l) = l {
                    st.v.link_draft = (l.url.clone(), l.name.clone());
                    chose(win, st, phone, "link_where", "server");
                    let mut t = st.t();
                    let cal = l.calendar_id;
                    t.state.links.retain(|x| x.id != id);
                    let _ = t.forget_calendar(cal);
                    let _ = t.save_state();
                }
            }
        }
        "link_remove" => {
            let name = win.get_page_title().to_string();
            confirm(
                win,
                st,
                "link_remove",
                &w("ca_remove_link"),
                &fill("cl_remove_confirm", &[&name]),
                &w("ca_remove_link"),
                &w("cancel"),
                true,
            );
        }
        "exp_events" | "exp_tasks" | "exp_past" => {
            let (a, b, c) = st.v.export_flags;
            st.v.export_flags = match key {
                "exp_events" => (!a, b, c),
                "exp_tasks" => (a, !b, c),
                _ => (a, b, !c),
            };
            show_page(win, st, phone, "export");
        }
        k if k.starts_with("exp:") => {
            let id: i64 = k.trim_start_matches("exp:").parse().unwrap_or(0);
            if st.v.export_calendars.contains(&id) {
                st.v.export_calendars.retain(|x| *x != id);
            } else {
                st.v.export_calendars.push(id);
            }
            show_page(win, st, phone, "export");
        }
        k if k.starts_with("acc:") => {
            let id: i64 = k.trim_start_matches("acc:").parse().unwrap_or(0);
            {
                let mut t = st.t();
                let mut picked = t.state.settings.account_calendars();
                if picked.contains(&id) {
                    picked.retain(|x| *x != id);
                } else {
                    picked.push(id);
                }
                let text: Vec<String> = picked.iter().map(|x| x.to_string()).collect();
                t.state.settings.set(
                    "caldav_synced_calendar_ids",
                    serde_json::json!(text.join(",")),
                );
                let _ = t.save_state();
            }
            changed(st, phone);
            show_page(win, st, phone, "accounts");
        }
        k if k.starts_with("country:") => {
            let c = k.trim_start_matches("country:").to_string();
            let key = format!("holiday:{c}");
            push(st, Place::Page(key.clone()));
            show_page(win, st, phone, &key);
        }
        k if k.starts_with("place:") || k.starts_with("other:") => {
            let place = k.split_once(':').map(|x| x.1).unwrap_or("").to_string();
            let other = k.starts_with("other:");
            let n = {
                let mut t = st.t();
                if other {
                    let chosen: Vec<String> = t
                        .state
                        .holidays
                        .iter()
                        .filter(|(p, _)| p.starts_with(&place))
                        .map(|(p, _)| p.clone())
                        .collect();
                    let target = chosen.first().cloned().unwrap_or(place.clone());
                    act::add_holidays(&mut t, phone, &target, true).unwrap_or(0)
                } else {
                    act::add_holidays(&mut t, phone, &place, false).unwrap_or(0)
                }
            };
            say(
                win,
                Some(if n > 0 {
                    w("ca_holidays_added")
                } else {
                    String::new()
                }),
            );
            changed(st, phone);
            if let Place::Page(key) = st.here.clone() {
                show_page(win, st, phone, &key);
            }
        }
        k if k.starts_with("chosen:") => {
            // a holidays calendar already added: its calendar on the Calendars screen (hide or delete it there)
            push(st, Place::Calendars);
            show_calendars(win, st, phone);
        }
        "" => {}
        _ => {}
    }
}

/// The phone's own way into menu items picked on a held day.
pub(crate) fn held_day(win: &CalendarWindow, st: &mut Ui, phone: &dyn AppPhone, v: &str) {
    match v {
        "new_event" => new_event(win, st, phone, false, None),
        "add_shift" => {
            let d = st.v.at;
            st.v.shifts.month = Some(d.first_of_month());
            push(st, Place::Shifts);
            show_shifts(win, st, phone);
        }
        _ => {}
    }
}
