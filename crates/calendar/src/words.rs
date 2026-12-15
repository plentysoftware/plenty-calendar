//! Calendar's words: `words/en.json` (0.20.4's strings exactly, by their names, made by `tools/words.py`),
//! `words/changed.json` (the ones the design handover rewords on purpose, each replacing 0.20.4's under its name) and
//! `words/new.json` (the rewrite's new words, never replacing one of 0.20.4's). Every word the engine gives a person
//! comes from here.

use std::collections::HashMap;
use std::sync::OnceLock;

fn read(text: &str) -> HashMap<String, String> {
    serde_json::from_str::<serde_json::Value>(text)
        .ok()
        .and_then(|v| v.get("words").and_then(|w| w.as_object()).cloned())
        .map(|o| {
            o.into_iter()
                .filter_map(|(k, v)| v.as_str().map(|s| (k, s.to_string())))
                .collect()
        })
        .unwrap_or_default()
}

fn table() -> &'static HashMap<String, String> {
    static T: OnceLock<HashMap<String, String>> = OnceLock::new();
    T.get_or_init(|| {
        let mut t = read(include_str!("../words/en.json"));
        t.extend(read(include_str!("../words/changed.json")));
        for (k, v) in read(include_str!("../words/new.json")) {
            t.entry(k).or_insert(v);
        }
        t
    })
}

/// Whether there's a word for `key`.
pub fn has(key: &str) -> bool {
    table().contains_key(key)
}

/// A word by its key. A missing key gives the key itself (a mistake a test catches, never a crash).
pub fn w(key: &str) -> String {
    table().get(key).cloned().unwrap_or_else(|| key.to_string())
}

/// A word with its blanks filled: `%s`, `%d`, `%1$s`, `%2$d` … in order.
pub fn fill(key: &str, args: &[&str]) -> String {
    fill_text(&w(key), args)
}

/// Fills the blanks of some text.
pub fn fill_text(text: &str, args: &[&str]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut next = 0usize;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        let mut spec = String::new();
        while let Some(&d) = chars.peek() {
            if d.is_ascii_digit() || d == '$' {
                spec.push(d);
                chars.next();
            } else {
                break;
            }
        }
        match chars.next() {
            Some('s') | Some('d') => {
                let index = spec
                    .strip_suffix('$')
                    .and_then(|n| n.parse::<usize>().ok())
                    .map(|n| n.saturating_sub(1))
                    .unwrap_or_else(|| {
                        let i = next;
                        next += 1;
                        i
                    });
                out.push_str(args.get(index).copied().unwrap_or(""));
            }
            Some('%') => out.push('%'),
            Some(o) => {
                out.push('%');
                out.push_str(&spec);
                out.push(o);
            }
            None => out.push('%'),
        }
    }
    out
}

/// A counted word: `key#one` for 1, else `key#other`, with the number filled in.
pub fn count(key: &str, n: i64) -> String {
    let k = if n == 1 {
        format!("{key}#one")
    } else {
        format!("{key}#other")
    };
    fill(&k, &[&n.to_string()])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fills() {
        assert_eq!(fill_text("%1$s · %2$s", &["a", "b"]), "a · b");
        assert_eq!(fill_text("%d events, %s", &["3", "x"]), "3 events, x");
        assert_eq!(fill_text("100%%", &[]), "100%");
        assert_eq!(count("cl_count", 1), "1 link");
        assert_eq!(count("cl_count", 3), "3 links");
    }

    #[test]
    fn every_word_the_engine_uses_is_there() {
        for k in crate::status::KEYS
            .iter()
            .chain(crate::format::KEYS.iter())
            .chain(crate::shifts::KEYS.iter())
            .chain(crate::settings::KEYS.iter())
        {
            assert!(has(k), "missing word {k}");
        }
    }
}
