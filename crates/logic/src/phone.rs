//! What Calendar's logic asks of the phone. On Android the app's `android.rs` answers through Plenty Core's shell; in
//! tests, a fake answers. Everything has a harmless default.

use std::path::PathBuf;

use plenty_shell::calstore::{Op, StoreCalendar, StoreEvent};
use plenty_shell::contacts::ContactDate;

/// The phone, as Calendar's logic sees it.
pub trait Phone {
    /// Now, in ms since 1970.
    fn now(&self) -> i64;
    /// The phone's time zone (an IANA name, "Australia/Brisbane").
    fn zone(&self) -> String;
    /// The phone's clock is 24-hour (None when it isn't known).
    fn clock_24(&self) -> Option<bool> {
        None
    }
    /// Random bytes for new ids.
    fn seed(&self) -> Vec<u8> {
        self.now().to_le_bytes().to_vec()
    }
    /// The app's own folder (holding 0.20.4's `databases/`, `files/` and `shared_prefs/`), or None on a computer.
    fn app_dir(&self) -> Option<PathBuf>;
    /// Where the Rust app keeps its store (`files/rust` in the app's folder on the phone).
    fn data_dir(&self) -> Option<PathBuf> {
        self.app_dir().map(|d| d.join("files").join("rust"))
    }
    /// Draws the widgets again.
    fn widgets_changed(&self) {}
    /// Runs a background job soon (a sync after a change).
    fn run_job(&self, _job: &str, _network: bool) {}
    /// Runs a background job in `secs` seconds (Sync with another device's next round).
    fn run_later(&self, _job: &str, _secs: i64) {}
    /// Makes a calendar's reminder channel on the chosen stream ("Plays as"), vibrating or not.
    fn reminder_channel(&self, id: &str, name: &str, _stream: i64, _vibrate: bool, _colour: i32) {
        self.make_channel(id, name);
    }
    /// Takes away reminder channels starting with `prefix` that aren't in `keep`.
    fn tidy_channels(&self, _prefix: &str, _keep: &[String]) {}
    /// Sets the whole reminders plan (Plenty Core's reminders).
    fn plan_reminders(&self, _plan: &[plenty_shell::remind::Reminder]) {}
    /// Makes a notification channel (0.20.4's per-calendar reminder channels).
    fn make_channel(&self, _id: &str, _name: &str) {}
    /// Sets the icon's shortcuts.
    fn set_shortcuts(&self, _list: &[plenty_shell::shortcut::Shortcut]) {}
    /// Whether the calendar permission is given (read and write).
    fn calendar_allowed(&self) -> bool {
        false
    }
    /// Android's calendar store: every calendar.
    fn store_calendars(&self) -> Vec<StoreCalendar> {
        Vec::new()
    }
    /// One calendar's stored events.
    fn store_events(&self, _calendar: i64) -> Vec<StoreEvent> {
        Vec::new()
    }
    /// Applies changes to Android's calendar store, as `account` (Calendar's own) when it isn't empty.
    fn store_apply(&self, _ops: &[Op], _account: &str) -> Result<Vec<i64>, String> {
        Err("no calendar store here".into())
    }
    /// Asks the phone's accounts to sync.
    fn store_sync(&self) {}
    /// Contacts' birthdays and anniversaries (empty without permission).
    fn contact_dates(&self) -> Vec<ContactDate> {
        Vec::new()
    }
    /// The debug build (its own account name for Show in other apps).
    fn debug_build(&self) -> bool {
        false
    }
    /// A line in the phone's log: ids and counts only, never an event's words.
    fn log(&self, _line: &str) {}
}

/// The phone's time zone, as jiff knows it (UTC when the name isn't known).
pub fn tz(phone: &dyn Phone) -> jiff::tz::TimeZone {
    calendar::time::zone(&phone.zone())
}

/// Now, in seconds.
pub fn now_secs(phone: &dyn Phone) -> i64 {
    phone.now().div_euclid(1000)
}

/// Today, on the phone.
pub fn today(phone: &dyn Phone) -> jiff::civil::Date {
    calendar::time::date_of(now_secs(phone), &tz(phone))
}

/// The year of a moment (seconds) on the phone's clock (dates in this year are written without it).
pub fn today_year(z: &jiff::tz::TimeZone, secs: i64) -> i16 {
    calendar::time::date_of(secs, z).year()
}

/// The background jobs.
pub mod jobs {
    /// Plenty Connect's sync.
    pub const SYNC: &str = "sync";
    /// A scheduled backup.
    pub const BACKUP: &str = "backup";
    /// Sync with your other devices and the folder.
    pub const OTHER: &str = "other_sync";
    /// Drawing the widgets.
    pub const WIDGETS: &str = "widgets";
    /// Linked calendars that are due.
    pub const LINKS: &str = "links";
    /// Show in other apps (Android's copy brought up to date).
    pub const MIRROR: &str = "mirror";
}

#[cfg(test)]
pub mod fake {
    //! A phone for tests.
    use std::cell::RefCell;
    use std::path::PathBuf;

    /// A fake phone in a folder, at a fixed time.
    pub struct Fake {
        /// Its folder.
        pub dir: PathBuf,
        /// Now (ms).
        pub now: i64,
        /// The last plan of reminders.
        pub plan: RefCell<Vec<plenty_shell::remind::Reminder>>,
    }

    impl Fake {
        /// A fake phone in `dir` at Monday 14 December 2026, 9:30 am in Brisbane.
        pub fn new(dir: PathBuf) -> Fake {
            Fake {
                dir,
                now: 1_797_204_600_000,
                plan: RefCell::new(Vec::new()),
            }
        }
    }

    impl super::Phone for Fake {
        fn now(&self) -> i64 {
            self.now
        }
        fn zone(&self) -> String {
            "Australia/Brisbane".into()
        }
        fn app_dir(&self) -> Option<PathBuf> {
            Some(self.dir.clone())
        }
        fn plan_reminders(&self, plan: &[plenty_shell::remind::Reminder]) {
            *self.plan.borrow_mut() = plan.to_vec();
        }
    }
}
