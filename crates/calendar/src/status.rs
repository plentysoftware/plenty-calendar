//! Where a calendar is kept, in a few words, the same everywhere it's listed (0.20.4's `CalendarStatus`), the line
//! under each calendar's name on the Calendars screen ("Plenty Connect · Synced 20 minutes ago", "Local · Not
//! synced"), and the six groups the Calendars screen lists them in: Plenty Connect, shared, linked, Home Assistant,
//! phone accounts, local.

use crate::household::Household;
use crate::model::Calendar;
use crate::words::{fill, w};

/// Every word key used here.
pub const KEYS: [&str; 37] = [
    "cs_group_account",
    "cs_group_shared",
    "cs_group_linked",
    "cs_group_ha",
    "cs_group_local",
    "cs_group_linked_note",
    "cs_group_local_note",
    "cs_status_account",
    "cs_status_ha_edit",
    "cs_status_ha_view",
    "cs_status_link_phone",
    "cs_status_link_server",
    "cs_status_other_phone",
    "cs_status_theirs_edit",
    "cs_status_theirs_view",
    "cs_status_phone_only",
    "cs_status_not_connected",
    "cs_status_not_synced",
    "cs_status_synced",
    "cs_status_synced_shared",
    "cs_the_household_name",
    "ca_someone",
    "cs_group_phone",
    "cs_group_phone_note",
    "cs_kind_connect",
    "cs_kind_local",
    "cs_kind_link",
    "cs_kind_ha",
    "cs_kind_phone_account",
    "cs_row_synced",
    "cs_row_not_synced_yet",
    "cs_row_not_synced",
    "cs_row_can_edit",
    "cs_row_view_only",
    "cs_row_this_phone_only",
    "cs_row_shared_by",
    "cs_row_shared_with",
];

/// The groups, in the order they're listed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Group {
    /// Yours on your Plenty Connect server.
    Account,
    /// Shared: yours you've shared, others' shared with you.
    Shared,
    /// Linked (read only).
    Linked,
    /// Home Assistant's.
    HomeAssistant,
    /// A phone account's (DAVx⁵, Google), kept in step by its own app.
    Phone,
    /// On this phone only.
    Local,
}

impl Group {
    /// The group's heading.
    pub fn title(self) -> String {
        w(match self {
            Group::Account => "cs_group_account",
            Group::Shared => "cs_group_shared",
            Group::Linked => "cs_group_linked",
            Group::HomeAssistant => "cs_group_ha",
            Group::Phone => "cs_group_phone",
            Group::Local => "cs_group_local",
        })
    }

    /// The small words beside the heading, or "".
    pub fn note(self) -> String {
        match self {
            Group::Linked => w("cs_group_linked_note"),
            Group::Phone => w("cs_group_phone_note"),
            Group::Local => w("cs_group_local_note"),
            _ => String::new(),
        }
    }

    /// All six, in order.
    pub const ALL: [Group; 6] = [
        Group::Account,
        Group::Shared,
        Group::Linked,
        Group::HomeAssistant,
        Group::Phone,
        Group::Local,
    ];
}

/// Everything needed to describe calendars, read once.
#[derive(Clone, Default)]
pub struct Facts<'a> {
    /// The phone has joined Plenty Connect.
    pub joined: bool,
    /// It has synced at least once.
    pub synced: bool,
    /// What's kept about the server's calendars.
    pub house: Option<&'a Household>,
    /// The calendars that are this phone's own links.
    pub links: Vec<i64>,
    /// The household's people: (id, name).
    pub names: Vec<(String, String)>,
    /// How a share is said ("Sam (can edit)"), from Plenty Core's sharing words.
    pub share_label: Option<&'a dyn Fn(&str) -> String>,
}

/// Whether a share is with anyone.
pub fn is_shared(share: &str) -> bool {
    !share.is_empty() && share != crate::household::PRIVATE
}

/// The rule behind [`group`].
#[allow(clippy::too_many_arguments)]
pub fn group_of(
    account: bool,
    home_assistant: bool,
    link: bool,
    mirror: bool,
    theirs: bool,
    phone_only: bool,
    joined: bool,
    shared_by_you: bool,
) -> Group {
    if account {
        Group::Phone
    } else if home_assistant {
        Group::HomeAssistant
    } else if link {
        Group::Linked
    } else if mirror && theirs {
        Group::Shared
    } else if mirror {
        Group::Account
    } else if phone_only || !joined {
        Group::Local
    } else if shared_by_you {
        Group::Shared
    } else {
        Group::Account
    }
}

/// Which group a calendar is listed in. `account`: it's a phone account's (DAVx⁵) calendar.
pub fn group(f: &Facts<'_>, c: &Calendar, account: bool) -> Group {
    let empty = Household::default();
    let h = f.house.unwrap_or(&empty);
    let house = h.house_caps.get(&c.id);
    group_of(
        account || c.is_account(),
        h.ha_caps.contains_key(&c.id),
        f.links.contains(&c.id) || house.map(|x| x.kind == "link").unwrap_or(false),
        house.is_some(),
        house.map(|x| !x.owner.is_empty()).unwrap_or(false),
        h.local_only.contains(&c.id),
        f.joined,
        house.is_none() && is_shared(&h.share_of(c.id)),
    )
}

/// Whether events can be added to it here.
pub fn can_add(f: &Facts<'_>, c: &Calendar) -> bool {
    let empty = Household::default();
    let h = f.house.unwrap_or(&empty);
    if c.is_account() {
        return true;
    }
    if let Some(caps) = h.ha_caps.get(&c.id) {
        return caps.add;
    }
    if f.links.contains(&c.id) {
        return false;
    }
    match h.house_caps.get(&c.id) {
        Some(x) if x.kind == "link" => false,
        Some(x) => x.edit,
        None => true,
    }
}

fn who(f: &Facts<'_>, owner: &str) -> String {
    if owner == "household" {
        w("cs_the_household_name")
    } else {
        f.names
            .iter()
            .find(|(id, _)| id == owner)
            .map(|(_, n)| n.clone())
            .unwrap_or_else(|| w("ca_someone"))
    }
}

/// Where a calendar is kept, in words ("Synced", "Sam's · you can edit", "On this phone only · not backed up").
pub fn of(f: &Facts<'_>, c: &Calendar) -> String {
    let empty = Household::default();
    let h = f.house.unwrap_or(&empty);
    if c.is_account() {
        let who = if c.caldav_email.is_empty() {
            &c.caldav_display_name
        } else {
            &c.caldav_email
        };
        return fill("cs_status_account", &[who]);
    }
    if let Some(x) = h.ha_caps.get(&c.id) {
        return w(if x.any() {
            "cs_status_ha_edit"
        } else {
            "cs_status_ha_view"
        });
    }
    if f.links.contains(&c.id) {
        return w("cs_status_link_phone");
    }
    if let Some(x) = h.house_caps.get(&c.id) {
        if x.kind == "link" {
            return fill("cs_status_link_server", &[&who(f, &x.owner)]);
        }
        if x.owner.is_empty() {
            // yours, made on another of your phones: simply yours ("Yours, from another of your phones" went, 20 Dec)
            return w(if f.synced {
                "cs_status_synced"
            } else {
                "cs_status_not_synced"
            });
        }
        return fill(
            if x.edit {
                "cs_status_theirs_edit"
            } else {
                "cs_status_theirs_view"
            },
            &[&who(f, &x.owner)],
        );
    }
    if h.local_only.contains(&c.id) {
        return w("cs_status_phone_only");
    }
    if !f.joined {
        return w("cs_status_not_connected");
    }
    if !f.synced {
        return w("cs_status_not_synced");
    }
    let share = h.share_of(c.id);
    if is_shared(&share) {
        let label = f
            .share_label
            .map(|l| l(&share))
            .unwrap_or_else(|| share.clone());
        fill("cs_status_synced_shared", &[&label])
    } else {
        w("cs_status_synced")
    }
}

/// The line under a calendar's name on the Calendars screen: its kind (Plenty Connect, Local, Web address, Home
/// Assistant, Phone account), who else has it, then how it's synced. `account`: a phone account's calendar. `ago`:
/// the last sync with Plenty Connect, already in words ("20 minutes ago"), or None if it hasn't synced yet.
pub fn row_line(f: &Facts<'_>, c: &Calendar, account: bool, ago: Option<&str>) -> String {
    let empty = Household::default();
    let h = f.house.unwrap_or(&empty);
    let synced = || match ago {
        Some(a) => fill("cs_row_synced", &[a]),
        None => w("cs_row_not_synced_yet"),
    };
    let parts: Vec<String> = if account || c.is_account() {
        let who = if c.caldav_email.is_empty() {
            &c.caldav_display_name
        } else {
            &c.caldav_email
        };
        let mut v = vec![w("cs_kind_phone_account")];
        if !who.is_empty() {
            v.push(who.clone());
        }
        v
    } else if let Some(x) = h.ha_caps.get(&c.id) {
        vec![
            w("cs_kind_ha"),
            w(if x.any() {
                "cs_row_can_edit"
            } else {
                "cs_row_view_only"
            }),
        ]
    } else if f.links.contains(&c.id) {
        vec![w("cs_kind_link"), w("cs_row_this_phone_only")]
    } else if let Some(x) = h.house_caps.get(&c.id) {
        if x.kind == "link" {
            vec![
                w("cs_kind_link"),
                fill("cs_row_shared_by", &[&who(f, &x.owner)]),
                synced(),
            ]
        } else if x.owner.is_empty() {
            vec![w("cs_kind_connect"), synced()]
        } else {
            vec![
                w("cs_kind_connect"),
                fill(
                    if x.edit {
                        "cs_status_theirs_edit"
                    } else {
                        "cs_status_theirs_view"
                    },
                    &[&who(f, &x.owner)],
                ),
                synced(),
            ]
        }
    } else if h.local_only.contains(&c.id) || !f.joined {
        vec![w("cs_kind_local"), w("cs_row_not_synced")]
    } else {
        let share = h.share_of(c.id);
        let mut v = vec![w("cs_kind_connect")];
        if is_shared(&share) {
            let label = f
                .share_label
                .map(|l| l(&share))
                .unwrap_or_else(|| share.clone());
            v.push(fill("cs_row_shared_with", &[&label]));
        }
        v.push(if f.synced {
            synced()
        } else {
            w("cs_row_not_synced_yet")
        });
        v
    };
    parts.join(" · ")
}

/// A phone account's calendar (read through Android's calendar store), in words: "Synced with <account>".
pub fn of_account(account: &str) -> String {
    fill("cs_status_account", &[account])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::household::HouseCaps;

    #[test]
    fn groups_and_words() {
        let mut h = Household::default();
        h.house_caps.insert(
            7,
            HouseCaps {
                owner: "p2".into(),
                edit: true,
                ..HouseCaps::default()
            },
        );
        h.local_only.insert(3);
        let f = Facts {
            joined: true,
            synced: true,
            house: Some(&h),
            links: vec![9],
            names: vec![("p2".into(), "Sam".into())],
            share_label: None,
        };
        let cal = |id| Calendar::new(id, "x", 0);
        assert_eq!(group(&f, &cal(7), false), Group::Shared);
        assert_eq!(group(&f, &cal(3), false), Group::Local);
        assert_eq!(group(&f, &cal(9), false), Group::Linked);
        assert_eq!(group(&f, &cal(1), false), Group::Account);
        assert!(of(&f, &cal(7)).contains("Sam"));
        assert!(!can_add(&f, &cal(9)));
        assert!(can_add(&f, &cal(7)));
        assert_eq!(of(&f, &cal(1)), w("cs_status_synced"));
        // the Calendars screen's line: kind, then sync with its time
        assert_eq!(
            row_line(&f, &cal(1), false, Some("20 minutes ago")),
            "Plenty Connect · Synced 20 minutes ago"
        );
        assert_eq!(row_line(&f, &cal(3), false, None), "Local · Not synced");
        assert!(row_line(&f, &cal(7), false, Some("just now")).contains("Sam"));
        assert_eq!(group(&f, &cal(1), true), Group::Phone);
        for k in KEYS {
            assert!(crate::words::has(k), "{k}");
        }
    }
}
