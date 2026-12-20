//! Calendar's own Settings pages (handover §6) and what Plenty Core's shared pages need from Calendar: the main page
//! in the family order (Plenty Connect; Your data, Backups, Recycle bin; **Calendar**: Calendars, Phone accounts, New
//! events and lists, Shifts, Views; Notifications; Permissions; Look and feel; Privacy and security; Help and About),
//! with today's keys and defaults; Backups; What this app sends.

use calendar::settings::{
    DAILY_VIEW, EVENTS_LIST_VIEW, LAST_VIEW, MONTHLY_DAILY_VIEW, MONTHLY_VIEW, START_NEXT_HOUR,
    START_NOW, STREAM_ALARM, STREAM_NOTIFICATION, STREAM_RING, STREAM_SYSTEM, WEEKLY_VIEW,
    YEARLY_VIEW,
};
use plenty_backup::schedule::{self, Every};
use plenty_ui::settings::{make, App, Page, Row, Section, Value};

use crate::keep::Kept;
use crate::{fill, w};

/// The Calendars screen (opens Calendar's own screen).
pub const CALENDARS: &str = "cal_calendars";
/// Phone accounts.
pub const ACCOUNTS: &str = "cal_accounts";
/// New events and lists.
pub const NEW_EVENTS: &str = "cal_new_events";
/// Shifts (opens Calendar's own page).
pub const SHIFTS: &str = "cal_shifts";
/// Views.
pub const VIEWS: &str = "cal_views";
/// Show in other apps: a copy of every calendar in the phone's own calendar (a switch on Phone accounts).
pub const MIRROR: &str = "mirror_on";

/// The app's Settings description.
pub fn app() -> App {
    App {
        name: w("app_home_name"),
        description: w("ca_settings_line"),
        connect: true,
        other_sync: true,
        backups: true,
        bin: true,
        own: vec![make::section(
            Some("Calendar"),
            vec![
                make::opens(&w("ca_calendars"), "cal-calendars", CALENDARS),
                make::opens(&w("ca_phone_accounts"), "person", ACCOUNTS),
                make::opens(&w("ca_new_events_lists"), "cal-event-new", NEW_EVENTS),
                make::opens(&w("ca_shifts"), "clock", SHIFTS),
                make::opens(&w("co_views"), "cal-view-month", VIEWS),
            ],
        )],
        notifications: true,
        permissions: true,
        advanced: false,
        help_page: Some("https://github.com/plentysoftware/plenty-calendar#help".into()),
        version: crate::VERSION.into(),
        home_assistant: true,
        widgets: vec![
            make::action(
                "Add the month widget",
                None,
                "add_widget_month",
                None,
                false,
            ),
            make::action("Add the list widget", None, "add_widget_list", None, false),
            make::action("Add the date widget", None, "add_widget_date", None, false),
            make::action("Add the Quick Settings tile", None, "add_tile", None, false),
            make::note("Touch and hold the Calendar icon for New event, New task and Add shifts."),
        ],
        bottom_bar: true,
        // Calendar's file (Backups, Transfer) holds no password and no Plenty Connect details
        export: plenty_ui::settings::Export {
            password: false,
            connect: false,
        },
    }
}

/// About's credits.
pub fn credits() -> Vec<String> {
    [
        "ICSx⁵ (the idea behind calendar links)",
        "DAVx⁵ (calendars from your own server)",
        "holidays-rs (Apache-2.0): public holidays worked out on the phone",
        "Slint (GPL-3.0)",
        "jiff (MIT or Unlicense)",
        "rusqlite and SQLite (MIT, public domain)",
        "serde_json (MIT or Apache-2.0)",
        "sha2 and base64 (MIT or Apache-2.0)",
        "image and qrcode (MIT or Apache-2.0)",
        "ureq and rustls (MIT or Apache-2.0)",
        "zxing-android-embedded (Apache-2.0)",
    ]
    .iter()
    .map(|s| (*s).to_string())
    .collect()
}

/// Your data's own formats.
pub fn your_data() -> Vec<Section> {
    vec![make::section(
        Some(&w("co_ics")),
        vec![
            make::chooser_row(
                &w("ca_export_what"),
                "Pick calendars, events and tasks, and whether past ones go too",
                "export",
                "ics_export",
            ),
            make::chooser_row(
                &w("ca_bring_in"),
                &w("ca_bring_in_line"),
                "import",
                "ics_import",
            ),
            make::chooser_row(&w("plenty_whats_stored"), "", "data", "whats_stored"),
            make::action(
                &w("co_delete_all"),
                Some(&w("co_delete_all_info")),
                "delete_all",
                None,
                true,
            ),
        ],
    )]
}

/// Privacy and security's Going online.
pub fn online(k: &Kept) -> Vec<Row> {
    let mut rows = vec![make::note(&w("ca_going_online_line"))];
    for l in &k.state.links {
        rows.push(make::note(&format!(
            "{} · {}",
            l.name,
            calendar::links::shown(&l.url)
        )));
    }
    rows
}

/// What this app sends to Plenty Connect.
pub fn kinds(k: &Kept) -> Vec<(String, String, bool)> {
    vec![
        (
            "events".into(),
            w("ca_sync_events"),
            k.state.own.send_events,
        ),
        (
            "settings".into(),
            "Calendar's settings".into(),
            k.state.own.send_settings,
        ),
    ]
}

fn minutes_choices(list: &[i64], zero_word: &str) -> Vec<(Value, String)> {
    list.iter()
        .map(|m| {
            let words = if *m < 0 {
                w("ca_reminder_off")
            } else if *m == 0 {
                zero_word.to_string()
            } else {
                calendar::format::reminder(*m as i32)
            };
            (Value::Int(*m), words)
        })
        .collect()
}

const REMINDERS: [i64; 10] = [-1, 0, 5, 10, 15, 30, 60, 120, 1440, 10080];

fn int(k: &Kept, key: &str) -> i64 {
    k.state.settings.int(key)
}

fn on(k: &Kept, key: &str) -> bool {
    k.state.settings.on(key)
}

/// Calendar's own pages, or None for Plenty Core to build. `accounts`: the phone accounts' calendars (name, picked).
pub fn page(
    k: &Kept,
    id: &str,
    accounts: &[(i64, String, bool)],
    davx: bool,
    h24: bool,
) -> Option<Page> {
    match id {
        ACCOUNTS => {
            let mut rows = vec![make::toggle(
                &w("ca_show_phone_accounts"),
                Some(&w("co_caldav_on_info")),
                "caldav_sync",
                on(k, "caldav_sync"),
                None,
            )];
            if on(k, "caldav_sync") {
                let picked = accounts.iter().filter(|a| a.2).count();
                rows.push(make::action(
                    &w("ca_which_calendars"),
                    None,
                    "pick_accounts",
                    Some(&format!("{picked} of {}", accounts.len())),
                    false,
                ));
                rows.push(make::toggle(
                    &w("ca_pull_refresh"),
                    None,
                    "pull_to_refresh",
                    on(k, "pull_to_refresh"),
                    None,
                ));
            }
            Some(make::page(
                ACCOUNTS,
                &w("ca_phone_accounts"),
                &w("ca_phone_accounts_line"),
                vec![
                    make::section(None, rows),
                    // the other way: Plenty's calendars into the phone's own calendar, for Clock, widgets and other
                    // apps (it sat at the foot of the Calendars screen until 0.23.0, CAL-08)
                    make::section(
                        Some(&w("ca_phone_calendar")),
                        vec![make::toggle(
                            &w("ca_show_in_other_apps"),
                            Some(&w("ca_show_in_other_apps_info")),
                            MIRROR,
                            k.state.own.mirror_on,
                            None,
                        )],
                    ),
                    make::section(
                        Some("DAVx⁵"),
                        vec![
                            make::note(&w("cs_davx_note")),
                            if davx {
                                make::action(&w("ca_open_davx"), None, "open_davx", None, false)
                            } else {
                                make::action(&w("ca_get_davx"), None, "get_davx", None, false)
                            },
                        ],
                    ),
                    make::section(
                        Some(&w("cs_other_accounts")),
                        vec![make::action(
                            &w("ca_add_account"),
                            None,
                            "add_account",
                            None,
                            false,
                        )],
                    ),
                ],
            ))
        }
        NEW_EVENTS => {
            let cal = int(k, "default_event_type_id");
            let cal_words = if cal <= 0 {
                w("ca_last_used")
            } else {
                k.calendar(cal)
                    .map(|c| c.shown())
                    .unwrap_or_else(|| w("ca_last_used"))
            };
            let start = int(k, "default_start_time");
            let start_words = match start {
                START_NOW => w("ca_now"),
                START_NEXT_HOUR => w("ca_next_hour"),
                m => plenty_ui::pick::time_words((m / 60) as u32, (m % 60) as u32, h24),
            };
            let past = int(k, "display_past_events");
            let mut lists = vec![
                make::choice(
                    &w("co_past_events"),
                    None,
                    "display_past_events",
                    [0i64, 60, 360, 1440, 10080, 43200, 525600]
                        .iter()
                        .map(|m| {
                            (
                                Value::Int(*m),
                                if *m == 0 {
                                    w("ca_never")
                                } else {
                                    calendar::format::duration(*m)
                                },
                            )
                        })
                        .collect(),
                    Value::Int(past),
                ),
                make::toggle(
                    &w("co_dim_past"),
                    None,
                    "dim_past_events",
                    on(k, "dim_past_events"),
                    None,
                ),
                make::toggle(
                    &w("co_dim_tasks"),
                    None,
                    "dim_completed_tasks",
                    on(k, "dim_completed_tasks"),
                    None,
                ),
                make::toggle(
                    &w("co_show_description"),
                    None,
                    "display_description",
                    on(k, "display_description"),
                    None,
                ),
            ];
            if on(k, "display_description") {
                lists.push(make::toggle(
                    &w("co_replace_description"),
                    Some(&w("co_replace_description_info")),
                    "replace_description",
                    on(k, "replace_description"),
                    None,
                ));
            }
            Some(make::page(
                NEW_EVENTS,
                &w("ca_new_events_lists"),
                &w("ca_new_events_lists_line"),
                vec![
                    make::section(
                        Some(&w("co_new_events")),
                        vec![
                            make::action(
                                &w("co_default_calendar"),
                                None,
                                "pick_default_calendar",
                                Some(&cal_words),
                                false,
                            ),
                            make::action(
                                &w("co_default_start"),
                                None,
                                "pick_default_start",
                                Some(&start_words),
                                false,
                            ),
                            make::choice(
                                &w("co_default_duration"),
                                None,
                                "default_duration",
                                [0i64, 15, 30, 45, 60, 90, 120, 180, 240, 1440]
                                    .iter()
                                    .map(|m| (Value::Int(*m), calendar::format::duration(*m)))
                                    .collect(),
                                Value::Int(int(k, "default_duration")),
                            ),
                            make::toggle(
                                &w("co_time_zones"),
                                Some(&w("co_time_zones_info")),
                                "allow_changing_time_zones",
                                on(k, "allow_changing_time_zones"),
                                None,
                            ),
                            make::toggle(
                                &w("co_tasks"),
                                Some(&w("co_tasks_info")),
                                "allow_creating_tasks",
                                on(k, "allow_creating_tasks"),
                                None,
                            ),
                        ],
                    ),
                    make::section(Some(&w("co_lists")), lists),
                ],
            ))
        }
        VIEWS => {
            let mut top = vec![
                make::choice(
                    &w("ca_text_size"),
                    None,
                    "font_size",
                    vec![
                        (Value::Int(0), w("ca_small")),
                        (Value::Int(1), w("ca_medium")),
                        (Value::Int(2), w("ca_large")),
                        (Value::Int(3), w("ca_extra_large")),
                    ],
                    Value::Int(int(k, "font_size")),
                ),
                make::toggle(
                    &w("co_highlight_weekends"),
                    None,
                    "highlight_weekends",
                    on(k, "highlight_weekends"),
                    None,
                ),
            ];
            if on(k, "highlight_weekends") {
                top.push(make::action(
                    &w("co_weekend_colour"),
                    None,
                    "weekend_colour",
                    None,
                    false,
                ));
            }
            Some(make::page(
                VIEWS,
                &w("co_views"),
                &w("ca_views_line"),
                vec![
                    make::section(None, top),
                    make::section(
                        Some(&w("co_week_view")),
                        vec![
                            make::choice(
                                &w("co_start_day_at"),
                                None,
                                "start_weekly_at",
                                (0..=16)
                                    .map(|h| {
                                        (Value::Int(h), calendar::format::hour_label(h as i8, h24))
                                    })
                                    .collect(),
                                Value::Int(int(k, "start_weekly_at")),
                            ),
                            make::toggle(
                                &w("co_start_with_today"),
                                None,
                                "start_week_with_current_day",
                                on(k, "start_week_with_current_day"),
                                None,
                            ),
                            make::toggle(
                                &w("co_day_count"),
                                Some(&w("co_day_count_info")),
                                "allow_customise_day_count",
                                on(k, "allow_customise_day_count"),
                                None,
                            ),
                            make::toggle(
                                &w("co_midnight"),
                                Some(&w("co_midnight_info")),
                                "show_midnight_spanning_events_at_top",
                                on(k, "show_midnight_spanning_events_at_top"),
                                None,
                            ),
                        ],
                    ),
                    make::section(
                        Some(&w("co_month_view")),
                        vec![
                            make::toggle(
                                &w("co_week_numbers"),
                                None,
                                "week_numbers",
                                on(k, "week_numbers"),
                                None,
                            ),
                            make::toggle(
                                &w("co_grid"),
                                None,
                                "show_grid",
                                on(k, "show_grid"),
                                None,
                            ),
                        ],
                    ),
                ],
            ))
        }
        plenty_ui::settings::ids::NOTIFICATIONS => {
            let mut first = vec![make::toggle(
                &w("co_last_reminders"),
                Some(&w("co_last_reminders_info")),
                "use_previous_event_reminders",
                on(k, "use_previous_event_reminders"),
                None,
            )];
            if !on(k, "use_previous_event_reminders") {
                for (key, title) in [
                    ("default_reminder_1", "co_reminder_1"),
                    ("default_reminder_2", "co_reminder_2"),
                    ("default_reminder_3", "co_reminder_3"),
                ] {
                    first.push(make::choice(
                        &w(title),
                        None,
                        key,
                        minutes_choices(&REMINDERS, &w("fm_at_start")),
                        Value::Int(int(k, key)),
                    ));
                }
            }
            let mut off = vec![
                make::choice(
                    &w("ca_plays_as"),
                    Some(&w("co_sound_as_info")),
                    "reminder_audio_stream",
                    vec![
                        (Value::Int(STREAM_ALARM), w("ca_alarm")),
                        (Value::Int(STREAM_RING), w("ca_ringtone")),
                        (
                            Value::Int(STREAM_NOTIFICATION),
                            w("ca_notifications_stream"),
                        ),
                        (Value::Int(STREAM_SYSTEM), w("ca_system")),
                    ],
                    Value::Int(int(k, "reminder_audio_stream")),
                ),
                make::toggle(&w("co_vibrate"), None, "vibrate", on(k, "vibrate"), None),
                make::toggle(
                    &w("co_loop"),
                    Some(&w("co_loop_info")),
                    "loop_reminders",
                    on(k, "loop_reminders"),
                    None,
                ),
                make::toggle(
                    &w("co_same_snooze"),
                    Some(&w("co_same_snooze_info")),
                    "use_same_snooze",
                    on(k, "use_same_snooze"),
                    None,
                ),
            ];
            if on(k, "use_same_snooze") {
                off.push(make::choice(
                    &w("ca_snooze_for"),
                    None,
                    "snooze_delay",
                    [5i64, 10, 15, 30, 60]
                        .iter()
                        .map(|m| (Value::Int(*m), calendar::format::duration(*m)))
                        .collect(),
                    Value::Int(int(k, "snooze_delay")),
                ));
            }
            Some(make::page(
                plenty_ui::settings::ids::NOTIFICATIONS,
                &w("co_notifications"),
                &w("ca_notifications_line"),
                vec![
                    make::section(Some(&w("co_new_events")), first),
                    make::section(Some(&w("co_when_it_goes_off")), off),
                    make::section(
                        Some("Android"),
                        vec![make::action(
                            &w("ca_android_settings"),
                            None,
                            "notifications",
                            None,
                            false,
                        )],
                    ),
                ],
            ))
        }
        _ => None,
    }
}

/// The list widget's choice (Make it yours › Widgets).
pub fn list_widget_row(k: &Kept) -> Row {
    make::choice(
        &w("ca_list_widget_opens"),
        None,
        "list_widget_view_to_open",
        vec![
            (Value::Int(DAILY_VIEW), w("ca_day")),
            (Value::Int(WEEKLY_VIEW), w("ca_week")),
            (Value::Int(MONTHLY_VIEW), w("ca_month")),
            (Value::Int(MONTHLY_DAILY_VIEW), w("ca_month_day")),
            (Value::Int(YEARLY_VIEW), w("ca_year")),
            (Value::Int(EVENTS_LIST_VIEW), w("ca_list")),
            (Value::Int(LAST_VIEW), w("ca_last_view")),
        ],
        Value::Int(int(k, "list_widget_view_to_open")),
    )
}

/// Sets one of Calendar's own settings. False when the key isn't Calendar's.
pub fn set(k: &mut Kept, key: &str, v: &Value) -> bool {
    let known = calendar::settings::defaults()
        .iter()
        .any(|(d, _)| *d == key)
        || calendar::settings::PHONE_ONLY.contains(&key);
    if !known {
        return false;
    }
    let j = match v {
        Value::Bool(b) => serde_json::json!(b),
        Value::Int(i) => serde_json::json!(i),
        Value::Text(t) => serde_json::json!(t),
    };
    let before = k.state.settings.values.get(key).cloned();
    k.state.settings.set(key, j);
    if (key == "vibrate" || key == "reminder_audio_stream")
        && before != k.state.settings.values.get(key).cloned()
    {
        crate::remind::new_channels(k);
    }
    let _ = k.save_state();
    true
}

/// Backups' schedule.
pub fn every(k: &Kept) -> Every {
    Every::from_name(&k.state.own.backup_every)
}

/// How many backups stay.
pub fn keep(k: &Kept) -> usize {
    schedule::default_keep(every(k), k.state.own.backup_keep)
}

/// Whether a backup is due.
pub fn due(k: &Kept, joined: bool, now_ms: i64) -> bool {
    let o = &k.state.own;
    let somewhere = o.backup_folder.is_some() || (joined && o.backup_to_connect);
    somewhere && schedule::due(every(k), o.backup_last, now_ms)
}

/// A backup made (or not): noted.
pub fn noted(k: &mut Kept, made: &Result<(), String>, now_ms: i64) {
    match made {
        Ok(()) => {
            k.state.own.backup_last = now_ms;
            k.state.own.backup_problem = None;
        }
        Err(e) => k.state.own.backup_problem = Some(e.clone()),
    }
    let _ = k.save_state();
}

/// A picked folder's name for the screen.
pub fn folder_name(tree: &str) -> String {
    let id = tree.rsplit('/').next().unwrap_or(tree);
    let id = id
        .replace("%3A", ":")
        .replace("%2F", "/")
        .replace("%20", " ");
    let name = id.rsplit(['/', ':']).find(|s| !s.is_empty()).unwrap_or("");
    if name.is_empty() || name == "primary" {
        "Phone storage".into()
    } else {
        name.to_string()
    }
}

/// The Backups page.
pub fn backups_page(k: &Kept, password: bool, joined: bool, now_ms: i64) -> Page {
    let o = &k.state.own;
    plenty_ui::settings::backups(&plenty_ui::settings::Backups {
        folder: o.backup_folder.as_deref().map(folder_name),
        every: o.backup_every.clone(),
        password,
        joined,
        to_connect: o.backup_to_connect,
        last: o.backup_last,
        now: now_ms,
        problem: o.backup_problem.clone(),
        keep: keep(k),
    })
}

/// The note on Plenty Connect's page: shifts wait for a server update.
pub fn connect_note(k: &Kept, joined: bool) -> Option<String> {
    (joined
        && !k.shifts.is_empty()
        && !k
            .state
            .household
            .collections
            .contains(calendar::wire::SHIFTS))
    .then(|| w("ca_shifts_server_update"))
}

/// The holiday words for a place ("Holidays · Queensland").
pub fn holidays_title(place: &str) -> String {
    fill(
        "ca_holidays_calendar",
        &[&calendar::holidays::place_name(place)],
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn settings_card_is_short_and_has_no_full_stop() {
        let d = super::app().description;
        assert!(!d.trim_end().ends_with('.'), "{d}");
        assert!(!d.contains("Plenty "), "{d}");
    }

    #[test]
    fn version_matches_android() {
        let props = include_str!("../../../gradle.properties");
        let name = props
            .lines()
            .find_map(|l| l.strip_prefix("VERSION_NAME="))
            .unwrap()
            .trim();
        assert_eq!(crate::VERSION, name);
    }

    use super::*;

    #[test]
    fn pages_build() {
        let dir = tempfile::tempdir().unwrap();
        let mut k = Kept::open_in(dir.path()).unwrap();
        for id in [
            ACCOUNTS,
            NEW_EVENTS,
            VIEWS,
            plenty_ui::settings::ids::NOTIFICATIONS,
        ] {
            assert!(page(&k, id, &[], false, false).is_some(), "{id}");
        }
        assert!(set(&mut k, "week_numbers", &Value::Bool(true)));
        assert!(k.state.settings.on("week_numbers"));
        assert!(!set(&mut k, "plenty_theme_mode", &Value::Int(1)));
        // Show in other apps lives on Phone accounts now, not at the foot of the Calendars screen
        let accounts = page(&k, ACCOUNTS, &[], false, false).unwrap();
        assert!(accounts
            .sections
            .iter()
            .flat_map(|s| s.rows.iter())
            .any(|r| format!("{r:?}").contains(MIRROR)));
        let _ = plenty_ui::settings::main(&app());
    }
}
