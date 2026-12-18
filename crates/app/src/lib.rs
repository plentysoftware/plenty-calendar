//! Plenty Calendar in Rust (design handover 1.0.0): the screens wired to Calendar's logic (`calendar-logic`), the engine
//! (`calendar`) and Plenty Core's pieces (`plenty-ui`, `plenty-shell`, `plenty-sync`). What's kept is shared with the
//! shell's hooks (`kept`); the phone is reached only through [`AppPhone`].
//!
//! - this file: the phone, what's on screen, going back, Settings, the dialogs, Plenty Connect, App lock and the start;
//! - [`screens`]: the views, the bar and its menus, search, the Calendars screen, event details, the form, Add shifts
//!   and Calendar's own pages.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex, OnceLock};

use calendar_logic::keep::Kept;
use calendar_logic::phone::{jobs, Phone};
use calendar_logic::{fill, w, ACCENT, BAR};
use plenty_ui::settings::{ids, Page, Row, SyncNow, Value};
use plenty_ui::shared::{Ctx, Nav, Tapped};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

// Slint's generated code isn't held to Calendar's lints (it indexes and unwraps its own layout caches)
#[allow(
    clippy::all,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    missing_docs
)]
mod ui {
    slint::include_modules!();
}
pub use ui::*;

plenty_ui::slint_glue!(CalendarWindow, app_icon);
plenty_ui::colour_glue!(CalendarWindow, 6);
plenty_ui::lock_glue!(CalendarWindow);

#[cfg(target_os = "android")]
mod android;
mod extras;
pub mod kept;
mod othersync;
mod screens;
mod transfer;

/// Calendar's own icons (`ui/icons`, converted from 0.20.4's drawings), by name.
pub(crate) fn app_icon(name: &str) -> Option<&'static [u8]> {
    Some(match name {
        "cal-anniversary" => include_bytes!("../ui/icons/cal-anniversary.svg"),
        "cal-birthday" => include_bytes!("../ui/icons/cal-birthday.svg"),
        "cal-calendar-new" => include_bytes!("../ui/icons/cal-calendar-new.svg"),
        "cal-calendars" => include_bytes!("../ui/icons/cal-calendars.svg"),
        "cal-calendar" => include_bytes!("../ui/icons/cal-calendar.svg"),
        "cal-delete" => include_bytes!("../ui/icons/cal-delete.svg"),
        "cal-edit" => include_bytes!("../ui/icons/cal-edit.svg"),
        "cal-event-new" => include_bytes!("../ui/icons/cal-event-new.svg"),
        "cal-go-to-date" => include_bytes!("../ui/icons/cal-go-to-date.svg"),
        "cal-hide" => include_bytes!("../ui/icons/cal-hide.svg"),
        "cal-holidays" => include_bytes!("../ui/icons/cal-holidays.svg"),
        "cal-import" => include_bytes!("../ui/icons/cal-import.svg"),
        "cal-link" => include_bytes!("../ui/icons/cal-link.svg"),
        "cal-menu" => include_bytes!("../ui/icons/cal-menu.svg"),
        "cal-plus" => include_bytes!("../ui/icons/cal-plus.svg"),
        "cal-print" => include_bytes!("../ui/icons/cal-print.svg"),
        "cal-refresh" => include_bytes!("../ui/icons/cal-refresh.svg"),
        "cal-share" => include_bytes!("../ui/icons/cal-share.svg"),
        "cal-task" => include_bytes!("../ui/icons/cal-task.svg"),
        "cal-today" => include_bytes!("../ui/icons/cal-today.svg"),
        "cal-view-agenda" => include_bytes!("../ui/icons/cal-view-agenda.svg"),
        "cal-view-day" => include_bytes!("../ui/icons/cal-view-day.svg"),
        "cal-view-month" => include_bytes!("../ui/icons/cal-view-month.svg"),
        "cal-view-week" => include_bytes!("../ui/icons/cal-view-week.svg"),
        "cal-view-year" => include_bytes!("../ui/icons/cal-view-year.svg"),
        "cal-widgets" => include_bytes!("../ui/icons/cal-widgets.svg"),
        _ => return None,
    })
}

/// An icon (Calendar's own, else Plenty Core's) as Slint shows it.
pub(crate) fn icon(name: &str) -> slint::Image {
    app_icon(name)
        .or_else(|| plenty_ui::icons::svg(name))
        .and_then(|b| slint::Image::load_from_svg_data(b).ok())
        .unwrap_or_default()
}

/// The app's own icon, for the Settings main page's header card.
const APP_ICON: &[u8] = include_bytes!("../../../docs/icon.svg");

/// A file picked or handed in: its bytes, its name and its type.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Picked {
    /// What's in it.
    pub bytes: Vec<u8>,
    /// Its name ("Footy.ics"), or "".
    pub name: String,
    /// Its type, or "".
    pub mime: String,
}

/// A picked address or scanned code, or None.
pub type GotText = Box<dyn FnOnce(Option<String>) + Send>;

/// What the screens need from the phone besides what Calendar's logic needs (the shell on Android).
pub trait AppPhone: Phone {
    /// Is this app genuine? (About): Some(true) signed with the Plenty app key, Some(false) not, None unknown.
    fn genuine(&self) -> Option<bool> {
        None
    }
    /// Opens a link.
    fn open_link(&self, _url: &str) {}
    /// One of Android's own settings pages (`notifications`, `app`, `accessibility`, `add_account`).
    fn open_system(&self, _page: &str) {}
    /// Opens another app by its package (DAVx⁵), or its F-Droid page when it isn't there.
    fn open_app(&self, _package: &str) -> bool {
        false
    }
    /// Whether another app is on the phone.
    fn has_app(&self, _package: &str) -> bool {
        false
    }
    /// Hide from screenshots.
    fn secure_screen(&self, _on: bool) {}
    /// Starts noticing screenshot tries.
    fn watch_screenshots(&self) {}
    /// A screenshot was tried since last asked.
    fn screenshot_tried(&self) -> bool {
        false
    }
    /// The phone can say when a screenshot is tried.
    fn can_notice_screenshots(&self) -> bool {
        false
    }
    /// The first day of the week from the phone's calendar.
    fn first_day(&self, _country: Option<&str>) -> Option<i32> {
        None
    }
    /// The 24-hour clock on the phone.
    fn phone_24(&self) -> Option<bool> {
        None
    }
    /// Android's version, for feedback.
    fn android(&self) -> String {
        String::new()
    }
    /// The phone's country ("AU").
    fn country(&self) -> String {
        "AU".into()
    }
    /// Copies text.
    fn copy(&self, _text: &str) {}
    /// Android's share sheet with files: (name, type, bytes) each.
    fn share_files(&self, _files: &[(String, String, Vec<u8>)]) -> Result<(), String> {
        Err(w("plenty_move_failed"))
    }
    /// Saves a file where the person picks; `then` hears whether it was written.
    fn save_file(
        &self,
        _name: &str,
        _mime: &str,
        _bytes: Vec<u8>,
        then: Box<dyn FnOnce(bool) + Send>,
    ) {
        then(false);
    }
    /// Opens files the person picks, of this type.
    fn pick_files(&self, _mime: &str, then: Box<dyn FnOnce(Vec<Picked>) + Send>) {
        then(Vec::new());
    }
    /// Reads a file handed in by another app (an .ics opened from Files or an email).
    fn read_file(&self, _address: &str) -> Option<Picked> {
        None
    }
    /// Picks a folder (kept across restarts): its address.
    fn pick_folder(&self, then: GotText) {
        then(None);
    }
    /// Scans a QR code with the camera.
    fn scan_code(&self, _prompt: &str, then: GotText) {
        then(None);
    }
    /// This phone's address on the Wi-Fi and the app's package, for Transfer's Send to a device nearby; None off
    /// the Wi-Fi.
    fn nearby(&self) -> Option<(String, String)> {
        None
    }
    /// Android's fingerprint prompt for App lock: 1 recognised, 0 cancelled, -1 none set up.
    fn ask_fingerprint(&self, then: Box<dyn FnOnce(i32) + Send>) {
        then(-1);
    }
    /// Asks for a permission (`notifications`, `camera`, `calendar`, `contacts`).
    fn ask(&self, _permission: &str) {}
    /// Whether a permission is given.
    fn allowed(&self, _permission: &str) -> bool {
        false
    }
    /// Asks the home screen to place a widget (by its provider); false when it can't.
    fn add_widget(&self, _provider: &str) -> bool {
        false
    }
    /// Android handed the open app a new intent (a shortcut) since this was last asked.
    fn new_opening(&self) -> Option<Option<String>> {
        None
    }
    /// The backup password is set.
    fn has_backup_password(&self) -> bool {
        false
    }
    /// Sets (or with None clears) the backup password.
    fn set_backup_password(&self, _password: Option<&str>) -> Result<(), String> {
        Err(w("plenty_move_failed"))
    }
    /// A backup into a picked folder: the newest `keep` stay.
    fn backup_into(
        &self,
        _tree: &str,
        _bytes: &[u8],
        _name: &str,
        _local: &str,
        _keep: usize,
    ) -> Result<(), String> {
        Err(w("plenty_backups_nowhere"))
    }
    /// This phone's name ("Pixel 9a").
    fn device_name(&self) -> String {
        "Phone".into()
    }
    /// Plenty Connect's client (None on a computer).
    fn client(&self) -> Option<Arc<plenty_sync::Client>> {
        None
    }
    /// Another Plenty app on this phone that's joined: its package and what it says.
    fn joined_here(&self) -> Option<(String, plenty_sync::family::Status)> {
        None
    }
    /// A join link for Calendar from another joined Plenty app on this phone.
    fn code_from(&self, _package: &str) -> Result<plenty_sync::link::JoinLink, String> {
        Err(w("plenty_connect_bad_link"))
    }
    /// Another app's name on the screen, from its package.
    fn app_label(&self, _package: &str) -> Option<String> {
        None
    }
    /// Fetches a linked calendar's address (checked: https, or http at home; 10 MB at most).
    fn fetch(&self, _url: &str) -> Result<Vec<u8>, String> {
        Err(w("cl_cant_fetch"))
    }
    /// Prints a PDF through Android's print screen.
    fn print_pdf(&self, _name: &str, _bytes: &[u8]) -> Result<(), String> {
        Err(w("ca_print_nothing"))
    }
    /// Takes a notification away (a reminder snoozed from the app).
    fn cancel_note(&self, _note: i32) {}
    /// Shares words through Android's share sheet.
    fn share_text(&self, _title: &str, _words: &str) {}
    /// Which of the three widgets `widget` is (its provider's class name).
    fn widget_provider(&self, _widget: i32) -> String {
        String::new()
    }
    /// A widget's set-up is done: back to the home screen.
    fn done_setting_up(&self) {}
    /// Other ways to sync's place; None on a computer.
    fn sync_keep(&self) -> Option<Arc<plenty_sync::phone::keep::Keep>> {
        None
    }
    /// One sync with your other devices and the folder, away from the screen.
    fn other_sync(
        &self,
        _listen_ms: i64,
        _manual: bool,
        then: Box<dyn FnOnce(plenty_sync::phone::runner::Ran) + Send>,
    ) {
        then(plenty_sync::phone::runner::Ran::default());
    }
    /// Pairs with another device.
    fn pair(
        &self,
        _scanned: Option<String>,
        _show: Box<dyn Fn(String) + Send + Sync>,
        _check: Box<dyn Fn(String, String) -> bool + Send + Sync>,
        _stop: Arc<std::sync::atomic::AtomicBool>,
        then: Box<dyn FnOnce(Result<String, plenty_sync::phone::runner::PairProblem>) + Send>,
    ) {
        then(Err(plenty_sync::phone::runner::PairProblem::NoWifi));
    }
    /// Pairings in Calendar's sister apps on this phone that this one hasn't got.
    fn pair_offers(
        &self,
        _mine: Vec<String>,
        then: Box<dyn FnOnce(Vec<plenty_sync::family::PairOffer>) + Send>,
    ) {
        then(Vec::new());
    }
    /// The other Plenty apps here that use the pairing `id`.
    fn pair_used_by(&self, _id: String, then: Box<dyn FnOnce(Vec<String>) + Send>) {
        then(Vec::new());
    }
    /// Unpairs `id` in every Plenty app here.
    fn unpair_everywhere(&self, _id: String) {}
    /// Stops syncing through the folder.
    fn stop_folder(&self) {}
}

/// Shows a QR code to scan (pairing), with Done to close it.
pub(crate) fn show_code(win: &CalendarWindow, title: &str, link: &str, hint: &str) {
    win.set_so_title(title.into());
    let qr = plenty_ui::qr::rgba(link, 6);
    win.set_so_has_code(qr.is_some());
    if let Some((wd, ht, px)) = qr {
        let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&px, wd, ht);
        win.set_so_code(slint::Image::from_rgba8(buf));
    }
    win.set_so_code_label(w("plenty_sync_pair_title").into());
    win.set_so_line(hint.into());
    win.set_so_another(w("plenty_done").into());
    win.set_so_done(w("cancel").into());
    win.set_dialog(13);
}

/// Where Back goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Place {
    /// The views.
    Views,
    /// The Calendars screen.
    Calendars,
    /// An event's details: (event, the time's start).
    Details(i64, i64),
    /// One of Calendar's pages.
    Page(String),
    /// Add shifts.
    Shifts,
    /// Settings.
    Settings,
}

/// What's on screen besides what's kept.
pub(crate) struct Ui {
    /// Is this app genuine? (About), asked once at the start.
    genuine: Option<bool>,
    pub(crate) k: Arc<Mutex<Kept>>,
    pub(crate) nav: Nav,
    pub(crate) places: Vec<Place>,
    pub(crate) here: Place,
    pub(crate) v: screens::ViewState,
    pub(crate) undo: Option<calendar_logic::act::Undo>,
    pub(crate) choosing: Option<(String, Vec<String>)>,
    pub(crate) confirming: Option<String>,
    pub(crate) text_for: String,
    pub(crate) menu_for: String,
    pub(crate) menu_values: Vec<String>,
    pub(crate) country: String,
    pub(crate) ss_back: i32,
    pub(crate) pdate: plenty_ui::pick::Date,
    pub(crate) ptime: plenty_ui::pick::Time,
    pub(crate) date_for: String,
    pub(crate) time_for: String,
    pub(crate) join_link: Option<plenty_sync::link::JoinLink>,
    pub(crate) pass_for: String,
    pub(crate) sync_now: SyncNow,
    pub(crate) welcome: Option<(String, plenty_sync::family::Status)>,
    pub(crate) first_day: std::cell::Cell<Option<i32>>,
}

impl Ui {
    pub(crate) fn t(&self) -> std::sync::MutexGuard<'_, Kept> {
        kept::lock(&self.k)
    }

    pub(crate) fn region(&self, phone: &dyn AppPhone) -> plenty_ui::region::Region {
        let r = plenty_ui::region::Region::new(
            self.t().state.shared.region.clone(),
            &self.country,
            None,
            phone.phone_24(),
        );
        let day = if r.follows_phone() {
            phone.first_day(None)
        } else {
            phone.first_day(Some(r.country()))
        };
        let r = r.with_phone_first_day(day);
        self.first_day.set(Some(r.defaults().first_day));
        r
    }

    pub(crate) fn joined(phone: &dyn AppPhone) -> bool {
        phone.client().is_some_and(|c| c.is_joined())
    }

    fn ctx(&self, _phone: &dyn AppPhone) -> Ctx {
        let t = self.t();
        let mut app = calendar_logic::pages::app();
        app.widgets
            .insert(0, calendar_logic::pages::list_widget_row(&t));
        Ctx {
            app,
            bar: BAR,
            accent: ACCENT,
            phone_country: self.country.clone(),
            today: today(),
            licence: "GPL-3.0-only".into(),
            credits: calendar_logic::pages::credits(),
            internet: true,
            your_data: calendar_logic::pages::your_data(),
            lock: (t.state.lock.on, t.state.lock.after_ms),
            online: calendar_logic::pages::online(&t),
            phone_first_day: self.first_day.get(),
            privacy: privacy_now(self.genuine),
        }
    }
}

pub(crate) fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// The phone's time zone name, noted at start (`run`): jiff's own "system" zone is UTC on Android.
static ZONE: OnceLock<String> = OnceLock::new();

fn today() -> (i32, u32, u32) {
    let d = today_date();
    (i32::from(d.year()), d.month() as u32, d.day() as u32)
}

/// Today on the phone.
pub(crate) fn today_date() -> jiff::civil::Date {
    let tz = ZONE
        .get()
        .and_then(|z| jiff::tz::TimeZone::get(z).ok())
        .unwrap_or_else(jiff::tz::TimeZone::system);
    jiff::Timestamp::from_millisecond(now_ms())
        .map(|t| t.to_zoned(tz).date())
        .unwrap_or_default()
}

pub(crate) fn strings(v: Vec<String>) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(
        v.into_iter().map(SharedString::from).collect::<Vec<_>>(),
    ))
}

/// A message at the foot (no Undo).
pub(crate) fn say(win: &CalendarWindow, text: Option<String>) {
    if let Some(t) = text.filter(|t| !t.is_empty()) {
        win.set_can_undo(false);
        win.set_message(t.into());
    }
}

/// A message with Undo.
pub(crate) fn say_undo(
    win: &CalendarWindow,
    st: &mut Ui,
    text: &str,
    undo: calendar_logic::act::Undo,
) {
    st.undo = Some(undo);
    win.set_can_undo(true);
    win.set_message(text.into());
}

/// Opens a ⋮ menu of (words, value, red) for `what`.
pub(crate) fn menu(
    win: &CalendarWindow,
    st: &mut Ui,
    what: &str,
    items: Vec<(String, String, bool)>,
) {
    let m: Vec<MenuItem> = items
        .iter()
        .map(|(t, _, danger)| MenuItem {
            title: t.clone().into(),
            line: SharedString::new(),
            ticked: false,
            danger: *danger,
        })
        .collect();
    st.menu_for = what.into();
    st.menu_values = items.into_iter().map(|(_, v, _)| v).collect();
    win.set_menu_items(ModelRc::new(VecModel::from(m)));
    win.set_menu(1);
}

/// A choice dialog of (value, words) for `what`, with `now` chosen.
pub(crate) fn choose(
    win: &CalendarWindow,
    st: &mut Ui,
    what: &str,
    title: &str,
    options: Vec<(String, String)>,
    now: &str,
) {
    win.set_choice_title(title.into());
    win.set_choice_index(options.iter().position(|(v, _)| v == now).unwrap_or(0) as i32);
    win.set_choice_options(strings(options.iter().map(|(_, n)| n.clone()).collect()));
    st.choosing = Some((what.into(), options.into_iter().map(|(v, _)| v).collect()));
    win.set_dialog(1);
}

/// "Are you sure?" with the main button's words (and an optional other button).
#[allow(clippy::too_many_arguments)]
pub(crate) fn confirm(
    win: &CalendarWindow,
    st: &mut Ui,
    what: &str,
    title: &str,
    body: &str,
    button: &str,
    cancel: &str,
    danger: bool,
) {
    st.confirming = Some(what.into());
    win.set_confirm_title(title.into());
    win.set_confirm_body(body.into());
    win.set_confirm_button(button.into());
    win.set_confirm_cancel(cancel.into());
    win.set_confirm_danger(danger);
    win.set_confirm_other(SharedString::new());
    win.set_dialog(5);
}

/// A line of words (or a number) asked for in a Plenty dialog.
#[allow(clippy::too_many_arguments)]
pub(crate) fn ask_text(
    win: &CalendarWindow,
    st: &mut Ui,
    what: &str,
    title: &str,
    body: &str,
    label: &str,
    now: &str,
    main: &str,
    decimal: bool,
) {
    st.text_for = what.into();
    win.set_text_title(title.into());
    win.set_text_body(body.into());
    win.set_text_label(label.into());
    win.set_text_hint(SharedString::new());
    win.set_text_text(now.into());
    win.set_text_problem(SharedString::new());
    win.set_text_main(main.into());
    win.set_text_cancel(w("cancel").into());
    win.set_text_decimal(decimal);
    win.set_dialog(22);
}

/// Opens the date picker at a day for `what`.
pub(crate) fn ask_date(
    win: &CalendarWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    d: jiff::civil::Date,
    title: &str,
) {
    st.pdate = plenty_ui::pick::Date::new(i32::from(d.year()), d.month() as u32, d.day() as u32);
    st.date_for = what.into();
    win.set_dp_title(title.into());
    let order = plenty_ui::pick::date_order(&st.region(phone).date_format());
    win.set_dp_order(ModelRc::new(VecModel::from(order.to_vec())));
    show_date(win, st);
    win.set_dialog(21);
}

/// Opens the time picker at a time for `what`.
pub(crate) fn ask_time(
    win: &CalendarWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    what: &str,
    h: u32,
    m: u32,
    title: &str,
) {
    st.ptime = plenty_ui::pick::Time::new(h, m);
    st.time_for = what.into();
    win.set_tp_title(title.into());
    win.set_tp_other(SharedString::new());
    show_time(win, st, phone);
    win.set_dialog(20);
}

/// The day picked.
pub(crate) fn picked_date(st: &Ui) -> jiff::civil::Date {
    jiff::civil::Date::new(
        st.pdate.year as i16,
        st.pdate.month as i8,
        st.pdate.day as i8,
    )
    .unwrap_or_else(|_| today_date())
}

fn show_time(win: &CalendarWindow, st: &Ui, phone: &dyn AppPhone) {
    let h24 = st.region(phone).use_24_hour();
    let shown = st.ptime.shown(h24);
    win.set_tp_hour(shown.hour.into());
    win.set_tp_minute(shown.minute.into());
    win.set_tp_pm(shown.pm);
    win.set_tp_h24(h24);
    win.set_tp_words(shown.words.into());
}

fn show_date(win: &CalendarWindow, st: &Ui) {
    let shown = st.pdate.shown();
    win.set_dp_day(shown.day.into());
    win.set_dp_month(shown.month.into());
    win.set_dp_year(shown.year.into());
    win.set_dp_words(shown.words.into());
}

pub(crate) fn ask_password(win: &CalendarWindow, title: &str, body: &str, main: &str) {
    win.set_pw_title(title.into());
    win.set_pw_body(body.into());
    win.set_pw_label(w("plenty_protect_password").into());
    win.set_pw_problem(SharedString::new());
    win.set_pw_main(main.into());
    win.set_pw_cancel(w("cancel").into());
    win.set_pw_text(SharedString::new());
    win.set_dialog(14);
}

// ---------------------------------------------------------------- going back

/// Opens a screen from where we are (Back comes here).
pub(crate) fn push(st: &mut Ui, next: Place) {
    let here = std::mem::replace(&mut st.here, next);
    st.places.push(here);
}

/// Back to where we came from.
pub(crate) fn go_back(win: &CalendarWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let place = st.places.pop().unwrap_or(Place::Views);
    show_place(win, st, phone, place);
}

/// Shows a place.
pub(crate) fn show_place(win: &CalendarWindow, st: &mut Ui, phone: &dyn AppPhone, place: Place) {
    st.here = place.clone();
    match place {
        Place::Views => to_views(win, st, phone),
        Place::Calendars => screens::show_calendars(win, st, phone),
        Place::Details(id, start) => screens::show_details(win, st, phone, id, start),
        Place::Page(key) => screens::show_page(win, st, phone, &key),
        Place::Shifts => screens::show_shifts(win, st, phone),
        Place::Settings => {
            show_settings(win, st, phone);
            win.set_screen(1);
        }
    }
}

/// Back to the views.
pub(crate) fn to_views(win: &CalendarWindow, st: &mut Ui, phone: &dyn AppPhone) {
    st.places.clear();
    st.here = Place::Views;
    screens::show_main(win, st, phone);
    win.set_screen(0);
}

// ---------------------------------------------------------------- Settings

/// The pages Calendar fills, or None for Plenty Core to build.
fn own_page(st: &Ui, phone: &dyn AppPhone, id: &str) -> Option<Page> {
    if let Some(p) = othersync::page(st, phone, id) {
        return Some(p);
    }
    let client = phone.client();
    let joined = client.as_ref().is_some_and(|c| c.is_joined());
    let h24 = st.region(phone).use_24_hour();
    let t = st.t();
    let picked = t.state.settings.account_calendars();
    let accounts: Vec<(i64, String, bool)> = if id == calendar_logic::pages::ACCOUNTS {
        calendar_logic::accounts::all_account_calendars(phone)
            .iter()
            .map(|c| (c.id, c.name.clone(), picked.contains(&c.id)))
            .collect()
    } else {
        Vec::new()
    };
    if let Some(p) =
        calendar_logic::pages::page(&t, id, &accounts, phone.has_app("at.bitfire.davdroid"), h24)
    {
        return Some(p);
    }
    match id {
        ids::PERMISSIONS => {
            let need =
                |id: &'static str, title: &str, why: &str, perm: &str| plenty_ui::settings::Need {
                    id,
                    title: calendar_logic::w(title),
                    why: calendar_logic::w(why),
                    allowed: phone.allowed(perm),
                };
            Some(plenty_ui::settings::permissions_grouped(
                &[
                    plenty_ui::settings::NeedGroup {
                        label: calendar_logic::w("ca_perm_group_reminders"),
                        needs: vec![need(
                            "notifications",
                            "plenty_perm_notifications",
                            "ca_perm_notifications_why",
                            "notifications",
                        )],
                    },
                    plenty_ui::settings::NeedGroup {
                        label: calendar_logic::w("ca_perm_group_extras"),
                        needs: vec![
                            need(
                                "calendar",
                                "ca_perm_calendar",
                                "ca_perm_calendar_why",
                                "calendar",
                            ),
                            need(
                                "contacts",
                                "ca_perm_contacts",
                                "ca_perm_contacts_why",
                                "contacts",
                            ),
                        ],
                    },
                ],
                Some(calendar_logic::w("ca_perm_note")),
            ))
        }
        ids::BACKUPS => Some(calendar_logic::pages::backups_page(
            &t,
            phone.has_backup_password(),
            joined,
            phone.now(),
        )),
        ids::CONNECT => {
            let c = client.as_ref();
            let welcome = if joined {
                None
            } else {
                st.welcome.as_ref().map(|(_, s)| {
                    (
                        s.person.clone().unwrap_or_default(),
                        s.house.clone().unwrap_or_default(),
                    )
                })
            };
            Some(plenty_ui::settings::connect(
                &plenty_ui::settings::Connect {
                    description: None,
                    note: calendar_logic::pages::connect_note(&t, joined),
                    joined,
                    needs_rejoin: c.is_some_and(|c| c.needs_rejoin()),
                    server: c.and_then(|c| c.server_name()),
                    person: c.and_then(|c| c.person_name()),
                    device: c.and_then(|c| c.device_name()),
                    home: c.and_then(|c| c.home()),
                    away: c.and_then(|c| c.away()),
                    encrypted: match c {
                        Some(c) if c.needs_rejoin() => plenty_ui::settings::Encrypted::Rejoin,
                        Some(c) if c.is_key_checked() => plenty_ui::settings::Encrypted::Yes,
                        Some(c) if c.is_encrypted() => plenty_ui::settings::Encrypted::Unchecked,
                        _ => plenty_ui::settings::Encrypted::No,
                    },
                    last_sync: t.state.own.last_sync,
                    now: phone.now(),
                    last_problem: t.state.own.last_problem.clone(),
                    sync_now: st.sync_now.clone(),
                    waiting_for: None,
                    every: t.state.own.sync_minutes,
                    kinds: calendar_logic::pages::kinds(&t),
                    stays_here: Vec::new(),
                    welcome_back: welcome,
                },
            ))
        }
        _ => None,
    }
}

pub(crate) fn show_settings(win: &CalendarWindow, st: &Ui, phone: &dyn AppPhone) {
    let _ = st.region(phone);
    let cx = st.ctx(phone);
    let (page, ic) = {
        let s = st.t().state.shared.clone();
        let own = |id: &str| own_page(st, phone, id);
        (
            st.nav.page(&s, &cx, &own),
            st.nav.header_icon(&s, &cx, &own),
        )
    };
    win.set_settings_title(page.title.clone().into());
    win.set_settings_header(
        if st.nav.query.trim().is_empty() {
            if st.nav.stack.is_empty() {
                "Calendar".to_string()
            } else {
                page.title.clone()
            }
        } else {
            String::new()
        }
        .into(),
    );
    win.set_settings_line(page.description.clone().into());
    let (img, has, is_app) = settings_header_icon(&ic, APP_ICON);
    win.set_settings_header_icon(img);
    win.set_settings_has_header_icon(has);
    win.set_settings_header_is_app(is_app);
    win.set_settings_sections(settings_sections(&page));
}

/// The bin's rows: (collection, id, title, kind, when).
pub(crate) fn bin_rows(k: &Kept) -> Vec<(String, String, String, String, i64)> {
    let mut out = Vec::new();
    for c in [
        calendar_logic::keep::coll::EVENT,
        calendar_logic::keep::coll::CALENDAR,
        calendar_logic::keep::coll::ALL,
    ] {
        for s in k.store.bin(c).unwrap_or_default() {
            let title = s
                .data
                .get("title")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let kind = match c {
                calendar_logic::keep::coll::EVENT => w("ca_export_events"),
                calendar_logic::keep::coll::CALENDAR => w("ca_calendar"),
                _ => w("ca_every_event"),
            };
            out.push((
                c.to_string(),
                s.id.clone(),
                title,
                kind,
                s.deleted_at.unwrap_or(0),
            ));
        }
    }
    out.sort_by_key(|r| std::cmp::Reverse(r.4));
    out
}

fn show_bin(win: &CalendarWindow, st: &Ui, phone: &dyn AppPhone) {
    let now = phone.now();
    let r = st.region(phone);
    let offset = calendar_logic::phone::tz(phone)
        .to_offset(jiff::Timestamp::from_millisecond(now).unwrap_or(jiff::Timestamp::UNIX_EPOCH))
        .seconds()
        / 60;
    let t = st.t();
    let items: Vec<BinItem> = bin_rows(&t)
        .iter()
        .map(|(_, _, title, kind, at)| BinItem {
            title: if title.is_empty() {
                kind.clone()
            } else {
                format!("{title} · {kind}")
            }
            .into(),
            line: plenty_ui::bin::line(
                *at,
                now,
                i64::from(offset),
                &r.date_format(),
                r.use_24_hour(),
            )
            .into(),
        })
        .collect();
    win.set_bin_items(ModelRc::new(VecModel::from(items)));
    let bw = plenty_ui::bin::words();
    win.set_bin_title(bw.title.into());
    win.set_bin_explain(bw.explain.into());
    win.set_bin_nothing(bw.nothing.into());
    win.set_bin_empty_label(bw.empty.into());
    win.set_bin_restore(bw.restore.into());
    win.set_bin_use(t.state.shared.use_bin);
    win.set_bin_use_label(bw.use_label.into());
    win.set_bin_use_info(bw.use_info.into());
    win.set_bin_export_label(bw.export.into());
}

pub(crate) fn apply_look(win: &CalendarWindow, st: &Ui) {
    let t = st.t();
    let c = &t.state.shared.choices;
    apply_theme(win, c, true, BAR, ACCENT);
    win.set_long_messages(c.long_messages);
}

/// After a change: reminders planned again, widgets drawn, shortcuts set, a sync soon.
pub(crate) fn changed(st: &Ui, phone: &dyn AppPhone) {
    let accounts = {
        let t = st.t();
        calendar_logic::accounts::account_events(&t, phone)
    };
    let t = st.t();
    let plan = calendar_logic::remind::plan(&t, phone, &accounts);
    calendar_logic::remind::make_channels(&t, phone);
    phone.plan_reminders(&plan);
    phone.set_shortcuts(&calendar_logic::widgets::shortcuts(&t));
    let mirror = t.state.own.mirror_on;
    drop(t);
    phone.widgets_changed();
    if Ui::joined(phone) {
        phone.run_job(jobs::SYNC, true);
    }
    if mirror {
        phone.run_job(jobs::MIRROR, false);
    }
}

/// A Settings value: What this app sends, Plenty Connect's or Backups' choices, Calendar's own, or a shared one.
fn set_value(
    win: &CalendarWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    key: &str,
    v: &Value,
    row: Option<&Row>,
) {
    if let Some(kind) = row.and_then(Row::sends_kind) {
        let mut t = st.t();
        let on = matches!(v, Value::Bool(true));
        match kind {
            "settings" => t.state.own.send_settings = on,
            _ => t.state.own.send_events = on,
        }
        let _ = t.save_state();
        phone.run_job(jobs::SYNC, true);
        return;
    }
    {
        let mut t = st.t();
        let o = &mut t.state.own;
        let mut done = true;
        match (key, v) {
            ("sync_minutes", Value::Int(m)) => {
                o.sync_minutes = *m;
                othersync::schedule(phone, *m);
            }
            ("every", Value::Text(e)) => o.backup_every = e.clone(),
            ("keep", Value::Int(n)) => o.backup_keep = usize::try_from(*n).ok(),
            ("to_connect", Value::Bool(on)) => o.backup_to_connect = *on,
            ("unlock_timeout_duration_ms", Value::Int(ms)) => t.state.lock.after_ms = (*ms).max(0),
            _ => done = false,
        }
        if done {
            let _ = t.save_state();
            return;
        }
    }
    if key == "plenty_backup_password" {
        if matches!(v, Value::Bool(true)) {
            st.pass_for = "backup_password".into();
            ask_password(
                win,
                &w("plenty_backup_password"),
                &w("plenty_backup_password_info"),
                &w("ok"),
            );
        } else {
            let _ = phone.set_backup_password(None);
        }
        return;
    }
    if key == "caldav_sync" && matches!(v, Value::Bool(true)) && !phone.calendar_allowed() {
        phone.ask("calendar");
    }
    let mine = {
        let mut t = st.t();
        calendar_logic::pages::set(&mut t, key, v)
    };
    if mine {
        changed(st, phone);
        return;
    }
    let did = {
        let mut t = st.t();
        let c = t.state.shared.set(key, v);
        if c && key == "plenty_secure_screen" {
            t.state.shared.screenshots_asked = true;
        }
        if c {
            let _ = t.save_state();
        }
        c
    };
    if did {
        if key == "plenty_secure_screen" {
            phone.secure_screen(st.t().state.shared.hide_screens);
        }
        if key == "plenty_offline"
            || key == "plenty_proxy"
            || key.starts_with("plenty_share")
            || key == "plenty_plain_names"
        {
            let problem = apply_outside(&st.t().state.shared);
            if problem.is_some() {
                say(win, problem);
            }
        }
        if key == "plenty_widget_style" || key == "plenty_bar_color" || key == "plenty_accent_color"
        {
            phone.widgets_changed();
        }
        apply_look(win, st);
    } else if key == "plenty_ha_colour" {
        let mut t = st.t();
        t.state.settings.set(
            key,
            serde_json::json!(match v {
                Value::Int(i) => *i,
                _ => 0,
            }),
        );
        let _ = t.save_state();
    }
}

/// Writes a backup into a folder: (folder, bytes, name, local time, how many to keep).
pub type BackupInto<'a> = dyn Fn(&str, &[u8], &str, &str, usize) -> Result<(), String> + 'a;

pub(crate) fn local_stamp(phone: &dyn Phone) -> String {
    let d = jiff::Timestamp::from_millisecond(phone.now())
        .map(|t| t.to_zoned(calendar_logic::phone::tz(phone)).datetime())
        .unwrap_or_default();
    format!(
        "{:04}-{:02}-{:02}-{:02}{:02}",
        d.year(),
        d.month(),
        d.day(),
        d.hour(),
        d.minute()
    )
}

/// Back up now (and the scheduled one): Calendar's own export to the folder, and a copy on Plenty Connect.
pub fn back_up(
    phone: &dyn Phone,
    client: Option<Arc<plenty_sync::Client>>,
    into: &BackupInto<'_>,
    k: &Arc<Mutex<Kept>>,
) -> Result<(), String> {
    let (bytes, folder, keep, to_connect) = {
        let t = kept::lock(k);
        (
            calendar_logic::data::export(&t, calendar_logic::data::What::default(), phone.now())
                .to_string()
                .into_bytes(),
            t.state.own.backup_folder.clone(),
            calendar_logic::pages::keep(&t),
            t.state.own.backup_to_connect,
        )
    };
    let name = format!("plenty-calendar-{}.json", local_stamp(phone));
    let client = client.filter(|c| c.is_joined());
    if folder.is_none() && !(to_connect && client.is_some()) {
        return Err(w("plenty_backups_nowhere"));
    }
    let mut result = Ok(());
    if let Some(tree) = &folder {
        result = into(tree, &bytes, &name, &local_stamp(phone), keep);
    }
    if let (true, Some(c)) = (to_connect, client) {
        if let Err(e) = c.upload(
            &format!("/api/v1/backups?app=calendar&name={name}"),
            &bytes,
            "application/json",
        ) {
            if result.is_ok() && folder.is_none() {
                result = Err(e.message);
            }
        }
    }
    let mut t = kept::lock(k);
    calendar_logic::pages::noted(&mut t, &result, phone.now());
    result
}

// ---------------------------------------------------------------- Plenty Connect

fn show_join(
    win: &CalendarWindow,
    link: &plenty_sync::link::JoinLink,
    person: Option<&str>,
    state: &plenty_ui::join::State,
) {
    let v = plenty_ui::join::view(
        link.home.as_deref(),
        link.away.as_deref(),
        link.fingerprint.is_some(),
        person,
        state,
    );
    win.set_j_bar(w("plenty_connect").into());
    win.set_j_title(v.title.into());
    win.set_j_house(v.house.into());
    win.set_j_text(v.text.into());
    win.set_j_home_label(v.home.0.into());
    win.set_j_home(v.home.1.into());
    win.set_j_away_label(v.away.0.into());
    win.set_j_away(v.away.1.into());
    win.set_j_checked(v.checked_line.into());
    win.set_j_hint(v.name_hint.into());
    win.set_j_note(v.name_note.into());
    win.set_j_locked(v.locked_name.is_some());
    if let Some(n) = v.locked_name {
        win.set_j_name(n.into());
    }
    win.set_j_show_name(v.show_name);
    win.set_j_button(v.button.into());
    win.set_j_enabled(v.enabled);
    win.set_j_busy(matches!(
        state,
        plenty_ui::join::State::Joining | plenty_ui::join::State::Checking
    ));
    win.set_j_status(v.status.into());
}

fn start_join(win: &CalendarWindow, st: &mut Ui, phone: &dyn AppPhone, text: &str) {
    let Some(link) = plenty_sync::link::JoinLink::parse(text.trim()) else {
        say(win, Some(w("plenty_connect_bad_link")));
        return;
    };
    st.join_link = Some(link.clone());
    show_join(win, &link, None, &plenty_ui::join::State::Checking);
    win.set_screen(7);
    let Some(c) = phone.client() else { return };
    let weak = win.as_weak();
    std::thread::spawn(move || {
        let preview = c.preview(&link).ok().flatten();
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(win) = weak.upgrade() {
                let person = preview.as_ref().and_then(|v| v.person.clone());
                show_join(
                    &win,
                    &link,
                    person.as_deref(),
                    &plenty_ui::join::State::Ready {
                        house: preview.map(|v| v.house),
                    },
                );
            }
        });
    });
}

fn join(
    win: &CalendarWindow,
    phone: &dyn AppPhone,
    link: plenty_sync::link::JoinLink,
    name: Option<String>,
    first_open: bool,
) {
    let Some(c) = phone.client() else {
        say(win, Some(w("plenty_move_failed")));
        return;
    };
    let device = phone.device_name();
    let weak = win.as_weak();
    let shown_link = link.clone();
    std::thread::spawn(move || {
        let result = c
            .join(&link, &device, name.as_deref())
            .and_then(|_| c.hello())
            .map(|_| c.server_name().unwrap_or_default())
            .map_err(|e| e.message);
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(win) = weak.upgrade() {
                let state = match result {
                    Ok(house) => {
                        win.invoke_synced();
                        plenty_ui::join::State::Joined { house }
                    }
                    Err(e) => plenty_ui::join::State::Failed(e),
                };
                if first_open {
                    win.set_screen(7);
                }
                show_join(&win, &shown_link, None, &state);
            }
        });
    });
}

// ---------------------------------------------------------------- start

/// Wires a callback: the window, what's on screen (borrowed only if it's free: a callback that comes while another
/// is still running does nothing, rather than crash), and the phone.
macro_rules! on {
    ($win:ident, $st:ident, $phone:ident, $set:ident, || $body:block) => {
        on!($win, $st, $phone, $set, | | $body)
    };
    ($win:ident, $st:ident, $phone:ident, $set:ident, |$($arg:pat_param),*| $body:block) => {{
        let w2 = $win.as_weak();
        let $st = $st.clone();
        let $phone = $phone.clone();
        $win.$set(move |$($arg),*| {
            let Some($win) = w2.upgrade() else { return };
            let _ = (&$win, &$st, &$phone);
            $body
        });
    }};
}
pub(crate) use on;

/// Borrows what's on screen for a callback, or returns (it's busy in another callback).
macro_rules! take {
    ($st:ident) => {
        match $st.try_borrow_mut() {
            Ok(s) => s,
            Err(_) => return,
        }
    };
}
pub(crate) use take;

/// What the app does as it's left (false) and comes back (true).
type Life = RefCell<Option<Box<dyn Fn(bool)>>>;

thread_local! {
    static LIFE: Life = const { RefCell::new(None) };
}

/// Android's Stop (false) and Start (true), from the app's start-up (android.rs).
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub(crate) fn lifecycle(back: bool) {
    LIFE.with(|l| {
        if let Ok(l) = l.try_borrow() {
            if let Some(f) = l.as_ref() {
                f(back);
            }
        }
    });
}

thread_local! {
    /// Files handed back from a picker, for `file_in`.
    static FILE_IN: RefCell<Vec<Picked>> = const { RefCell::new(Vec::new()) };
}

/// Hands files back to the screen's thread, then `file_in(tag)` takes them.
pub(crate) fn hand_in(win: &slint::Weak<CalendarWindow>, tag: &str, got: Vec<Picked>) {
    let w3 = win.clone();
    let tag = tag.to_string();
    let _ = slint::invoke_from_event_loop(move || {
        if let Some(win) = w3.upgrade() {
            FILE_IN.with(|f| *f.borrow_mut() = got);
            win.invoke_file_in(tag.into());
        }
    });
}

/// The files handed back for `file_in`.
pub(crate) fn taken_in() -> Vec<Picked> {
    FILE_IN.with(|f| std::mem::take(&mut *f.borrow_mut()))
}

/// Where Android's app-settings button opens the app.
pub const SETTINGS_PLACE: &str = "settings";
/// Where a `plentyconnect://join` link opens the app: this, then the link.
pub const JOIN_PLACE: &str = "join_link:";
/// Where an .ics file handed in opens the app: this, then its address.
pub const FILE_PLACE: &str = "ics:";

/// Where the app was asked to open: a shortcut or the tile (`new_event`, `new_task`, `add_shifts`), a reminder or a
/// widget (`event:<id>:<start>`, `day:YYYYMMDD`, `view:<n>`), Settings, a file.
fn open_at(win: &CalendarWindow, st: &mut Ui, phone: &dyn AppPhone, place: &str) {
    let place = calendar_logic::widgets::place_of(place);
    match place.as_str() {
        "new_event" => {
            to_views(win, st, phone);
            screens::new_event(win, st, phone, false, None);
        }
        "new_task" => {
            to_views(win, st, phone);
            screens::new_event(win, st, phone, true, None);
        }
        "add_shifts" => {
            to_views(win, st, phone);
            push(st, Place::Shifts);
            screens::show_shifts(win, st, phone);
        }
        SETTINGS_PLACE => {
            st.nav = Nav::default();
            push(st, Place::Settings);
            show_settings(win, st, phone);
            win.set_screen(1);
        }
        p => {
            if let Some(id) = plenty_shell::widget::setting_up(p) {
                extras::open_widget_setup(win, st, phone, id);
            } else if let Some(rest) = p.strip_prefix("snooze:") {
                extras::open_snooze(win, st, phone, rest);
            } else if let Some(rest) = p.strip_prefix("event:") {
                let mut parts = rest.split(':');
                let id = parts
                    .next()
                    .and_then(|x| x.parse::<i64>().ok())
                    .unwrap_or(0);
                let start = parts
                    .next()
                    .and_then(|x| x.parse::<i64>().ok())
                    .unwrap_or(0);
                to_views(win, st, phone);
                push(st, Place::Details(id, start));
                screens::show_details(win, st, phone, id, start);
            } else if let Some(code) = p.strip_prefix("day:") {
                if let Some(d) = calendar::time::from_code(code) {
                    st.v.at = d;
                    to_views(win, st, phone);
                }
            } else if let Some(n) = p.strip_prefix("view:") {
                if let Ok(n) = n.parse::<i64>() {
                    screens::set_view(st, n);
                }
                to_views(win, st, phone);
            } else if let Some(ms) = p.strip_prefix("time:") {
                if let Ok(ms) = ms.parse::<i64>() {
                    st.v.at = calendar::time::date_of(ms / 1000, &calendar_logic::phone::tz(phone));
                }
                to_views(win, st, phone);
            } else if let Some(addr) = p.strip_prefix(FILE_PLACE) {
                to_views(win, st, phone);
                screens::ics_opened(win, st, phone, addr);
            } else if let Some(fields) = p.strip_prefix("insert:") {
                to_views(win, st, phone);
                screens::new_event(win, st, phone, false, Some(fields.to_string()));
            }
        }
    }
}

/// First open's one screen (handover §5.11).
fn welcome_words(win: &CalendarWindow) {
    let fo = plenty_ui::first_open::one_screen_join("Plenty Calendar", &w("ca_first_body"));
    win.set_fo_title(fo.title.into());
    win.set_fo_body(fo.body.into());
    win.set_fo_tagline(SharedString::new());
    win.set_fo_main(w("ca_start_fresh").into());
    win.set_fo_second(fo.second.into());
    win.set_fo_third(fo.third.into());
    win.set_fo_link(fo.link.into());
}

fn handle_opened(
    win: &CalendarWindow,
    st: &mut Ui,
    phone: &dyn AppPhone,
    opened_at: Option<&str>,
    first: bool,
) {
    if let Some(link) = opened_at.and_then(|p| p.strip_prefix(JOIN_PLACE)) {
        start_join(win, st, phone, link);
    } else if !first {
        if let Some(place) = opened_at {
            open_at(win, st, phone, place);
        }
    }
}

fn opened_again(win: &CalendarWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    let Some(opened) = phone.new_opening() else {
        return;
    };
    let Ok(mut s) = st.try_borrow_mut() else {
        return;
    };
    let first = !s.t().state.welcomed;
    handle_opened(win, &mut s, phone.as_ref(), opened.as_deref(), first);
}

fn words(win: &CalendarWindow) {
    win.set_w_settings(w("settings").into());
    win.set_w_more("More options".into());
    win.set_w_back(w("plenty_core_back").into());
    win.set_w_use(w("plenty_sync_offer_use").into());
    // (title, body, the save button's word, don't save): the pinned Save is "Save"
    let (save_title, _, save, dont) = plenty_ui::form::save_changes();
    win.set_w_save_title(save_title.into());
    win.set_w_save(save.into());
    win.set_w_dont_save(dont.into());
    win.set_w_cancel(w("cancel").into());
    win.set_w_edit(w("ca_edit").into());
    win.set_w_mark_done(w("ca_mark_done").into());
    win.set_w_mark_not_done(w("ca_mark_not_done").into());
    win.set_confirm_cancel(w("cancel").into());
    win.set_qr_done(w("plenty_done").into());
    win.set_search_hint(w("ca_search_events").into());
    win.set_ss_title(w("plenty_core_screenshots_blocked_title").into());
    win.set_ss_body(fill("plenty_core_screenshots_blocked_body", &["Plenty Calendar"]).into());
    win.set_ss_question(fill("plenty_core_screenshots_allow_title", &["Plenty Calendar"]).into());
    win.set_ss_question_body(w("plenty_core_screenshots_allow_body").into());
    win.set_ss_allow(w("plenty_core_screenshots_allow").into());
    win.set_ss_keep_off(w("plenty_core_screenshots_keep_off").into());
}

/// Shows whatever's on screen again (after a hook, a sync, coming back).
pub(crate) fn refresh(win: &CalendarWindow, st: &mut Ui, phone: &dyn AppPhone) {
    match win.get_screen() {
        0 => screens::show_main(win, st, phone),
        10 => screens::show_calendars(win, st, phone),
        14 => {
            if let Place::Page(key) = st.here.clone() {
                screens::show_page(win, st, phone, &key);
            }
        }
        1 => show_settings(win, st, phone),
        _ => {}
    }
}

/// Runs the app in `win`, opened at `opened_at`.
pub fn run(win: &CalendarWindow, phone: Rc<dyn AppPhone>, opened_at: Option<String>) {
    phone.log("start");
    let _ = ZONE.set(phone.zone());
    let k = kept::kept(phone.as_ref());
    let st = Rc::new(RefCell::new(Ui {
        genuine: phone.genuine(),
        k: k.clone(),
        nav: Nav::default(),
        places: Vec::new(),
        here: Place::Views,
        v: screens::ViewState::new(today_date(), &kept::lock(&k)),
        undo: None,
        choosing: None,
        confirming: None,
        text_for: String::new(),
        menu_for: String::new(),
        menu_values: Vec::new(),
        country: phone.country(),
        ss_back: 0,
        pdate: plenty_ui::pick::Date::new(2026, 12, 15),
        ptime: plenty_ui::pick::Time::new(9, 0),
        date_for: String::new(),
        time_for: String::new(),
        join_link: None,
        pass_for: String::new(),
        sync_now: SyncNow::Idle,
        welcome: None,
        first_day: std::cell::Cell::new(None),
    }));
    // offline mode, the proxy, What this app sent and the sharing switches, from the start
    let _ = apply_outside(&st.borrow().t().state.shared);
    let first = {
        let mut t = kept::lock(&k);
        let _ = t.store.empty_bin(phone.now(), false);
        let _ = t.ensure_first_calendar(phone.now());
        !t.state.welcomed
    };
    {
        let s = st.borrow();
        apply_look(win, &s);
        changed(&s, phone.as_ref());
        if s.t().state.links.iter().any(|l| l.due(phone.now())) {
            phone.run_job(jobs::LINKS, true);
        }
    }
    words(win);
    screens::words(win);
    phone.watch_screenshots();
    if st.borrow().t().state.shared.hide_screens {
        phone.secure_screen(true);
    }
    welcome_words(win);
    if first {
        let here = phone.joined_here().filter(|_| !Ui::joined(phone.as_ref()));
        if let Some((pkg, status)) = here {
            let jh = plenty_ui::first_open::JoinedHere {
                app: phone
                    .app_label(&pkg)
                    .unwrap_or_else(|| "Plenty Connect".into()),
                house: status.house.clone().unwrap_or_default(),
                person: status.person.clone(),
            };
            let syncs = vec![w("ca_sync_events"), "Calendar's settings".to_string()];
            let uc = plenty_ui::first_open::use_connect(&jh, "Calendar", &syncs);
            win.set_fo_title(uc.title.into());
            win.set_fo_body(
                format!(
                    "{} keeps your household's calendars in step on every phone.",
                    status.house.clone().unwrap_or_default()
                )
                .into(),
            );
            win.set_fo_tagline(SharedString::new());
            win.set_fo_main(uc.main.into());
            win.set_fo_second(uc.second.into());
            win.set_fo_card_title(uc.card_title.into());
            win.set_fo_card_lines(strings(uc.card_lines));
            st.borrow_mut().welcome = Some((pkg, status));
            win.set_screen(8);
        } else {
            win.set_screen(2);
        }
    } else {
        let mut s = st.borrow_mut();
        to_views(win, &mut s, phone.as_ref());
    }
    wire(win, &st, &phone);
    handle_opened(
        win,
        &mut st.borrow_mut(),
        phone.as_ref(),
        opened_at.as_deref(),
        first,
    );
    let lock = st.borrow().t().state.lock.clone();
    if lock.locks(now_ms()) {
        open_lock(win, plenty_ui::lock::Purpose::Open, &lock);
    }
}

fn wire(win: &CalendarWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    othersync::set_screen(win, st, phone);
    othersync::schedule(phone.as_ref(), st.borrow().t().state.own.sync_minutes);
    screens::wire(win, st, phone);
    wire_dialogs(win, st, phone);
    wire_settings(win, st, phone);
    wire_start(win, st, phone);
    let w2 = win.as_weak();
    let st2 = st.clone();
    let phone2 = phone.clone();
    kept::on_hooked(Box::new(move || {
        let Some(win) = w2.upgrade() else { return };
        let Ok(mut s) = st2.try_borrow_mut() else {
            return;
        };
        if s.sync_now == SyncNow::Syncing {
            let problem = s.t().state.own.last_problem.clone();
            s.sync_now = match problem {
                Some(p) => SyncNow::Failed(p),
                None => SyncNow::Synced,
            };
        }
        if win.get_dialog() == 0 && win.get_menu() == 0 && !win.get_f_asking() {
            refresh(&win, &mut s, phone2.as_ref());
        }
    }));
}

fn wire_dialogs(win: &CalendarWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    on!(win, st, phone, on_dialog_back, || {
        let d = win.get_dialog();
        if d == 13 {
            othersync::code_closed();
        }
        if let Ok(mut s) = st.try_borrow_mut() {
            if d == 1 {
                s.choosing = None;
            }
            let was = s.confirming.take();
            if d == 5 {
                othersync::cancelled(was.as_deref());
            }
        }
        win.set_dialog(0);
    });
    on!(win, st, phone, on_menu_picked, |i| {
        win.set_menu(0);
        let mut s = take!(st);
        let what = std::mem::take(&mut s.menu_for);
        let values = std::mem::take(&mut s.menu_values);
        let Some(v) = usize::try_from(i).ok().and_then(|i| values.get(i)).cloned() else {
            return;
        };
        screens::menu_picked(&win, &mut s, phone.as_ref(), &what, &v);
    });
    on!(win, st, phone, on_chose, |i| {
        let mut s = take!(st);
        if let Some((what, values)) = s.choosing.take() {
            let Some(v) = usize::try_from(i).ok().and_then(|i| values.get(i)).cloned() else {
                return;
            };
            if othersync::chose(&win, &mut s, phone.as_ref(), &what, &v) {
                return;
            }
            screens::chose(&win, &mut s, phone.as_ref(), &what, &v);
            return;
        }
        let picked = s.nav.chose(usize::try_from(i).ok());
        if let Some((key, v)) = picked {
            set_value(&win, &mut s, phone.as_ref(), &key, &v, None);
            show_settings(&win, &s, phone.as_ref());
        }
    });
    on!(win, st, phone, on_confirmed, || {
        let mut s = take!(st);
        let what = s.confirming.take().unwrap_or_default();
        confirmed(&win, &mut s, phone.as_ref(), &what);
    });
    on!(win, st, phone, on_confirm_other_pressed, || {
        let mut s = take!(st);
        let what = s.confirming.take().unwrap_or_default();
        screens::confirmed_other(&win, &mut s, phone.as_ref(), &what);
    });
    on!(win, st, phone, on_confirm_cancelled, || {
        let was = take!(st).confirming.take();
        othersync::cancelled(was.as_deref());
    });
    on!(win, st, phone, on_text_done, |text| {
        let mut s = take!(st);
        let what = std::mem::take(&mut s.text_for);
        win.set_dialog(0);
        if what == "join" {
            start_join(&win, &mut s, phone.as_ref(), &text);
            return;
        }
        screens::text_done(&win, &mut s, phone.as_ref(), &what, &text);
    });
    on!(win, st, phone, on_text_cancelled, || {
        take!(st).text_for.clear();
    });
    on!(win, st, phone, on_tp_stepped, |p, by| {
        let mut s = take!(st);
        s.ptime.step(p, by);
        show_time(&win, &s, phone.as_ref());
    });
    on!(win, st, phone, on_tp_half, |pm| {
        let mut s = take!(st);
        s.ptime.set_pm(pm);
        show_time(&win, &s, phone.as_ref());
    });
    on!(win, st, phone, on_tp_use, || {
        let mut s = take!(st);
        let what = std::mem::take(&mut s.time_for);
        let (h, m) = (s.ptime.hour, s.ptime.minute);
        screens::time_picked(&win, &mut s, phone.as_ref(), &what, h, m);
    });
    on!(win, st, phone, on_tp_other_pressed, || {});
    on!(win, st, phone, on_dp_stepped, |p, by| {
        let mut s = take!(st);
        s.pdate.step(p, by);
        show_date(&win, &s);
    });
    on!(win, st, phone, on_dp_use, || {
        let mut s = take!(st);
        let what = std::mem::take(&mut s.date_for);
        let d = picked_date(&s);
        screens::date_picked(&win, &mut s, phone.as_ref(), &what, d);
    });
    on!(win, st, phone, on_so_another_way, || {
        win.set_dialog(0);
        othersync::code_closed();
    });
    on!(win, st, phone, on_so_closed, || {
        othersync::code_closed();
    });
    on!(win, st, phone, on_pw_done, |text| {
        let mut s = take!(st);
        let what = s.pass_for.clone();
        if what == "folder_pw" {
            if text.trim().is_empty() {
                return;
            }
            win.set_dialog(0);
            othersync::folder_password(&win, &s, phone.as_ref(), &text);
        } else if what == "backup_password" {
            if text.trim().is_empty() {
                return;
            }
            win.set_dialog(0);
            let r = phone.set_backup_password(Some(&text));
            say(
                &win,
                Some(r.map(|_| w("plenty_settings_saved")).unwrap_or_else(|e| e)),
            );
            show_settings(&win, &s, phone.as_ref());
        } else {
            win.set_dialog(0);
            screens::password_given(&win, &mut s, phone.as_ref(), &what, &text);
        }
    });
    on!(win, st, phone, on_pw_cancelled, || {
        take!(st).pass_for.clear();
    });
    on!(win, st, phone, on_undo, || {
        let mut s = take!(st);
        let Some(u) = s.undo.take() else { return };
        {
            let mut t = s.t();
            let _ = calendar_logic::act::undo(&mut t, phone.as_ref(), &u);
        }
        win.set_message(SharedString::new());
        changed(&s, phone.as_ref());
        refresh(&win, &mut s, phone.as_ref());
    });
}

fn confirmed(win: &CalendarWindow, st: &mut Ui, phone: &dyn AppPhone, what: &str) {
    if othersync::confirmed(win, st, phone, what) || screens::confirmed(win, st, phone, what) {
        return;
    }
    match what {
        "leave" | "leave_all" => {
            let Some(c) = phone.client() else { return };
            let all = what == "leave_all";
            let k = st.k.clone();
            let weak = win.as_weak();
            let zone = phone.zone();
            let now = phone.now();
            std::thread::spawn(move || {
                let r = c.leave(all).map_err(|e| e.message);
                if r.is_ok() {
                    let mut t = kept::lock(&k);
                    calendar_logic::connect::forget(&mut t, &kept::Quiet { zone, now });
                }
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(win) = weak.upgrade() {
                        win.set_message(
                            r.map(|_| w("plenty_connect_left_keep"))
                                .unwrap_or_else(|e| e)
                                .into(),
                        );
                        win.invoke_tick();
                    }
                });
            });
        }
        "bin_off" => {
            let mut t = st.t();
            t.state.shared.use_bin = false;
            let _ = t.save_state();
            drop(t);
            show_bin(win, st, phone);
        }
        "empty_bin" => {
            let _ = st.t().store.empty_bin(phone.now(), true);
            show_bin(win, st, phone);
        }
        "" => {}
        other => {
            let app = st.ctx(phone).app;
            if let Some(d) = plenty_ui::actions::action(other, &app, &phone.android()) {
                do_action(win, st, phone, d);
            }
        }
    }
}

fn do_action(win: &CalendarWindow, st: &mut Ui, phone: &dyn AppPhone, d: plenty_ui::actions::Do) {
    use plenty_ui::actions::{Do, System};
    match d {
        Do::Open(url) => phone.open_link(&url),
        Do::Copy(text) => {
            phone.copy(&text);
            say(win, Some(w("plenty_crash_copied")));
        }
        Do::System(s) => phone.open_system(match s {
            System::Accessibility => "accessibility",
            System::Notifications => "notifications",
            System::AppDetails => "app",
        }),
        Do::Confirm {
            title,
            body,
            button,
            danger,
            then,
        } => {
            confirm(win, st, &then, &title, &body, &button, &w("cancel"), danger);
        }
        Do::ResetSettings => {
            {
                let mut t = st.t();
                t.state.settings = calendar::settings::Settings::default();
                let shown: Vec<i64> = t.calendars.iter().map(|c| c.id).collect();
                for c in shown {
                    t.state.settings.set_shown(c, true);
                }
                t.state.shared = plenty_ui::shared::Shared::default();
                let _ = t.save_state();
            }
            apply_look(win, st);
            phone.secure_screen(st.t().state.shared.hide_screens);
            show_settings(win, st, phone);
        }
    }
}

fn settings_action(win: &CalendarWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) {
    if id == plenty_ui::privacy::CLEAR_SENT {
        clear_sent();
        return;
    }
    if othersync::action(win, st, phone, id)
        || transfer::action(win, st, phone, id)
        || screens::settings_action(win, st, phone, id)
    {
        return;
    }
    match id {
        "scan" | "connect_scan" => {
            let w3 = win.as_weak();
            phone.scan_code(
                &w("plenty_scan_join_prompt"),
                Box::new(move |code| {
                    let Some(code) = code else { return };
                    let _ = slint::invoke_from_event_loop(move || {
                        if let Some(win) = w3.upgrade() {
                            win.invoke_file_in(format!("join:{code}").into());
                        }
                    });
                }),
            );
        }
        "paste" => ask_text(
            win,
            st,
            "join",
            &w("plenty_connect_paste"),
            "",
            &w("plenty_connect_paste"),
            "",
            &w("plenty_sync_offer_use"),
            false,
        ),
        "connect_this" => {
            if let Some((pkg, _)) = st.welcome.clone() {
                match phone.code_from(&pkg) {
                    Ok(link) => join(win, phone, link, None, false),
                    Err(e) => say(win, Some(e)),
                }
            }
        }
        "sync_now" => {
            st.sync_now = SyncNow::Syncing;
            phone.run_job(jobs::SYNC, true);
        }
        "leave" => confirm(
            win,
            st,
            "leave",
            &w("plenty_connect_leave"),
            &w("plenty_connect_leave_one_confirm").replace("%1$s", &w("plenty_connect")),
            &w("plenty_connect_leave"),
            &w("cancel"),
            true,
        ),
        "leave_all" => confirm(
            win,
            st,
            "leave_all",
            &w("plenty_connect_leave_all"),
            &w("plenty_connect_leave_all_info"),
            &w("plenty_connect_leave_all"),
            &w("cancel"),
            true,
        ),
        "backup_folder" => {
            let k = st.k.clone();
            let w3 = win.as_weak();
            phone.pick_folder(Box::new(move |tree| {
                let Some(tree) = tree else { return };
                {
                    let mut t = kept::lock(&k);
                    t.state.own.backup_folder = Some(tree);
                    if t.state.own.backup_every == "OFF" {
                        t.state.own.backup_every = "DAILY".into();
                    }
                    let _ = t.save_state();
                }
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(win) = w3.upgrade() {
                        win.invoke_tick();
                    }
                });
            }));
        }
        "backup_now" => {
            let r = back_up(
                phone,
                phone.client(),
                &|t, b, n, l, keep| phone.backup_into(t, b, n, l, keep),
                &st.k,
            );
            say(
                win,
                Some(r.map(|_| w("plenty_backups_done")).unwrap_or_else(|e| e)),
            );
        }
        "notifications" => {
            if phone.allowed("notifications") {
                phone.open_system("notifications");
            } else {
                phone.ask("notifications");
            }
        }
        "camera" => {
            if phone.allowed("camera") {
                phone.open_system("app");
            } else {
                phone.ask("camera");
            }
        }
        "calendar" | "contacts" => {
            if phone.allowed(id) {
                phone.open_system("app");
            } else {
                phone.ask(id);
            }
        }
        "android_permissions" => phone.open_system("app"),
        "app_lock" => {
            let lock = st.t().state.lock.clone();
            let purpose = if lock.on {
                plenty_ui::lock::Purpose::TurnOff
            } else {
                plenty_ui::lock::Purpose::TurnOn
            };
            open_lock(win, purpose, &lock);
        }
        "bin" => {
            show_bin(win, st, phone);
            win.set_screen(5);
        }
        other => {
            let app = st.ctx(phone).app;
            if let Some(d) = plenty_ui::actions::action(other, &app, &phone.android()) {
                do_action(win, st, phone, d);
            }
        }
    }
}

/// A page row tapped: Calendars and Shifts open Calendar's own screens in place of a page.
fn opened_own_screen(win: &CalendarWindow, st: &mut Ui, phone: &dyn AppPhone) -> bool {
    let Some(top) = st.nav.stack.last().cloned() else {
        return false;
    };
    if top == calendar_logic::pages::CALENDARS {
        st.nav.back();
        push(st, Place::Calendars);
        screens::show_calendars(win, st, phone);
        return true;
    }
    if top == calendar_logic::pages::SHIFTS {
        st.nav.back();
        push(st, Place::Page("shifts".into()));
        screens::show_page(win, st, phone, "shifts");
        return true;
    }
    false
}

fn wire_settings(win: &CalendarWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    on!(win, st, phone, on_open_settings, || {
        let mut s = take!(st);
        s.nav = Nav::default();
        push(&mut s, Place::Settings);
        show_settings(&win, &s, phone.as_ref());
        win.set_screen(1);
    });
    on!(win, st, phone, on_settings_back, || {
        let mut s = take!(st);
        if s.nav.back() {
            show_settings(&win, &s, phone.as_ref());
        } else {
            go_back(&win, &mut s, phone.as_ref());
        }
    });
    on!(win, st, phone, on_settings_searched, |q| {
        let mut s = take!(st);
        s.nav.query = q.to_string();
        show_settings(&win, &s, phone.as_ref());
    });
    on!(win, st, phone, on_settings_toggled, |sec, r, _on| {
        let mut s = take!(st);
        let cx = s.ctx(phone.as_ref());
        let row = {
            let sh = s.t().state.shared.clone();
            let s2 = &*s;
            s2.nav.row(
                &sh,
                &cx,
                &|id| own_page(s2, phone.as_ref(), id),
                sec as usize,
                r as usize,
            )
        };
        if let Some(row) = row {
            if let Tapped::Set(k, v) = s.nav.tap(&row) {
                set_value(&win, &mut s, phone.as_ref(), &k, &v, Some(&row));
            }
        }
        show_settings(&win, &s, phone.as_ref());
    });
    on!(win, st, phone, on_settings_tapped, |sec, r| {
        let mut s = take!(st);
        let cx = s.ctx(phone.as_ref());
        let row = {
            let sh = s.t().state.shared.clone();
            let s2 = &*s;
            s2.nav.row(
                &sh,
                &cx,
                &|id| own_page(s2, phone.as_ref(), id),
                sec as usize,
                r as usize,
            )
        };
        let Some(row) = row else { return };
        match s.nav.tap(&row) {
            Tapped::Opened => {
                if opened_own_screen(&win, &mut s, phone.as_ref()) {
                    return;
                }
                let privacy = s.nav.stack.last().map(String::as_str) == Some(ids::PRIVACY);
                if privacy
                    && s.t().state.shared.ask_about_screenshots()
                    && !phone.can_notice_screenshots()
                {
                    s.ss_back = 1;
                    win.set_screen(9);
                }
            }
            Tapped::Choose {
                title,
                options,
                chosen,
            } => {
                win.set_choice_title(title.into());
                win.set_choice_index(chosen as i32);
                win.set_choice_options(strings(options));
                win.set_dialog(1);
            }
            Tapped::Set(k, v) => set_value(&win, &mut s, phone.as_ref(), &k, &v, Some(&row)),
            Tapped::Action(id) => {
                if !othersync::row_action(&win, &mut s, phone.as_ref(), &id, r as usize) {
                    settings_action(&win, &mut s, phone.as_ref(), &id)
                }
            }
            Tapped::Colour => {
                if let Row::Colour {
                    title,
                    key,
                    palette,
                    chosen,
                    ..
                } = row.base().clone()
                {
                    open_colour(&win, &title, key, &palette, chosen);
                }
            }
            // Transfer between devices' buttons and What's stored (Plenty Core 0.32.0): Calendar's answers
            Tapped::Move(m) => settings_action(&win, &mut s, phone.as_ref(), m.id()),
            // Help and About's links (Plenty Software, Help, the privacy policy)
            Tapped::Open(url) => phone.open_link(&url),
            Tapped::Nothing => {}
        }
        if win.get_screen() == 1 {
            show_settings(&win, &s, phone.as_ref());
        }
    });
    {
        let w2 = win.as_weak();
        let st2 = st.clone();
        let phone2 = phone.clone();
        wire_colour(win, move |key, c| {
            if let Some(win) = w2.upgrade() {
                let Ok(mut s) = st2.try_borrow_mut() else {
                    return;
                };
                if screens::colour_picked(&win, &mut s, phone2.as_ref(), key, c) {
                    return;
                }
                set_value(
                    &win,
                    &mut s,
                    phone2.as_ref(),
                    key,
                    &Value::Int(i64::from(c)),
                    None,
                );
                show_settings(&win, &s, phone2.as_ref());
            }
        });
    }
    on!(win, st, phone, on_bin_restored, |i| {
        let mut s = take!(st);
        let row = bin_rows(&s.t())
            .get(usize::try_from(i).unwrap_or(usize::MAX))
            .cloned();
        if let Some((c, id, _, _, _)) = row {
            let r = {
                let mut t = s.t();
                t.put_back(&c, &id, phone.now())
            };
            if !matches!(r, Ok(true)) {
                say(&win, Some(w("plenty_bin_restore_failed")));
            }
            changed(&s, phone.as_ref());
        }
        show_bin(&win, &s, phone.as_ref());
        let _ = &mut s;
    });
    on!(win, st, phone, on_bin_emptied, || {
        let mut s = take!(st);
        confirm(
            &win,
            &mut s,
            "empty_bin",
            &w("plenty_bin_empty"),
            &w("plenty_bin_empty_sure"),
            &w("plenty_bin_empty"),
            &w("cancel"),
            true,
        );
    });
    on!(win, st, phone, on_bin_use_toggled, |on| {
        let mut s = take!(st);
        if on {
            let mut t = s.t();
            t.state.shared.use_bin = true;
            let _ = t.save_state();
            drop(t);
            show_bin(&win, &s, phone.as_ref());
        } else {
            let (title, body, button, cancel) = plenty_ui::bin::turn_off();
            confirm(
                &win, &mut s, "bin_off", &title, &body, &button, &cancel, true,
            );
            win.set_bin_use(true);
        }
    });
    on!(win, st, phone, on_bin_export, || {
        let s = take!(st);
        let text = serde_json::Value::Array(
            bin_rows(&s.t())
                .iter()
                .map(|(c, id, title, kind, at)| serde_json::json!({"collection": c, "id": id, "title": title, "kind": kind, "at": at}))
                .collect(),
        )
        .to_string();
        phone.save_file(
            "plenty-calendar-bin.json",
            "application/json",
            text.into_bytes(),
            Box::new(|_| {}),
        );
    });
    on!(win, st, phone, on_file_in, |tag| {
        let mut s = take!(st);
        let tag = tag.to_string();
        if let Some(code) = tag.strip_prefix("join:") {
            start_join(&win, &mut s, phone.as_ref(), code);
            return;
        }
        screens::file_in(&win, &mut s, phone.as_ref(), &tag);
    });
}

fn wire_start(win: &CalendarWindow, st: &Rc<RefCell<Ui>>, phone: &Rc<dyn AppPhone>) {
    on!(win, st, phone, on_fo_start, || {
        let mut s = take!(st);
        {
            let mut t = s.t();
            t.state.welcomed = true;
            let _ = t.save_state();
        }
        to_views(&win, &mut s, phone.as_ref());
    });
    on!(win, st, phone, on_fo_backup, || {
        let w3 = win.as_weak();
        phone.pick_files(
            "*/*",
            Box::new(move |got| {
                if !got.is_empty() {
                    hand_in(&w3, "first:", got);
                }
            }),
        );
    });
    on!(win, st, phone, on_fo_join, || {
        let mut s = take!(st);
        settings_action(&win, &mut s, phone.as_ref(), "scan");
    });
    on!(win, st, phone, on_fo_link_pressed, || {
        phone.open_link(plenty_ui::first_open::PRIVACY_URL);
    });
    on!(win, st, phone, on_uc_yes, || {
        let mut s = take!(st);
        let Some((pkg, _)) = s.welcome.clone() else {
            return;
        };
        match phone.code_from(&pkg) {
            Ok(link) => {
                s.join_link = Some(link.clone());
                join(&win, phone.as_ref(), link, None, true);
            }
            Err(e) => {
                say(&win, Some(e));
                welcome_words(&win);
                win.set_screen(2);
            }
        }
    });
    on!(win, st, phone, on_uc_no, || {
        welcome_words(&win);
        win.set_screen(2);
    });
    on!(win, st, phone, on_join_back, || {
        let mut s = take!(st);
        let welcomed = s.t().state.welcomed;
        if welcomed {
            s.nav = Nav::default();
            s.nav.open(ids::CONNECT);
            show_settings(&win, &s, phone.as_ref());
            win.set_screen(1);
        } else {
            win.set_screen(2);
        }
    });
    on!(win, st, phone, on_join_pressed, || {
        let mut s = take!(st);
        let Some(link) = s.join_link.clone() else {
            return;
        };
        if win.get_j_button() == plenty_ui::words::word("plenty_got_it") {
            let welcomed = s.t().state.welcomed;
            if welcomed {
                s.nav = Nav::default();
                s.nav.open(ids::CONNECT);
                show_settings(&win, &s, phone.as_ref());
                win.set_screen(1);
            } else {
                {
                    let mut t = s.t();
                    t.state.welcomed = true;
                    let _ = t.save_state();
                }
                to_views(&win, &mut s, phone.as_ref());
            }
            return;
        }
        let name = win.get_j_name().trim().to_string();
        let given = if win.get_j_locked() || name.is_empty() {
            None
        } else {
            Some(name)
        };
        show_join(&win, &link, None, &plenty_ui::join::State::Joining);
        join(&win, phone.as_ref(), link, given, false);
    });
    on!(win, st, phone, on_synced, || {
        phone.run_job(jobs::SYNC, true);
    });
    on!(win, st, phone, on_tick, || {
        if let Ok(mut s) = st.try_borrow_mut() {
            if win.get_menu() == 0 && win.get_dialog() == 0 && !win.get_f_asking() {
                refresh(&win, &mut s, phone.as_ref());
            }
        }
    });
    {
        let st_get = st.clone();
        let st_put = st.clone();
        let w2 = win.as_weak();
        let phone2 = phone.clone();
        let phone3 = phone.clone();
        wire_lock(
            win,
            move || {
                st_get
                    .try_borrow()
                    .map(|s| s.t().state.lock.clone())
                    .unwrap_or_default()
            },
            move |lock, outcome| {
                let Ok(s) = st_put.try_borrow() else { return };
                {
                    let mut t = s.t();
                    t.state.lock = lock;
                    let _ = t.save_state();
                }
                if let Some(win) = w2.upgrade() {
                    if let Some(plenty_ui::lock::Outcome::On(said)) = outcome {
                        win.set_message(said.as_str().into());
                    }
                    if win.get_screen() == 1 {
                        show_settings(&win, &s, phone3.as_ref());
                    }
                }
            },
            move |then| phone2.ask_fingerprint(Box::new(move |a| then(a == 1))),
        );
    }
    {
        let w2 = win.as_weak();
        let st_life = st.clone();
        let phone2 = phone.clone();
        LIFE.with(|l| {
            *l.borrow_mut() = Some(Box::new(move |back| {
                let Some(win) = w2.upgrade() else { return };
                let now = now_ms();
                let Ok(mut s) = st_life.try_borrow_mut() else {
                    return;
                };
                if back {
                    let lock = s.t().state.lock.clone();
                    if !win.get_lock_shown() && lock.locks(now) {
                        open_lock(&win, plenty_ui::lock::Purpose::Open, &lock);
                        return;
                    }
                    if win.get_dialog() == 0 && win.get_menu() == 0 && !win.get_f_asking() {
                        refresh(&win, &mut s, phone2.as_ref());
                    }
                    drop(s);
                    opened_again(&win, &st_life, &phone2);
                } else if !win.get_lock_shown() {
                    let mut t = s.t();
                    t.state.lock.left(now);
                    let _ = t.save_state();
                }
            }));
        });
    }
    on!(win, st, phone, on_check_screenshot, || {
        let Ok(s) = st.try_borrow() else { return };
        let ask = s.t().state.shared.ask_about_screenshots();
        drop(s);
        if !ask || !phone.screenshot_tried() {
            return;
        }
        if let Ok(mut s) = st.try_borrow_mut() {
            s.ss_back = win.get_screen();
        }
        win.set_screen(9);
    });
    for allow in [true, false] {
        let w2 = win.as_weak();
        let st = st.clone();
        let phone = phone.clone();
        let answer = move || {
            let Some(win) = w2.upgrade() else { return };
            let Ok(s) = st.try_borrow() else { return };
            let hide = {
                let mut t = s.t();
                t.state.shared.answer_screenshots(allow);
                let _ = t.save_state();
                t.state.shared.hide_screens
            };
            phone.secure_screen(hide);
            win.set_screen(s.ss_back);
            if s.ss_back == 1 {
                show_settings(&win, &s, phone.as_ref());
            }
        };
        if allow {
            win.on_ss_allowed(answer);
        } else {
            win.on_ss_kept_off(answer);
        }
    }
    on!(win, st, phone, on_screen_back, || {
        let mut s = take!(st);
        go_back(&win, &mut s, phone.as_ref());
    });
}

// ---------------------------------------------------------------- the privacy round

/// What this app sent's list, in the app's files folder (never synced or sent).
const SENT_FILE: &str = "privacy-sent.json";
static SENT_DIR: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
/// Share privately and plain file names, as last set (read where files are shared).
static SHARE_SWITCHES: std::sync::Mutex<(bool, bool)> = std::sync::Mutex::new((true, true));

/// Where What this app sent's list is kept: the app's files folder (from the phone, once).
pub(crate) fn sent_dir(dir: Option<std::path::PathBuf>) {
    if let Some(d) = dir {
        let _ = SENT_DIR.set(d);
    }
}

/// Offline mode and the proxy from the settings, What this app sent's recorder, and the sharing switches: at the
/// start, when they change, and before a background job. A proxy that can't be used is refused and said.
pub(crate) fn apply_outside(shared: &plenty_ui::shared::Shared) -> Option<String> {
    if let Ok(mut s) = SHARE_SWITCHES.lock() {
        *s = (shared.share_privately, shared.plain_names);
    }
    let problem = plenty_sync::outside::set(shared.offline, &shared.proxy)
        .err()
        .map(|e| e.to_string());
    plenty_sync::outside::set_recorder(SENT_DIR.get().map(|d| {
        let p = d.join(SENT_FILE);
        Box::new(move |address: &str| {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| i64::try_from(d.as_millis()).unwrap_or(0))
                .unwrap_or(0);
            let _ = plenty_privacy::sent::record_in(&p, address, now);
        }) as Box<dyn Fn(&str) + Send + Sync>
    }));
    problem
}

/// (Share privately, plain file names), as last set.
#[allow(dead_code)]
pub(crate) fn share_switches() -> (bool, bool) {
    SHARE_SWITCHES.lock().map(|s| *s).unwrap_or((true, true))
}

/// What this app sent's Clear this list.
fn clear_sent() {
    if let Some(d) = SENT_DIR.get() {
        let _ = std::fs::remove_file(d.join(SENT_FILE));
    }
}

/// The privacy round's pieces this app turns on (Plenty Core's docs/PRIVACY-ROUND.md), Is this app genuine? and
/// What this app sent: Calendar goes online for Plenty Connect, linked calendars, holidays and Home Assistant; what it shares is its own .ics.
fn privacy_now(genuine: Option<bool>) -> plenty_ui::privacy::Privacy {
    let sent = SENT_DIR
        .get()
        .map(|d| plenty_privacy::sent::SentLog::load(&d.join(SENT_FILE)).summary())
        .unwrap_or_default()
        .into_iter()
        .map(|x| plenty_ui::privacy::SentLine {
            host: x.host,
            times: x.times,
            last: x.last,
        })
        .collect();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_millis()).unwrap_or(0))
        .unwrap_or(0);
    let offset = jiff::Timestamp::from_millisecond(now)
        .ok()
        .and_then(|t| {
            zone_name()
                .and_then(|z| jiff::tz::TimeZone::get(&z).ok())
                .map(|tz| t.to_zoned(tz))
        })
        .map(|z| i64::from(z.offset().seconds()) * 1000)
        .unwrap_or(0);
    plenty_ui::privacy::Privacy {
        pieces: plenty_ui::privacy::Pieces {
            offline: true,
            proxy: true,
            sent: true,
            share_privately: false,
            plain_names: false,
            ..Default::default()
        },
        genuine,
        sent,
        now: (now, offset),
    }
}

#[allow(non_snake_case)]
fn zone_name() -> Option<String> {
    None
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
mod tests {
    /// Every word the app asks for by name is there (Calendar's or Plenty Core's).
    #[test]
    fn every_word_asked_for_is_there() {
        let sources = [
            include_str!("lib.rs"),
            include_str!("screens.rs"),
            include_str!("othersync.rs"),
            include_str!("extras.rs"),
            include_str!("../../logic/src/pages.rs"),
        ];
        let mut missing = Vec::new();
        for s in sources {
            for call in ["w(\"", "fill(\""] {
                for (at, _) in s.match_indices(call) {
                    let before = s.get(..at).and_then(|b| b.chars().last());
                    if before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_') {
                        continue;
                    }
                    let part = s.get(at + call.len()..).unwrap_or("");
                    let key: String = part
                        .chars()
                        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                        .collect();
                    let known = plenty_ui::words::has(&key)
                        || calendar::words::has(&key)
                        || key.starts_with("app_");
                    if !key.is_empty() && !known {
                        missing.push(key);
                    }
                }
            }
        }
        missing.sort();
        missing.dedup();
        assert!(missing.is_empty(), "missing words: {missing:?}");
    }

    /// Calendar's own icons are all there.
    #[test]
    fn icons() {
        for n in [
            "cal-calendars",
            "cal-view-month",
            "cal-event-new",
            "cal-today",
            "cal-menu",
        ] {
            assert!(super::app_icon(n).is_some(), "{n}");
        }
    }
}
