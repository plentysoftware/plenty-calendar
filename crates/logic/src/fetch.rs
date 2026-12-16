//! Fetching a linked calendar (handover §7.2): https anywhere, or plain http only to an address on your own network
//! (the same rule as Plenty Files: `plenty_sync::net::safe_to_connect`, every address a name has must be private).
//! Every hop is checked, redirects included (at most three), and plain http is only ever sent to the one host being
//! fetched. The network itself is the shell's ([`Hop`] on the phone, a fake in tests).

use crate::w;

/// What one hop gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Got {
    /// Sent somewhere else (its `Location`, as given).
    Redirect(String),
    /// The calendar's bytes.
    Page(Vec<u8>),
}

/// One hop: the address, and the host plain http may go to (None for https only).
pub type Hop<'a> = dyn Fn(&str, Option<&str>) -> Result<Got, String> + 'a;

/// The most redirects followed.
pub const MAX_REDIRECTS: usize = 3;

/// The address with any `user:password@` taken out (for the address check only; the fetch keeps it).
pub fn without_user(url: &str) -> String {
    let Some(at) = url.find("://").map(|i| i + 3) else {
        return url.to_string();
    };
    let rest = url.get(at..).unwrap_or("");
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let auth = rest.get(..end).unwrap_or("");
    match auth.rfind('@') {
        Some(i) => format!(
            "{}{}{}",
            url.get(..at).unwrap_or(""),
            auth.get(i + 1..).unwrap_or(""),
            rest.get(end..).unwrap_or("")
        ),
        None => url.to_string(),
    }
}

/// A redirect's `Location` made whole against the address it came from (http or https only), or None.
///
/// ```
/// use calendar_logic::fetch::whole;
/// assert_eq!(whole("http://nas.lan/a/b.ics", "c.ics").as_deref(), Some("http://nas.lan/a/c.ics"));
/// assert_eq!(whole("https://x.org/a", "/b").as_deref(), Some("https://x.org/b"));
/// assert_eq!(whole("https://x.org/a", "//y.org/b").as_deref(), Some("https://y.org/b"));
/// assert_eq!(whole("https://x.org/a", "ftp://y.org/b"), None);
/// ```
pub fn whole(base: &str, location: &str) -> Option<String> {
    let loc = location.trim();
    let lower = loc.to_ascii_lowercase();
    if lower.starts_with("https://") || lower.starts_with("http://") {
        return Some(loc.to_string());
    }
    if loc.contains("://") {
        return None;
    }
    let at = base.find("://")? + 3;
    let scheme = base.get(..at)?;
    if let Some(rest) = loc.strip_prefix("//") {
        return Some(format!("{scheme}{rest}"));
    }
    let after = base.get(at..)?;
    let auth_end = after.find(['/', '?', '#']).unwrap_or(after.len());
    let root = base.get(..at + auth_end)?;
    if loc.starts_with('/') {
        return Some(format!("{root}{loc}"));
    }
    let path = after.get(auth_end..).unwrap_or("");
    let path = path.split(['?', '#']).next().unwrap_or("");
    let dir = match path.rfind('/') {
        Some(i) => path.get(..=i).unwrap_or("/"),
        None => "/",
    };
    Some(format!("{root}{dir}{loc}"))
}

fn plain(url: &str) -> bool {
    url.get(..7)
        .is_some_and(|s| s.eq_ignore_ascii_case("http://"))
}

/// Fetches a linked calendar's address (webcal:// is https), checking every hop with `safe` (on the phone:
/// `plenty_sync::net::safe_to_connect` with the phone's name lookup).
pub fn fetch_link(
    url: &str,
    hop: &Hop<'_>,
    safe: &dyn Fn(&str) -> bool,
) -> Result<Vec<u8>, String> {
    let mut at = calendar::links::clean(url);
    for _ in 0..=MAX_REDIRECTS {
        if !calendar::links::looks_like_link(&at) {
            return Err(w("cl_bad_address"));
        }
        if !safe(&without_user(&at)) {
            return Err(if plain(&at) {
                w("ca_link_plain_http")
            } else {
                w("cl_bad_address")
            });
        }
        let host = plenty_sync::http::host_of(&at);
        let allowed = plain(&at).then_some(host.as_str());
        match hop(&at, allowed)? {
            Got::Page(bytes) => return Ok(bytes),
            Got::Redirect(loc) => {
                at = whole(&at, &loc).ok_or_else(|| w("cl_bad_address"))?;
            }
        }
    }
    Err(w("ca_link_redirects"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn home_only(u: &str) -> bool {
        // https anywhere; http only to the home network (a stand-in for safe_to_connect)
        u.starts_with("https://")
            || u.starts_with("http://192.168.")
            || u.starts_with("http://nas.lan")
    }

    #[test]
    fn plain_http_only_at_home_and_every_hop_checked() {
        let asked = RefCell::new(Vec::new());
        let hop = |u: &str, host: Option<&str>| {
            asked
                .borrow_mut()
                .push((u.to_string(), host.map(str::to_string)));
            if u.ends_with("/old.ics") {
                Ok(Got::Redirect("new.ics".into()))
            } else if u.ends_with("/away") {
                Ok(Got::Redirect("http://example.com/cal.ics".into()))
            } else {
                Ok(Got::Page(b"BEGIN:VCALENDAR".to_vec()))
            }
        };
        assert!(fetch_link("http://nas.lan/old.ics", &hop, &home_only).is_ok());
        assert_eq!(
            asked.borrow()[1],
            (
                "http://nas.lan/new.ics".to_string(),
                Some("nas.lan".to_string())
            )
        );
        // plain http out on the internet: refused before anything is sent
        asked.borrow_mut().clear();
        assert_eq!(
            fetch_link("http://example.com/cal.ics", &hop, &home_only),
            Err(w("ca_link_plain_http"))
        );
        assert!(asked.borrow().is_empty());
        // a home address that sends you out over plain http: the second hop is refused
        assert!(fetch_link("http://192.168.1.5/away", &hop, &home_only).is_err());
        // webcal is https
        assert!(fetch_link("webcal://example.com/cal.ics", &hop, &home_only).is_ok());
        assert_eq!(
            without_user("http://me:pw@nas.lan/x.ics"),
            "http://nas.lan/x.ics"
        );
    }

    #[test]
    fn too_many_redirects() {
        let hop = |_: &str, _: Option<&str>| Ok(Got::Redirect("/again".into()));
        assert_eq!(
            fetch_link("https://example.com/a", &hop, &home_only),
            Err(w("ca_link_redirects"))
        );
    }
}
