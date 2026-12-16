//! Print (handover §5.10 and §12 item 5, Declan's held answer built as suggested): the view on screen as a PDF on A4
//! pages, written by Plenty Core's `plenty-pdf` (as Plenty Notes prints), handed to Android's print screen by the
//! shell. Each day of the view is a heading, its events and tasks under it in time order: the time (or "All day"),
//! the title and its place. Tasks show their box, ticked or not.

use calendar::time;
use plenty_pdf::document::{Block, Doc};

use crate::views::Occ;
use crate::w;

/// The PDF of a view: its title ("December 2026") and what happens in it.
pub fn pdf(
    title: &str,
    list: &[Occ],
    z: &jiff::tz::TimeZone,
    h24: bool,
) -> Result<Vec<u8>, String> {
    let mut blocks = Vec::new();
    let mut day = None;
    for o in list {
        let d = time::date_of(o.start, z);
        if day != Some(d) {
            day = Some(d);
            blocks.push(Block::Heading {
                level: 2,
                text: calendar::format::title(d),
            });
        }
        let when = if o.all_day {
            w("fm_all_day")
        } else {
            format!(
                "{} – {}",
                calendar::format::time_of(time::zoned(o.start, z).time(), h24),
                calendar::format::time_of(time::zoned(o.end, z).time(), h24)
            )
        };
        let mut text = format!("{when}  {}", o.title);
        if !o.line.is_empty() {
            text.push_str(" · ");
            text.push_str(&o.line);
        }
        let marker = match (o.task, o.done) {
            (true, true) => "[x]",
            (true, false) => "[ ]",
            _ => "•",
        };
        blocks.push(Block::Item {
            depth: 0,
            marker: marker.into(),
            text,
            done: o.done,
        });
    }
    if blocks.is_empty() {
        blocks.push(Block::Paragraph {
            text: w("ca_nothing_today"),
        });
    }
    let doc = Doc {
        title: title.to_string(),
        blocks,
    };
    plenty_pdf::document::write(&doc).map_err(|e| e.words().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_week_on_paper() {
        let z = time::zone("Australia/Brisbane");
        let o = Occ {
            id: 1,
            start: 1_797_204_600,
            end: 1_797_208_200,
            title: "Dentist".into(),
            colour: 0,
            calendar: 1,
            all_day: false,
            task: false,
            done: false,
            past: false,
            line: "Main St".into(),
        };
        let pdf = pdf(
            "December 2026",
            &[
                o.clone(),
                Occ {
                    task: true,
                    done: true,
                    ..o
                },
            ],
            &z,
            false,
        )
        .unwrap();
        assert!(pdf.starts_with(b"%PDF"));
        assert!(super::pdf("Empty", &[], &z, true)
            .unwrap()
            .starts_with(b"%PDF"));
    }
}
