//! What's kept, once for the whole process: the screens, the reminders and their buttons, the widgets, files handed
//! in and the background jobs all share one copy behind a lock, so a change in one is never lost to another. A hook
//! that changes something asks the open screen (if any) to show it again.

use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

use calendar_logic::connect::{self, Server};
use calendar_logic::keep::Kept;
use calendar_logic::phone::Phone;
use plenty_sync::Client;
use serde_json::{json, Value};

static KEPT: OnceLock<Arc<Mutex<Kept>>> = OnceLock::new();

/// The process's copy of what's kept (`files/rust`, beside 0.20.4's files, which stay untouched), opened and taken
/// over from 0.20.4 the first time.
pub fn kept(phone: &dyn Phone) -> Arc<Mutex<Kept>> {
    KEPT.get_or_init(|| {
        let dir = phone.data_dir().unwrap_or_else(|| {
            std::env::temp_dir()
                .join("plenty-calendar-computer")
                .join("files")
                .join("rust")
        });
        let mut k = match Kept::open_in(&dir) {
            Ok(k) => k,
            Err(_) => match Kept::open_in(&dir.with_extension("spare")) {
                Ok(k) => k,
                Err(_) => {
                    phone.log("kept: nothing could be opened");
                    std::process::abort();
                }
            },
        };
        if let Err(p) = calendar_logic::takeover::take_over(&mut k, phone) {
            phone.log(&format!("takeover: stopped ({} words)", p.0.len()));
        }
        Arc::new(Mutex::new(k))
    })
    .clone()
}

/// Locks it (a lock poisoned by a crash elsewhere is still used: what's in it is whole).
pub fn lock(k: &Mutex<Kept>) -> MutexGuard<'_, Kept> {
    k.lock().unwrap_or_else(|e| e.into_inner())
}

thread_local! {
    static HOOKED: RefCell<Option<Box<dyn Fn()>>> = const { RefCell::new(None) };
}

/// The open screen's way of showing what a hook changed (set by `run`).
pub fn on_hooked(f: Box<dyn Fn()>) {
    HOOKED.with(|h| *h.borrow_mut() = Some(f));
}

/// Something changed away from the screen: show it again, if the app is open.
pub fn refresh_ui() {
    let _ = slint::invoke_from_event_loop(|| {
        HOOKED.with(|h| {
            if let Ok(h) = h.try_borrow() {
                if let Some(f) = h.as_ref() {
                    f();
                }
            }
        });
    });
}

/// A phone for work away from the screen that needs only the time (leaving the server).
pub struct Quiet {
    /// The phone's zone.
    pub zone: String,
    /// Now (ms).
    pub now: i64,
}

impl Phone for Quiet {
    fn now(&self) -> i64 {
        self.now
    }
    fn zone(&self) -> String {
        self.zone.clone()
    }
    fn app_dir(&self) -> Option<PathBuf> {
        None
    }
}

/// plenty-sync's client as a round's server.
pub struct ClientServer<'a>(pub &'a Client);

fn said(e: plenty_sync::error::SyncError) -> String {
    if e.code.is_empty() {
        e.message
    } else {
        format!("{}: {}", e.code, e.message)
    }
}

impl Server for ClientServer<'_> {
    fn call(&self, method: &str, path: &str, body: Option<&Value>) -> Result<Value, String> {
        self.0.call(method, path, body).map_err(said)
    }
    fn hello(&self) -> Option<Value> {
        self.0.hello().ok()
    }
    fn person(&self) -> Option<String> {
        self.0.person_id()
    }
    fn device(&self) -> Option<String> {
        self.0.prefix()
    }
    fn people(&self) -> Vec<(String, String)> {
        self.0.people()
    }
}

/// Calendar's settings as the settings copy on Plenty Connect sees them.
struct SettingsCopy(Arc<Mutex<Kept>>);

impl plenty_sync::settings_copy::SettingsFile for SettingsCopy {
    fn settings_json(&self) -> Value {
        let t = lock(&self.0);
        json!({
            "plenty_settings": 1,
            "app": calendar_logic::APP_ID,
            "Prefs": Value::Object(t.state.shared.to_prefs()),
            "calendar": Value::Object(t.state.settings.shareable()),
        })
    }
    fn take_copy(&self, settings: &Value) {
        let mut t = lock(&self.0);
        if let Some(p) = settings.get("Prefs").and_then(Value::as_object) {
            for (key, val) in p {
                if key == "plenty_secure_screen" || key == "plenty_screenshots_asked" {
                    continue;
                }
                let value = match val {
                    Value::Bool(b) => plenty_ui::settings::Value::Bool(*b),
                    Value::Number(x) => plenty_ui::settings::Value::Int(x.as_i64().unwrap_or(0)),
                    Value::String(s) => plenty_ui::settings::Value::Text(s.clone()),
                    _ => continue,
                };
                t.state.shared.set(key, &value);
            }
        }
        if let Some(c) = settings.get("calendar").and_then(Value::as_object) {
            t.state.settings.take_in(c);
        }
        let _ = t.save_state();
    }
}

/// One whole sync with Plenty Connect: the round, the settings copy, then the widgets and the reminders. Returns
/// the problem in words, if any.
pub fn sync(phone: &dyn Phone, client: &Client, k: &Arc<Mutex<Kept>>) -> Option<String> {
    if !client.is_joined() {
        return None;
    }
    let server = ClientServer(client);
    let result = {
        let mut t = lock(k);
        connect::round(&mut t, phone, &server)
    };
    if result.is_ok() && lock(k).state.own.send_settings {
        let copy = SettingsCopy(k.clone());
        let _ = client.settings_copy(&copy);
    }
    let mut t = lock(k);
    let problem = result.unwrap_or_else(Some);
    t.state.own.last_problem = problem.clone();
    let _ = t.save_state();
    let accounts = calendar_logic::accounts::account_events(&t, phone);
    let plan = calendar_logic::remind::plan(&t, phone, &accounts);
    drop(t);
    phone.plan_reminders(&plan);
    phone.widgets_changed();
    problem
}
