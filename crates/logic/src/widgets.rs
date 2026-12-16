//! The three widgets (handover §8.2: Month, List and Date, under 0.20.4's provider names so placed widgets stay),
//! the icon's shortcuts (`new_event`, `new_task`, and `add_shifts` new in 0.21.0) and the "New event" tile. Each
//! widget follows Widget style (Make it yours) and opens the app at a place: `day:YYYYMMDD`, `event:<id>:<start>`,
//! `view:<n>`, `new_event`.

use calendar::settings::{DAILY_VIEW, LAST_VIEW};
use calendar::time;
use plenty_shell::shortcut::{Shortcut, ShortcutIcon};
use plenty_shell::widget::{Backdrop, WidgetRow, WidgetView};

use crate::keep::Kept;
use crate::phone::{now_secs, today, tz, Phone};
use crate::{views, w, BAR};

/// 0.20.4's month widget's provider.
pub const MONTH: &str = "org.fossify.calendar.helpers.MyWidgetMonthlyProvider";
/// The list widget's.
pub const LIST: &str = "org.fossify.calendar.helpers.MyWidgetListProvider";
/// The date widget's.
pub const DATE: &str = "org.fossify.calendar.helpers.MyWidgetDateProvider";

fn backdrop(k: &Kept) -> Backdrop {
    let word = k
        .state
        .settings
        .values
        .get("plenty_widget_style")
        .and_then(|v| v.as_str())
        .unwrap_or("app")
        .to_string();
    Backdrop::from_word(&word, BAR)
}

/// What a widget shows (`provider`: its class name).
pub fn view(
    k: &Kept,
    phone: &dyn Phone,
    provider: &str,
    accounts: &(Vec<calendar::model::Calendar>, Vec<calendar::model::Event>),
) -> WidgetView {
    let z = tz(phone);
    let d = today(phone);
    let b = backdrop(k);
    if provider.ends_with("MyWidgetDateProvider") {
        return WidgetView::new("cal_widget_date")
            .backdrop("root", b)
            .text("day", &d.day().to_string())
            .text("weekday", calendar::format::day_name(time::iso_day(d)))
            .text(
                "month",
                &format!("{} {}", calendar::format::month_name(d.month()), d.year()),
            )
            .text_colour("day", b.text())
            .text_colour("weekday", b.text())
            .text_colour("month", b.text())
            .spoken("root", &calendar::format::title(d))
            .open("root", &format!("day:{}", time::code(d)));
    }
    let src = views::source(k, accounts);
    if provider.ends_with("MyWidgetMonthlyProvider") {
        let first = k.state.settings.int("plenty_first_day").clamp(0, 7) as u32;
        let first = if first == 0 { 2 } else { first };
        let cells = plenty_ui::calendar::month_days(
            i32::from(d.year()),
            d.month() as u32,
            first,
            (i32::from(d.year()), d.month() as u32, d.day() as u32),
        );
        let from = cells
            .first()
            .and_then(|c| jiff::civil::Date::new(c.year as i16, c.month as i8, c.day as i8).ok())
            .unwrap_or(d);
        let a = time::start_of_day(from, &z);
        let list = views::occurrences(k, &src, a, a + 42 * 86_400, "", phone);
        let mut v = WidgetView::new("cal_widget_month")
            .backdrop("root", b)
            .text(
                "title",
                &calendar::format::month_title(d.year(), d.month(), d.year()),
            )
            .text_colour("title", b.text())
            .open("title", "view:1");
        for (i, name) in plenty_ui::calendar::letters(first).iter().enumerate() {
            v = v
                .text(&format!("w{i}"), name)
                .text_colour(&format!("w{i}"), b.text());
        }
        for i in 0..42 {
            let id = format!("d{i}");
            match cells.get(i) {
                Some(c) => {
                    let date = jiff::civil::Date::new(c.year as i16, c.month as i8, c.day as i8)
                        .unwrap_or(d);
                    let n = views::on_day(&list, date, &z).len();
                    let mut colour = b.text();
                    if !c.in_month {
                        colour = (colour & 0x00FF_FFFF) | 0x8000_0000;
                    }
                    v = v
                        .shown(&id, true)
                        .text(&id, &format!("{}{}", c.day, if n > 0 { "•" } else { "" }))
                        .text_colour(&id, colour)
                        .spoken(
                            &id,
                            &format!(
                                "{}, {}",
                                calendar::format::day_long(date, d.year()),
                                crate::count("ca_n_events", n as i64)
                            ),
                        )
                        .open(&id, &format!("day:{}", time::code(date)));
                    if c.today {
                        v = v.background(&id, 0xFF00_0000 | crate::ACCENT);
                    }
                }
                None => v = v.shown(&id, false),
            }
        }
        return v;
    }
    // the list widget: upcoming events
    let now = now_secs(phone);
    let list = views::occurrences(k, &src, now, now + 30 * 86_400, "", phone);
    let open_view = match k.state.settings.int("list_widget_view_to_open") {
        LAST_VIEW => k.state.settings.int("view"),
        0 => DAILY_VIEW,
        n => n,
    };
    let rows: Vec<WidgetRow> = list
        .iter()
        .take(60)
        .map(|o| {
            let when = if o.all_day {
                calendar::format::day_label(time::date_of(o.start, &z), d)
            } else {
                format!(
                    "{}, {}",
                    calendar::format::day_label(time::date_of(o.start, &z), d),
                    calendar::format::time_of(time::zoned(o.start, &z).time(), false)
                )
            };
            WidgetRow::new()
                .text("title", &o.title)
                .text("when", &when)
                .tint("stripe", 0xFF00_0000 | calendar::model::rgb(o.colour))
                .text_colour("title", b.text())
                .text_colour("when", b.text())
                .open("row", &format!("event:{}:{}", o.id, o.start))
        })
        .collect();
    WidgetView::new("cal_widget_list")
        .backdrop("root", b)
        .text("header", &calendar::format::title(d))
        .text_colour("header", b.text())
        .open("header", &format!("view:{open_view}"))
        .open("add", "new_event")
        .rows("list", "cal_widget_row", rows)
        .empty("list", "empty")
        .text("empty", &w("ca_nothing_coming"))
}

/// The icon's shortcuts: New event, New task (when Tasks is on), Add shifts (when a shift is saved), keeping
/// 0.20.4's ids.
pub fn shortcuts(k: &Kept) -> Vec<Shortcut> {
    let mut out = vec![Shortcut {
        id: "new_event".into(),
        label: w("ca_new_event"),
        long_label: w("ca_new_event"),
        place: "new_event".into(),
        icon: ShortcutIcon::Drawable("cal_sc_event".into()),
    }];
    if k.state.settings.on("allow_creating_tasks") {
        out.push(Shortcut {
            id: "new_task".into(),
            label: w("ca_new_task"),
            long_label: w("ca_new_task"),
            place: "new_task".into(),
            icon: ShortcutIcon::Drawable("cal_sc_task".into()),
        });
    }
    if !k.shifts.is_empty() {
        out.push(Shortcut {
            id: "add_shifts".into(),
            label: w("ca_add_shifts"),
            long_label: w("ca_add_shifts"),
            place: "add_shifts".into(),
            icon: ShortcutIcon::Drawable("cal_sc_shifts".into()),
        });
    }
    out
}

/// The places the app can be opened at, from 0.20.4's older intents too (`shortcut_new_event`, a day code, a time).
pub fn place_of(raw: &str) -> String {
    match raw {
        "shortcut_new_event" => "new_event".into(),
        "shortcut_new_task" => "new_task".into(),
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::phone::fake::Fake;

    #[test]
    fn widgets_and_shortcuts() {
        let dir = tempfile::tempdir().unwrap();
        let phone = Fake::new(dir.path().to_path_buf());
        let mut k = Kept::open(&phone).unwrap();
        k.ensure_first_calendar(1).unwrap();
        let acc = (Vec::new(), Vec::new());
        for p in [MONTH, LIST, DATE] {
            assert!(!view(&k, &phone, p, &acc).encode().is_empty());
        }
        assert_eq!(shortcuts(&k).len(), 2);
        assert_eq!(place_of("shortcut_new_task"), "new_task");
    }
}
