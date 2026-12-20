//! Settings › Your data › Transfer between devices (Plenty Core 0.32.0's `Tapped::Move`): Calendar's file (the same
//! one Backups write, `calendar_logic::data::export`) saved where the person picks, shared, or offered once over the
//! Wi-Fi with a code to scan; and one brought in from a file or from the other device's code, as Your data's Bring in
//! does. Before 0.22.0 these five buttons did nothing in Calendar (the alignment findings, 17 Dec 2026).

use plenty_ui::words::{fill, word};
use slint::ComponentHandle;

use crate::{hand_in, local_stamp, say, show_code, AppPhone, CalendarWindow, Picked, Ui};

/// What Calendar's file is called when it leaves the phone.
fn file_name(phone: &dyn AppPhone) -> String {
    format!("plenty-calendar-{}.json", local_stamp(phone))
}

/// Calendar's whole file, as Backups write it.
fn file(st: &Ui, phone: &dyn AppPhone) -> Vec<u8> {
    calendar_logic::data::export(&st.t(), calendar_logic::data::What::default(), phone.now())
        .to_string()
        .into_bytes()
}

/// One of Transfer between devices' buttons; false when `id` isn't one.
pub(crate) fn action(win: &CalendarWindow, st: &mut Ui, phone: &dyn AppPhone, id: &str) -> bool {
    match id {
        "move_save" => {
            let name = file_name(phone);
            let w3 = win.as_weak();
            let said = fill("plenty_move_saved", &[&name]);
            phone.save_file(
                &name,
                "application/json",
                file(st, phone),
                Box::new(move |ok| {
                    let _ = slint::invoke_from_event_loop(move || {
                        if let Some(win) = w3.upgrade() {
                            say(
                                &win,
                                Some(if ok {
                                    said
                                } else {
                                    word("plenty_move_failed").to_string()
                                }),
                            );
                        }
                    });
                }),
            );
        }
        "move_share" => {
            let files = [(
                file_name(phone),
                "application/json".to_string(),
                file(st, phone),
            )];
            if let Err(e) = phone.share_files(&files) {
                say(win, Some(e));
            }
        }
        "move_nearby" => nearby(win, st, phone),
        "move_from_file" => {
            let w3 = win.as_weak();
            phone.pick_files(
                "*/*",
                Box::new(move |got| {
                    if !got.is_empty() {
                        hand_in(&w3, "move:", got);
                    }
                }),
            );
        }
        "move_scan" => scan(win, phone),
        _ => return false,
    }
    true
}

/// Send to a device nearby: the file offered once over the Wi-Fi, its code shown for the other device to scan.
fn nearby(win: &CalendarWindow, st: &mut Ui, phone: &dyn AppPhone) {
    let hint = fill("plenty_move_nearby_hint", &["Plenty Calendar"]);
    send_nearby(
        win,
        phone,
        word("plenty_move_nearby"),
        &hint,
        file(st, phone),
    );
}

/// Offers `bytes` (Calendar's file, or one calendar as .ics) once over the Wi-Fi, with its code to scan on the other
/// phone's Calendar (Transfer's Scan another device's code, or the Calendars screen's Scan a calendar's code).
pub(crate) fn send_nearby(
    win: &CalendarWindow,
    phone: &dyn AppPhone,
    title: &str,
    hint: &str,
    bytes: Vec<u8>,
) {
    let Some((host, package)) = phone.nearby() else {
        say(win, Some(word("plenty_move_no_wifi").to_string()));
        return;
    };
    match plenty_backup::lan::send(&host, &package, "Plenty Calendar", bytes) {
        Ok((offer, sender)) => {
            show_code(win, title, &offer.link(), hint);
            win.set_so_code_label(word("plenty_move_nearby_qr").into());
            let w3 = win.as_weak();
            std::thread::spawn(move || {
                let sent = sender.join().unwrap_or(false);
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(win) = w3.upgrade() {
                        if win.get_dialog() == 13 {
                            win.set_dialog(0);
                        }
                        if sent {
                            say(&win, Some(word("plenty_move_nearby_done").to_string()));
                        }
                    }
                });
            });
        }
        Err(_) => say(win, Some(word("plenty_move_no_wifi").to_string())),
    }
}

/// Scan another device's code: what it offers is fetched over the Wi-Fi and brought in as a file would be.
pub(crate) fn scan(win: &CalendarWindow, phone: &dyn AppPhone) {
    let package = phone.nearby().map(|(_, p)| p).unwrap_or_default();
    let w3 = win.as_weak();
    phone.scan_code(
        word("plenty_scan_receive_prompt"),
        Box::new(move |code| {
            let Some(code) = code else { return };
            let tell = |w3: slint::Weak<CalendarWindow>, text: String| {
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(win) = w3.upgrade() {
                        say(&win, Some(text));
                    }
                });
            };
            let Some(offer) = plenty_backup::lan::Offer::parse(&code) else {
                tell(w3, fill("plenty_move_not_understood", &["Plenty Calendar"]));
                return;
            };
            if !offer.app.is_empty()
                && offer.app.trim_end_matches(".debug") != package.trim_end_matches(".debug")
            {
                let who = if offer.name.is_empty() {
                    offer.app.clone()
                } else {
                    offer.name.clone()
                };
                tell(w3, fill("plenty_move_other_app", &[&who]));
                return;
            }
            std::thread::spawn(move || {
                let mut got = Vec::new();
                match plenty_backup::lan::receive(&offer, &mut got) {
                    Ok(()) => hand_in(
                        &w3,
                        "move:",
                        vec![Picked {
                            bytes: got,
                            name: "plenty-calendar.json".into(),
                            mime: "application/json".into(),
                        }],
                    ),
                    Err(e) => tell(w3, e.to_string()),
                }
            });
        }),
    );
}
