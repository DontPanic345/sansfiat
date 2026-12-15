//! The text view's clans beyond the led civ's own: every clan by civ, addressable by its id (the
//! inspect command takes `#ID`), and the clans an army freed last turn with the one end that wins
//! them. A clan's civ is its own, never its tile's.

use engine::{allegiance, World};

fn at(w: &World, tile: usize) -> String {
    let t = &w.tiles[tile];
    format!("({},{})", t.q, t.r)
}

/// `who`'s possessive: "your" for the led civ, else its name.
fn own(w: &World, me: u32, civ: u32) -> String {
    if civ == me {
        "your".to_string()
    } else {
        format!("{}'s", w.civs.get(&civ).map_or_else(|| format!("civ {civ}"), |c| c.name.clone()))
    }
}

/// The unaligned clans, then one line per civ: `id:people@home` for each clan, a `!` after one freed
/// last turn. Every clan is there, near the market or not.
pub(crate) fn roster(w: &World, me: u32) -> String {
    let entry = |k: &engine::Clan| {
        let mark = if allegiance::freed(w, k.id).is_some() { "!" } else { "" };
        format!("{}:{:.1}@{}{mark}", k.id, k.people, at(w, k.home))
    };
    let mut free: Vec<&engine::Clan> = w.clans.values().filter(|k| k.civ.is_none()).collect();
    free.sort_by_key(|k| k.id);
    let list: Vec<String> = free.iter().map(|k| entry(k)).collect();
    let mut out = format!(
        "clan roster by own civ (id:people@home, ! freed last turn, inspect '#ID'): unaligned, {} clans: {}\n",
        free.len(),
        list.join(" ")
    );
    for c in w.civs.values() {
        let mut ks: Vec<&engine::Clan> = w.clans.values().filter(|k| k.civ == Some(c.id)).collect();
        ks.sort_by_key(|k| k.id);
        let you = if c.id == me { " (yours)" } else { "" };
        let fell = if c.is_out() { " (fallen)" } else { "" };
        let list: Vec<String> = ks.iter().map(|k| entry(k)).collect();
        out += &format!("  civ {} {}{you}{fell}, {} clans: {}\n", c.id, c.name, ks.len(), list.join(" "));
    }
    out
}

/// The clans an army freed on the turn just completed: whose army, from whom, and that staying alone on
/// the home another end wins them. Nothing when none was freed (or the turn after).
pub(crate) fn freed_lines(w: &World, me: u32) -> String {
    let mut out = String::new();
    for k in w.clans.values() {
        let Some(f) = allegiance::freed(w, k.id) else { continue };
        let from = w
            .events
            .iter()
            .rev()
            .find(|e| e.kind == engine::EventKind::ClanFreed && e.clan == Some(k.id))
            .and_then(|e| e.civ)
            .map_or(String::new(), |c| format!(" from {}", w.civs[&c].name));
        let who = own(w, me, f.by);
        let name = &w.civs[&f.by].name;
        out += &format!(
            "freed last turn: clan {} at {}{from}, unaligned now, by {who} army: {who} army staying alone on its home another end wins it for {name}\n",
            k.id,
            at(w, k.home)
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine::stage_test::{list, Run};

    #[test]
    fn the_roster_names_every_clan_by_civ_and_a_freed_clan_says_who_can_finish_it_for_one_turn() {
        let t = list().into_iter().find(|t| t.name == "army-wins-and-frees-a-home").unwrap();
        let (mut w, mut run) = Run::new(&t).unwrap();
        let me = w.player.unwrap();
        let rival = *w.civs.keys().find(|&&c| c != me).unwrap();
        let ids: Vec<u32> =
            w.clans.values().filter(|k| k.home == w.clans.values().last().unwrap().home).map(|k| k.id).collect();
        assert!(freed_lines(&w, me).is_empty());
        run.step(&mut w).unwrap();
        let text = roster(&w, me);
        for id in &ids {
            assert!(text.contains(&format!(" {id}:")), "clan {id} is addressable: {text}");
        }
        let freed = freed_lines(&w, me);
        assert!(freed.contains("by your army") && freed.contains("another end wins it for Red"), "{freed}");
        assert!(freed.contains(&format!("from {}", w.civs[&rival].name)), "{freed}");
        assert!(text.contains(")!"), "the roster marks the freed clan: {text}");
        assert!(text.contains("(yours)"), "{text}");
        // Next end, the army walks off: no promise stays.
        run.step(&mut w).unwrap();
        assert!(freed_lines(&w, me).is_empty(), "the hint expires");
        assert!(!roster(&w, me).contains(")!"));
    }
}
