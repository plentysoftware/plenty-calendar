//! On Android: the app's start, the shell's hooks (reminders and their buttons, the three widgets, the family door,
//! background jobs) and the phone's side of [`calendar_logic::phone::Phone`] and [`crate::AppPhone`], all through
//! Plenty Core's shell.

use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, OnceLock};

use calendar_logic::phone::{jobs, Phone};
use plenty_shell::phone::Phone as ShellPhone;
use plenty_sync::calendar_bridge::Zone as _;
use plenty_sync::{AppInfo, Client, SystemClock};

use crate::kept;
use crate::{CalendarWindow, Picked};

/// The most read from one file picked.
const MAX_FILE: u64 = 50 * 1024 * 1024;

/// Plenty Connect's client, made once.
static CLIENT: OnceLock<Option<Arc<Client>>> = OnceLock::new();

fn now() -> i64 {
    crate::now_ms()
}

/// The client: its details in a plenty-store in the app's own folder (`connect`), signing with the Keystore key
/// 0.20.4 made, so a joined phone stays joined (Plenty Core's takeover reads 0.20.4's join details once).
fn client(p: &ShellPhone) -> Option<Arc<Client>> {
    CLIENT
        .get_or_init(|| {
            let files = p.files()?;
            let store = Arc::new(plenty_store::Store::open(&files.join("connect")).ok()?);
            if let Some(dir) = files.parent() {
                let left = plenty_store::takeover::read_left(dir, &["plenty_connect"]);
                if let Some(old) = left.prefs.get("plenty_connect") {
                    let old: std::collections::BTreeMap<String, serde_json::Value> =
                        old.iter().map(|(k, v)| (k.clone(), v.plain())).collect();
                    let n = plenty_sync::client::take_over(store.as_ref(), &old).unwrap_or(0);
                    p.log(&format!("connect: took over {n} details"));
                }
            }
            let key = plenty_shell::android::KeystoreKey::for_phone(
                p,
                &plenty_shell::key_alias(calendar_logic::APP),
            )
            .ok()?;
            let info = AppInfo {
                app: calendar_logic::APP.into(),
                version: calendar_logic::VERSION.into(),
                group: plenty_shell::phone::group(p),
                install: plenty_shell::phone::install(p),
            };
            Some(Arc::new(Client::new(
                info,
                Arc::new(plenty_sync::http::UreqHttp::new()),
                Arc::new(key),
                store,
                Arc::new(SystemClock),
            )))
        })
        .clone()
}

/// The shell's phone, as Calendar's screens and hooks ask of it.
struct Android<'a>(&'a ShellPhone);
use Android as Hook;

/// Random bytes from the system (for new ids).
fn random(b: &mut [u8]) -> std::io::Result<()> {
    use std::io::Read;
    std::fs::File::open("/dev/urandom")?.read_exact(b)
}

impl Phone for Android<'_> {
    fn now(&self) -> i64 {
        now()
    }
    fn zone(&self) -> String {
        plenty_shell::zone::PhoneZone::new(self.0).id()
    }
    fn clock_24(&self) -> Option<bool> {
        Some(plenty_shell::phone::uses_24_hour(self.0))
    }
    fn seed(&self) -> Vec<u8> {
        let mut b = [0u8; 16];
        let _ = random(&mut b);
        b.to_vec()
    }
    fn app_dir(&self) -> Option<PathBuf> {
        self.0.files().and_then(|f| f.parent().map(PathBuf::from))
    }
    fn widgets_changed(&self) {
        // drawn by a background job, never here: drawing asks the widget hook, which reads what's kept
        let _ = plenty_shell::background::schedule(
            self.0,
            jobs::WIDGETS,
            plenty_shell::background::When::Once(0),
            false,
        );
    }
    fn run_job(&self, job: &str, network: bool) {
        let _ = plenty_shell::background::schedule(
            self.0,
            job,
            plenty_shell::background::When::Once(0),
            network,
        );
    }
    fn plan_reminders(&self, plan: &[plenty_shell::remind::Reminder]) {
        let _ = plenty_shell::remind::plan(self.0, plan);
    }
    fn make_channel(&self, id: &str, name: &str) {
        let _ = plenty_shell::notify::channel(self.0, id, name, true);
    }
    fn run_later(&self, job: &str, secs: i64) {
        let _ = plenty_shell::background::schedule(
            self.0,
            job,
            plenty_shell::background::When::Once(secs.max(0)),
            false,
        );
    }
    fn reminder_channel(&self, id: &str, name: &str, stream: i64, vibrate: bool, colour: i32) {
        let _ = plenty_shell::calnotify::reminder_channel(
            self.0,
            &plenty_shell::calnotify::ReminderChannel {
                id: id.into(),
                name: name.into(),
                stream,
                vibrate,
                colour,
            },
        );
    }
    fn tidy_channels(&self, prefix: &str, keep: &[String]) {
        let _ = plenty_shell::calnotify::tidy_channels(self.0, prefix, keep);
    }
    fn set_shortcuts(&self, list: &[plenty_shell::shortcut::Shortcut]) {
        let _ = plenty_shell::shortcut::set(self.0, list);
    }
    fn calendar_allowed(&self) -> bool {
        plenty_shell::calstore::allowed(self.0)
    }
    fn store_calendars(&self) -> Vec<plenty_shell::calstore::StoreCalendar> {
        plenty_shell::calstore::calendars(self.0)
    }
    fn store_events(&self, calendar: i64) -> Vec<plenty_shell::calstore::StoreEvent> {
        plenty_shell::calstore::events(self.0, calendar)
    }
    fn store_apply(
        &self,
        ops: &[plenty_shell::calstore::Op],
        account: &str,
    ) -> Result<Vec<i64>, String> {
        plenty_shell::calstore::apply(self.0, ops, account)
    }
    fn store_sync(&self) {
        plenty_shell::calstore::request_sync(self.0);
    }
    fn contact_dates(&self) -> Vec<plenty_shell::contacts::ContactDate> {
        plenty_shell::contacts::dates(self.0)
    }
    fn debug_build(&self) -> bool {
        plenty_shell::phone::package(self.0).is_some_and(|p| p.ends_with(".debug"))
    }
    fn log(&self, line: &str) {
        self.0.log(line);
    }
}

fn backup_into(
    p: &ShellPhone,
    tree: &str,
    bytes: &[u8],
    name: &str,
    local: &str,
    keep: usize,
) -> Result<(), String> {
    use plenty_sync::phone::folder::Folder;
    let folder = plenty_shell::files::TreeFolder::new(p, tree);
    let password = plenty_shell::secret::backup_password(p);
    plenty_backup::schedule::run(
        bytes,
        "calendar",
        name,
        local,
        password.as_deref(),
        keep,
        |n| folder.write(None, n),
        || {
            folder
                .list(None)
                .map(|l| l.into_iter().map(|f| f.name).collect())
        },
        |n| folder.remove(None, n),
    )
    .map(|_| ())
    .map_err(|e| e.to_string())
}

fn read_picked(p: &ShellPhone, address: &str) -> Option<Picked> {
    let bytes = plenty_shell::files::read(p, address).ok()?;
    if bytes.len() as u64 > MAX_FILE {
        return None;
    }
    let name = plenty_shell::files::display_name(p, address)
        .unwrap_or_else(|| plenty_shell::inbound::name_from_address(address));
    Some(Picked {
        bytes,
        mime: String::new(),
        name,
    })
}

fn write_shared(p: &ShellPhone, name: &str, bytes: &[u8]) -> Result<PathBuf, String> {
    let path = plenty_shell::files::shared_file(p, name)
        .ok_or_else(|| calendar_logic::w("plenty_move_failed"))?;
    std::fs::write(&path, bytes).map_err(|_| calendar_logic::w("plenty_move_failed"))?;
    Ok(path)
}

fn permission_of(name: &str) -> Vec<&'static str> {
    match name {
        "notifications" => vec![plenty_shell::permission::NOTIFICATIONS],
        "camera" => vec![plenty_shell::permission::CAMERA],
        "calendar" => vec![plenty_shell::calstore::READ, plenty_shell::calstore::WRITE],
        "contacts" => vec![plenty_shell::contacts::PERMISSION],
        _ => Vec::new(),
    }
}

impl crate::AppPhone for Android<'static> {
    fn join_host(
        &self,
        app: &str,
        joined: Box<dyn Fn() -> bool>,
        join: Box<dyn Fn(plenty_sync::link::JoinLink, bool) -> Result<(), String>>,
        syncs: Vec<String>,
    ) -> Option<Rc<dyn plenty_ui::join_start::Host>> {
        let host = plenty_shell::join::ShellJoin::new(
            self.0,
            app,
            move || joined(),
            move |l, now| join(l, now),
        )
        .with_syncs(syncs);
        Some(Rc::new(host))
    }
    fn genuine(&self) -> Option<bool> {
        plenty_shell::privacy_round::genuine(self.0)
    }
    fn nearby(&self) -> Option<(String, String)> {
        let host = plenty_shell::net::local_address(self.0)?.to_string();
        Some((host, plenty_shell::phone::package(self.0)?))
    }
    fn open_link(&self, url: &str) {
        let _ = plenty_shell::files::open_link(self.0, url);
    }
    fn open_system(&self, page: &str) {
        let _ = plenty_shell::files::open_system(self.0, page);
    }
    fn open_app(&self, package: &str) -> bool {
        plenty_shell::family::open_app(self.0, package).is_ok()
    }
    fn has_app(&self, package: &str) -> bool {
        plenty_shell::family::app_label(self.0, package).is_some()
    }
    fn secure_screen(&self, on: bool) {
        let _ = plenty_shell::files::secure_screen(self.0, on);
    }
    fn watch_screenshots(&self) {
        let _ = plenty_shell::files::watch_screenshots(self.0);
    }
    fn screenshot_tried(&self) -> bool {
        plenty_shell::files::screenshot_tried(self.0)
    }
    fn can_notice_screenshots(&self) -> bool {
        plenty_shell::files::can_notice_screenshots(self.0)
    }
    fn first_day(&self, country: Option<&str>) -> Option<i32> {
        plenty_shell::phone::first_day(self.0, country)
    }
    fn phone_24(&self) -> Option<bool> {
        Some(plenty_shell::phone::uses_24_hour(self.0))
    }
    fn android(&self) -> String {
        format!("API {}", plenty_shell::phone::sdk(self.0))
    }
    fn country(&self) -> String {
        plenty_shell::phone::country(self.0).unwrap_or_else(|| "AU".into())
    }
    fn copy(&self, text: &str) {
        let _ = plenty_shell::files::copy_text(self.0, "Plenty Calendar", text);
    }
    fn share_files(&self, files: &[(String, String, Vec<u8>)]) -> Result<(), String> {
        let mut paths = Vec::new();
        for (name, mime, bytes) in files {
            paths.push((write_shared(self.0, name, bytes)?, mime.clone()));
        }
        plenty_shell::files::share_files(self.0, &paths, "Plenty Calendar")
    }
    fn save_file(
        &self,
        name: &str,
        mime: &str,
        bytes: Vec<u8>,
        then: Box<dyn FnOnce(bool) + Send>,
    ) {
        let p = self.0;
        let pick = plenty_shell::files::Pick::Create(mime.into(), name.into());
        let _ = plenty_shell::files::pick(p, &pick, move |got| {
            then(
                got.is_some_and(|address| plenty_shell::files::write(p, &address, &bytes).is_ok()),
            );
        });
    }
    fn pick_files(&self, mime: &str, then: Box<dyn FnOnce(Vec<Picked>) + Send>) {
        let p = self.0;
        let _ = plenty_shell::files::pick(
            p,
            &plenty_shell::files::Pick::OpenMany(mime.into()),
            move |got| {
                let list = plenty_shell::files::many(got.as_deref());
                then(
                    list.iter()
                        .filter_map(|a| read_picked(p, a))
                        .take(50)
                        .collect(),
                );
            },
        );
    }
    fn read_file(&self, address: &str) -> Option<Picked> {
        read_picked(self.0, address)
    }
    fn pick_folder(&self, then: crate::GotText) {
        let _ = plenty_shell::files::pick(self.0, &plenty_shell::files::Pick::Folder, then);
    }
    fn scan_code(&self, prompt: &str, then: crate::GotText) {
        let _ = plenty_shell::files::pick(
            self.0,
            &plenty_shell::files::Pick::Code(prompt.into()),
            then,
        );
    }
    fn ask_fingerprint(&self, then: Box<dyn FnOnce(i32) + Send>) {
        let title = plenty_ui::words::word("plenty_core_lock_fingerprint").to_string();
        let cancel = plenty_ui::words::word("cancel").to_string();
        let _ = plenty_shell::biometric::ask(self.0, &title, &cancel, move |a| {
            then(match a {
                plenty_shell::biometric::Answer::Yes => 1,
                plenty_shell::biometric::Answer::No => 0,
                plenty_shell::biometric::Answer::NotHere => -1,
            });
        });
    }
    fn ask(&self, permission: &str) {
        let list = permission_of(permission);
        if !list.is_empty() {
            let _ = plenty_shell::permission::ask(self.0, &list);
        }
    }
    fn allowed(&self, permission: &str) -> bool {
        let list = permission_of(permission);
        !list.is_empty()
            && list
                .iter()
                .all(|p| plenty_shell::permission::has(self.0, p))
    }
    fn add_widget(&self, provider: &str) -> bool {
        plenty_shell::widget::can_pin(self.0) && plenty_shell::widget::request_pin(self.0, provider)
    }
    fn new_opening(&self) -> Option<Option<String>> {
        plenty_shell::widget::took_new_intent(self.0).then(|| opened_place(self.0))
    }
    fn has_backup_password(&self) -> bool {
        plenty_shell::secret::has_backup_password(self.0)
    }
    fn set_backup_password(&self, password: Option<&str>) -> Result<(), String> {
        plenty_shell::secret::set_backup_password(self.0, password)
    }
    fn backup_into(
        &self,
        tree: &str,
        bytes: &[u8],
        name: &str,
        local: &str,
        keep: usize,
    ) -> Result<(), String> {
        backup_into(self.0, tree, bytes, name, local, keep)
    }
    fn device_name(&self) -> String {
        plenty_shell::phone::device_name(self.0)
    }
    fn client(&self) -> Option<Arc<Client>> {
        client(self.0)
    }
    fn joined_here(&self) -> Option<(String, plenty_sync::family::Status)> {
        plenty_shell::family::joined_here(self.0)
    }
    fn code_from(&self, package: &str) -> Result<plenty_sync::link::JoinLink, String> {
        let answer = plenty_shell::family::ask(self.0, package, "code", None, None);
        plenty_sync::family::code_from(answer.as_ref())
    }
    fn app_label(&self, package: &str) -> Option<String> {
        plenty_shell::family::app_label(self.0, package)
    }
    fn fetch(&self, url: &str) -> Result<Vec<u8>, String> {
        fetch_link(url)
    }
    fn print_pdf(&self, name: &str, bytes: &[u8]) -> Result<(), String> {
        if !plenty_shell::print::available(self.0) {
            return Err(calendar_logic::w("ca_print_nothing"));
        }
        let path = write_shared(self.0, "plenty-calendar.pdf", bytes)?;
        plenty_shell::print::print(self.0, &path, name)
    }
    fn cancel_note(&self, note: i32) {
        let _ = plenty_shell::notify::cancel(self.0, note);
    }
    fn done_setting_up(&self) {
        plenty_shell::widget::done_setting_up(self.0);
    }
    fn share_text(&self, title: &str, words: &str) {
        let _ = plenty_shell::files::share_text(self.0, title, words);
    }
    fn widget_provider(&self, widget: i32) -> String {
        plenty_shell::widget::provider_of(self.0, widget).unwrap_or_default()
    }
    fn sync_keep(&self) -> Option<Arc<plenty_sync::phone::keep::Keep>> {
        sync_keep(self.0)
    }
    fn other_sync(
        &self,
        listen_ms: i64,
        manual: bool,
        then: Box<dyn FnOnce(plenty_sync::phone::runner::Ran) + Send>,
    ) {
        let p = self.0;
        std::thread::spawn(move || then(other_sync_here(p, listen_ms, manual)));
    }
    fn pair(
        &self,
        scanned: Option<String>,
        show: Box<dyn Fn(String) + Send + Sync>,
        check: Box<dyn Fn(String, String) -> bool + Send + Sync>,
        stop: Arc<AtomicBool>,
        then: Box<dyn FnOnce(Result<String, plenty_sync::phone::runner::PairProblem>) + Send>,
    ) {
        use plenty_sync::phone::runner::{pair_scan, pair_show, PairProblem};
        let p = self.0;
        std::thread::spawn(move || {
            let (Some(keep), Ok(wifi)) = (sync_keep(p), plenty_shell::nearby::Wifi::new(p)) else {
                then(Err(PairProblem::NoWifi));
                return;
            };
            let name = plenty_shell::phone::device_name(p);
            let ask = |n: &str, c: &str| check(n.to_string(), c.to_string());
            let r = match scanned {
                Some(text) => pair_scan(
                    &keep,
                    calendar_logic::devices::APP,
                    &name,
                    &wifi,
                    &text,
                    &ask,
                    &now,
                ),
                None => pair_show(
                    &keep,
                    calendar_logic::devices::APP,
                    &name,
                    &wifi,
                    &|l| show(l.to_string()),
                    &ask,
                    &stop,
                    &now,
                ),
            };
            then(r);
        });
    }
    fn pair_offers(
        &self,
        mine: Vec<String>,
        then: Box<dyn FnOnce(Vec<plenty_sync::family::PairOffer>) + Send>,
    ) {
        let p = self.0;
        std::thread::spawn(move || then(plenty_shell::family::pair_offers(p, &mine)));
    }
    fn pair_used_by(&self, id: String, then: Box<dyn FnOnce(Vec<String>) + Send>) {
        let p = self.0;
        std::thread::spawn(move || then(plenty_shell::family::pair_used_by(p, &id)));
    }
    fn unpair_everywhere(&self, id: String) {
        let p = self.0;
        std::thread::spawn(move || plenty_shell::family::unpair_everywhere(p, &id));
    }
    fn stop_folder(&self) {
        if let Some(keep) = sync_keep(self.0) {
            let tree = keep.status().folder;
            let folder = tree
                .as_deref()
                .map(|t| plenty_shell::files::TreeFolder::new(self.0, t));
            plenty_sync::phone::runner::stop_folder(
                &keep,
                calendar_logic::devices::APP,
                folder
                    .as_ref()
                    .map(|f| f as &dyn plenty_sync::phone::folder::Folder),
            );
        }
    }
}

/// Other ways to sync's place (0.20.4's `<no-backup>/plenty_sync`), made once, 0.20.4's status taken over.
fn sync_keep(p: &ShellPhone) -> Option<Arc<plenty_sync::phone::keep::Keep>> {
    static KEEP: OnceLock<Arc<plenty_sync::phone::keep::Keep>> = OnceLock::new();
    if let Some(k) = KEEP.get() {
        return Some(k.clone());
    }
    let dir = p.no_backup()?.join("plenty_sync");
    let sealer = plenty_shell::secret::KeystoreSealer::sync(p).ok()?;
    let keep = plenty_sync::phone::keep::Keep::new(dir, Box::new(sealer));
    if !keep.has_status() {
        let xml = p
            .files()
            .and_then(|f| {
                f.parent()
                    .map(|d| d.join("shared_prefs/plenty_connect_othersync.xml"))
            })
            .and_then(|f| std::fs::read_to_string(f).ok());
        let prefs: serde_json::Map<String, serde_json::Value> = xml
            .and_then(|x| plenty_store::takeover::read_prefs(&x).ok())
            .map(|m| m.iter().map(|(k, v)| (k.clone(), v.plain())).collect())
            .unwrap_or_default();
        keep.take_over(&prefs);
    }
    Some(KEEP.get_or_init(|| Arc::new(keep)).clone())
}

/// One sync with your other devices and the folder, here and now.
fn other_sync_here(
    p: &ShellPhone,
    listen_ms: i64,
    manual: bool,
) -> plenty_sync::phone::runner::Ran {
    let (Some(keep), Ok(wifi)) = (sync_keep(p), plenty_shell::nearby::Wifi::new(p)) else {
        return plenty_sync::phone::runner::Ran::default();
    };
    let phone = Hook(p);
    let k = kept::kept(&phone);
    let open = |tree: &str| -> Option<Box<dyn plenty_sync::phone::folder::Folder + '_>> {
        Some(Box::new(plenty_shell::files::TreeFolder::new(p, tree)))
    };
    let password = || plenty_shell::secret::backup_password(p);
    let name = plenty_shell::phone::device_name(p);
    let joined = client(p).is_some_and(|c| c.is_joined());
    let ran = calendar_logic::devices::run(
        &phone, &k, &keep, &wifi, &open, &password, &name, joined, listen_ms, manual,
    );
    if ran.changed > 0 {
        plan(p);
        kept::refresh_ui();
    }
    ran
}

/// A linked calendar's address fetched: https anywhere, plain http only to an address on your own network (the
/// same rule as Plenty Files), every hop checked, 10 MB at most.
fn fetch_link(url: &str) -> Result<Vec<u8>, String> {
    use plenty_sync::http::{fetch_hop, FetchLimits, Hop};
    let limits = FetchLimits {
        connect: std::time::Duration::from_secs(10),
        total: std::time::Duration::from_secs(60),
        max_bytes: calendar::links::MAX_BYTES as u64,
    };
    let hop = |at: &str, plain: Option<&str>| -> Result<calendar_logic::fetch::Got, String> {
        match fetch_hop(at, limits, &[("User-Agent", "Plenty Calendar")], plain) {
            Ok(Hop::Redirect(l)) => Ok(calendar_logic::fetch::Got::Redirect(l)),
            Ok(Hop::Page { body, .. }) => Ok(calendar_logic::fetch::Got::Page(body)),
            Err(e) => Err(e.to_string()),
        }
    };
    let safe = |u: &str| plenty_sync::net::safe_to_connect(u, &plenty_sync::net::system_resolve);
    calendar_logic::fetch::fetch_link(url, &hop, &safe)
}

/// Every linked calendar that's due (or all, with `all`), fetched and its events replaced.
fn refresh_links(p: &ShellPhone, all: bool) {
    let phone = Hook(p);
    let k = kept::kept(&phone);
    let due: Vec<calendar::links::Link> = kept::lock(&k)
        .state
        .links
        .iter()
        .filter(|l| all || l.due(now()))
        .cloned()
        .collect();
    for l in due {
        match fetch_link(&l.url) {
            Ok(bytes) => {
                let mut t = kept::lock(&k);
                let _ = calendar_logic::data::link_refreshed(&mut t, &phone, &l.id, &bytes);
            }
            Err(e) => {
                let mut t = kept::lock(&k);
                if let Some(x) = t.state.links.iter_mut().find(|x| x.id == l.id) {
                    x.problem = Some(e);
                    x.fetched = now();
                }
                let _ = t.save_state();
            }
        }
    }
    let _ = plenty_shell::widget::refresh_all(p);
    kept::refresh_ui();
}

fn plan(p: &ShellPhone) {
    let phone = Hook(p);
    let k = kept::kept(&phone);
    let t = kept::lock(&k);
    let accounts = calendar_logic::accounts::account_events(&t, &phone);
    let list = calendar_logic::remind::plan(&t, &phone, &accounts);
    drop(t);
    let _ = plenty_shell::remind::plan(p, &list);
}

/// Calendar's background jobs: a sync, a backup when one is due, linked calendars, Show in other apps, the widgets.
fn background_hook(job: &str, p: &ShellPhone) -> bool {
    // offline mode, the proxy and What this app sent hold for a job run without the app open too
    plenty_shell::privacy_round::start(p.files(), crate::privacy_pieces());
    let _ = plenty_shell::privacy_round::apply(&kept::lock(&kept::kept(&Hook(p))).state.shared);
    let phone = Hook(p);
    let k = kept::kept(&phone);
    if job == jobs::WIDGETS {
        let _ = plenty_shell::widget::refresh_all(p);
        return true;
    }
    if job == jobs::LINKS {
        refresh_links(p, true);
        return true;
    }
    if job == calendar_logic::devices::JOB {
        other_sync_here(p, plenty_sync::phone::runner::BACKGROUND_MS, false);
        if let Some(keep) = sync_keep(p) {
            let minutes = kept::lock(&k).state.own.sync_minutes;
            calendar_logic::devices::schedule(&phone, &keep, minutes);
        }
        return true;
    }
    if job == jobs::MIRROR {
        let t = kept::lock(&k);
        let _ = calendar_logic::accounts::mirror(&t, &phone);
        return true;
    }
    if job.starts_with(jobs::SYNC) {
        let c = client(p);
        let joined = c.as_ref().is_some_and(|c| c.is_joined());
        if let Some(c) = c.filter(|c| c.is_joined()) {
            kept::sync(&phone, &c, &k);
        }
        refresh_links(p, false);
        if sync_keep(p).is_some_and(|keep| keep.is_set_up(now())) {
            other_sync_here(p, plenty_sync::phone::runner::QUICK_MS, false);
        }
        if kept::lock(&k).state.own.mirror_on {
            let t = kept::lock(&k);
            let _ = calendar_logic::accounts::mirror(&t, &phone);
        }
        let due = calendar_logic::pages::due(&kept::lock(&k), joined, now());
        if due {
            let _ = crate::back_up(
                &phone,
                client(p),
                &|t, b, n, l, keep| backup_into(p, t, b, n, l, keep),
                &k,
            );
        }
        kept::refresh_ui();
    } else if job.starts_with(jobs::BACKUP) {
        let joined = client(p).is_some_and(|c| c.is_joined());
        if calendar_logic::pages::due(&kept::lock(&k), joined, now()) {
            let _ = crate::back_up(
                &phone,
                client(p),
                &|t, b, n, l, keep| backup_into(p, t, b, n, l, keep),
                &k,
            );
        }
    }
    true
}

/// Snooze or Mark as done on a reminder, without opening the app.
fn notification_hook(action: &str, note: i32, p: &ShellPhone) {
    let phone = Hook(p);
    let k = kept::kept(&phone);
    let mut parts = action.split(':');
    let verb = parts.next().unwrap_or("");
    let id: i64 = parts.next().and_then(|x| x.parse().ok()).unwrap_or(0);
    let start: i64 = parts.next().and_then(|x| x.parse().ok()).unwrap_or(0);
    {
        let mut t = kept::lock(&k);
        match verb {
            "snooze" => {
                let minutes = if t.state.settings.on("use_same_snooze") {
                    t.state.settings.int("snooze_delay")
                } else {
                    10
                };
                calendar_logic::remind::snooze(&mut t, &phone, id, start, minutes);
            }
            "done" => {
                let _ = t.tick(id, start, true, now());
            }
            _ => {}
        }
    }
    let _ = plenty_shell::notify::cancel(p, note);
    plan(p);
    let _ = plenty_shell::widget::refresh_all(p);
    kept::refresh_ui();
}

/// A reminder came (or the phone restarted): noted, and the next ones planned.
fn reminder_hook(event: &plenty_shell::remind::Event, p: &ShellPhone) {
    let phone = Hook(p);
    let k = kept::kept(&phone);
    if let plenty_shell::remind::Event::Shown { id, .. }
    | plenty_shell::remind::Event::Late { id, .. } = event
    {
        let mut t = kept::lock(&k);
        calendar_logic::remind::shown(&mut t, &phone, id);
        // Keep ringing: the sound repeats until the reminder is dismissed (0.20.4's insistent notification)
        if t.state.settings.on("loop_reminders") {
            if let Some((event, start)) = calendar_logic::remind::parse_id(id) {
                let _ = plenty_shell::calnotify::insist(
                    p,
                    calendar_logic::remind::note_for(event, start),
                );
            }
        }
    }
    plan(p);
}

/// The three widgets.
fn widget_hook(
    widget: i32,
    _tap: Option<&str>,
    p: &ShellPhone,
) -> Option<plenty_shell::widget::WidgetView> {
    let phone = Hook(p);
    let k = kept::kept(&phone);
    let provider = plenty_shell::widget::provider_of(p, widget).unwrap_or_default();
    let t = kept::lock(&k);
    let accounts = calendar_logic::accounts::account_events(&t, &phone);
    Some(calendar_logic::widgets::view(
        &t, &phone, &provider, widget, &accounts,
    ))
}

/// Calendar's family door: other Plenty apps here ask whether it's joined, ask it to sync, for a join code, to join
/// or leave.
struct CalendarDoor<'a>(&'a ShellPhone);

impl plenty_sync::family::Door for CalendarDoor<'_> {
    fn status(&self) -> plenty_sync::family::Status {
        let c = client(self.0);
        let k = kept::kept(&Hook(self.0));
        let t = kept::lock(&k);
        plenty_sync::family::Status {
            joined: c.as_ref().is_some_and(|c| c.is_joined()),
            server: c.as_ref().and_then(|c| c.server_id()),
            house: c.as_ref().and_then(|c| c.server_name()),
            person: c.as_ref().and_then(|c| c.person_name()),
            device: c.as_ref().and_then(|c| c.device_name()),
            last_sync: t.state.own.last_sync,
            problem: t.state.own.last_problem.clone(),
            can: Vec::new(),
            group: plenty_shell::phone::group(self.0),
        }
    }
    fn can_sync_now(&self) -> bool {
        true
    }
    fn sync(&self, resync: bool) {
        if resync {
            let k = kept::kept(&Hook(self.0));
            let mut t = kept::lock(&k);
            t.state.own.sent.clear();
            let _ = t.save_state();
        }
        Hook(self.0).run_job(jobs::SYNC, true);
    }
    fn code(&self, app: &str) -> Result<Option<String>, String> {
        let c = client(self.0).ok_or_else(|| "not joined".to_string())?;
        let codes = c.join_codes(&[app]).map_err(|e| e.message)?;
        Ok(codes.into_iter().find(|(a, _)| a == app).map(|(_, l)| l))
    }
    fn join(
        &self,
        link: &plenty_sync::link::JoinLink,
        device: &str,
        interval: Option<i32>,
    ) -> Result<(), String> {
        let c = client(self.0).ok_or_else(|| "no client".to_string())?;
        let name = if device.is_empty() {
            plenty_shell::phone::device_name(self.0)
        } else {
            device.to_string()
        };
        c.join(link, &name, None).map_err(|e| e.message)?;
        if let Some(m) = interval {
            self.interval(m);
        }
        Hook(self.0).run_job(jobs::SYNC, true);
        Ok(())
    }
    fn leave(&self) {
        if let Some(c) = client(self.0) {
            let _ = c.leave(false);
        }
        let phone = Hook(self.0);
        let k = kept::kept(&phone);
        let mut t = kept::lock(&k);
        calendar_logic::connect::forget(&mut t, &phone);
        kept::refresh_ui();
    }
    fn pairings(&self) -> Vec<plenty_sync::family::Pairing> {
        sync_keep(self.0)
            .map(|k| plenty_sync::phone::runner::pairings(&k, now()))
            .unwrap_or_default()
    }
    fn unpair(&self, id: &str) -> bool {
        sync_keep(self.0)
            .and_then(|k| k.remove_pair(id, true, now()))
            .is_some()
    }
    fn interval(&self, minutes: i32) {
        let k = kept::kept(&Hook(self.0));
        let mut t = kept::lock(&k);
        t.state.own.sync_minutes = i64::from(minutes);
        let _ = t.save_state();
        let _ = plenty_shell::background::schedule(
            self.0,
            "sync_every",
            plenty_shell::background::When::Every(i64::from(minutes).max(15)),
            true,
        );
    }
}

/// Where the screen's intent asks the app to open (`crate::open_at`'s places, a join link, Settings, a file), or None.
fn opened_place(phone: &ShellPhone) -> Option<String> {
    plenty_shell::widget::opened_at(
        phone,
        &[
            "shortcut_new_event",
            "shortcut_new_task",
            "day_code",
            "event_id",
        ],
    )
    .or_else(|| {
        plenty_shell::widget::opened_link(phone, "plentyconnect")
            .map(|l| format!("{}{l}", crate::JOIN_PLACE))
    })
    .or_else(|| {
        (plenty_shell::widget::opened_action(phone).as_deref()
            == Some(plenty_shell::widget::SETTINGS_ACTION))
        .then(|| crate::SETTINGS_PLACE.to_string())
    })
    .or_else(|| {
        let action = plenty_shell::widget::opened_action(phone).unwrap_or_default();
        if action == "android.intent.action.INSERT" || action == "android.intent.action.EDIT" {
            let title = plenty_shell::widget::opened_text(phone).unwrap_or_default();
            return Some(format!("insert:title={}", title.replace('&', " ")));
        }
        None
    })
    .or_else(|| {
        plenty_shell::inbound::handed(phone)
            .into_iter()
            .find(|h| h.mime.contains("calendar") || h.name.to_ascii_lowercase().ends_with(".ics"))
            .map(|h| format!("{}{}", crate::FILE_PLACE, h.address))
    })
}

fn door_hook(p: &ShellPhone) -> Option<Box<dyn plenty_sync::family::Door + '_>> {
    Some(Box::new(CalendarDoor(p)))
}

// The name android-activity's NativeActivity looks for (reviewed: it only starts the app).
#[allow(unsafe_code)]
#[no_mangle]
fn android_main(app: slint::android::AndroidApp) {
    let app2 = app.clone();
    let listened = slint::android::init_with_event_listener(app, |e| {
        use slint::android::android_activity::{MainEvent, PollEvent};
        match e {
            PollEvent::Main(MainEvent::Stop) => crate::lifecycle(false),
            PollEvent::Main(MainEvent::Start) | PollEvent::Main(MainEvent::Resume { .. }) => {
                crate::lifecycle(true)
            }
            _ => {}
        }
    });
    if listened.is_err() {
        return;
    }
    let Ok(phone) = ShellPhone::kept(&app2) else {
        return;
    };
    plenty_shell::privacy_round::start(phone.files(), crate::privacy_pieces());
    let opened = opened_place(phone);
    if let Ok(w) = CalendarWindow::new() {
        crate::run(&w, Rc::new(Android(phone)), opened);
        let _ = slint::ComponentHandle::run(&w);
    }
}

plenty_shell::app_hooks! {
    background: background_hook,
    door: door_hook,
    notification: notification_hook,
    widget: widget_hook,
    reminder: reminder_hook,
}
