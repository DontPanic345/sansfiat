//! The text view's clans by civ: every clan, addressable by id, with its owner stated outright and,
//! for one freed on the turn just completed, the civ whose army can win it by staying alone another end.

use engine::allegiance::freed_by;
use engine::{Clan, World};

use crate::view::tile;

/// Clans listed a group before the rest are counted.
const GROUP_NAMED: usize = 40;

/// What one clan is in a roster: id, people, home, and the freed hint when it holds.
pub(crate) fn clan_text(w: &World, me: u32, k: &Clan) -> String {
    let hint = match freed_by(w, k.id) {
        Some(by) => {
            let n = w.civs.get(&by).map_or("?", |o| o.name.as_str());
            let who = if by == me { "your".to_string() } else { format!("{n}'s (civ {by})") };
            format!(" [freed by {who} army: staying alone on its home another end wins it for civ {by}]")
        }
        None => String::new(),
    };
    format!("clan {} {:.1} at {}{hint}", k.id, k.people, tile(w, k.home))
}

/// One line a civ with clans, then the unaligned: every clan by id. Rival and unaligned clans away
/// from the led civ's market are here too.
pub(crate) fn roster(w: &World, me: u32) -> String {
    let mut out =
        String::from("every clan by owner (select any by its id; `inspect '#ID'` gives its civ and freedBy):\n");
    let mut groups: Vec<(Option<u32>, Vec<&Clan>)> = w.civs.keys().map(|&c| (Some(c), Vec::new())).collect();
    groups.push((None, Vec::new()));
    for k in w.clans.values() {
        if let Some(g) = groups.iter_mut().find(|g| g.0 == k.civ) {
            g.1.push(k);
        }
    }
    for (civ, clans) in groups.iter().filter(|g| !g.1.is_empty()) {
        let head = match civ {
            Some(c) if *c == me => format!("yours (civ {c})"),
            Some(c) => format!("{}'s (civ {c})", w.civs[c].name),
            None => "unaligned".to_string(),
        };
        let list: Vec<String> = clans.iter().take(GROUP_NAMED).map(|k| clan_text(w, me, k)).collect();
        let more =
            if clans.len() > GROUP_NAMED { format!("; and {} more", clans.len() - GROUP_NAMED) } else { String::new() };
        out += &format!(
            "every clan by owner, {head}, {} clans (inspect '#ID': civ, freedBy): {}{more}\n",
            clans.len(),
            list.join("; ")
        );
    }
    out
}
