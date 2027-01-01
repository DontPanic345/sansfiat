//! The land and the settlements in the text view: the led civ's claim and its order, its signposts
//! and settlements, and the rivals' settlements. Every number is read off the world.

use engine::market::total;
use engine::{outlook, settle, World};

use crate::view::{tile, tiles};

/// The led civ's land: its claim's size and tiles, what holds it, its posture, and what it does to
/// the clans whose homes are on it.
pub(crate) fn claim_lines(w: &World, me: u32) -> String {
    let c = &w.civs[&me];
    let posture = [(c.pressed, "pressed"), (c.besieged, "besieged")]
        .iter()
        .filter(|(on, _)| *on)
        .map(|(_, name)| format!(", {name}"))
        .collect::<String>();
    let names: Vec<String> = c.claim.iter().map(|&t| tile(w, t)).collect();
    let mut out = format!(
        "land: {} tiles, your claim{posture}: {}\n  nobody stands on it: a rival army that ends its turn on a tile takes it, \
         with any tiles that cuts off from your capital and settlements, unless an army of yours holds that tile\n",
        c.claim.len(),
        names.join(" ")
    );
    if let Some(n) = w.notes.get(&me).and_then(|l| l.iter().rev().find(|n| n.text.starts_with("the claim "))) {
        out += &format!("  last claim order, turn {}: {}\n", n.turn, n.text);
    }
    out
}

/// The led civ's signposts and settlements, and the rivals' settlements: a signpost's tile, age and
/// worth; a settlement's store, the clans living on it and coming to its market, and its land.
pub(crate) fn settle_lines(w: &World, me: u32) -> String {
    let mut out = String::new();
    for s in &w.civs[&me].signposts {
        out += &format!(
            "signpost at {}: posted {} turn(s) ago, the tile would feed a daughter {:.0}% of her need; your clans that \
             divide or move on may go there, and the first to live there founds a settlement\n",
            tile(w, s.tile),
            w.turn - s.turn,
            settle::worth(w, s.tile) * 100.0
        );
        if let Some(why) = settle::idle(w, s.tile) {
            out += &format!("  it draws nobody: {why}\n");
        }
    }
    for p in settle::panels(w) {
        if p.civ != me {
            let name = w.civs.get(&p.civ).map_or("a rival", |c| c.name.as_str());
            out += &format!("{name}'s settlement at {}: store {:.0}\n", tile(w, p.tile), total(&p.store));
            continue;
        }
        let people: f64 = p.clans.iter().map(|id| w.clans[id].people).sum();
        out += &format!(
            "settlement at {} (market {}), founded turn {}: store {:.1} of {:.0} (levy {:.1} this turn), {} clan(s) of {:.0} \
             people live here, {} come to its market, land {} tile(s): {}\n  your claim holds where it joins it; a rival \
             army that ends its turn on it takes it with its store, unless an army of yours is there\n",
            tile(w, p.tile),
            p.market,
            p.founded,
            total(&p.store),
            p.cap,
            p.levied,
            p.clans.len(),
            people,
            p.traders.len(),
            p.land.len(),
            tiles(w, &p.land)
        );
        if let Some(lots) = settle::seat(w, p.civ, p.tile).map(|s| &s.actor.lots) {
            out += &crate::view_goods::store_chains(w, me, &p.store, lots);
        }
        out += &crate::view_goods::ledger_line(w, me, p.tile);
    }
    out
}

/// The claim order as the legal list offers it: the current claim's tiles, ready to copy, with what the
/// order does to the land.
pub(crate) fn claim_orders(w: &World, me: u32) -> String {
    let c = &w.civs[&me];
    let ids = |list: &[usize]| list.iter().map(|t| t.to_string()).collect::<Vec<_>>().join(",");
    format!(
        "  {{\"type\":\"claim\",\"tiles\":[{}]}}  sets your land to exactly the tiles you list, with your capital and settlements: these are your {} tiles\n",
        ids(&c.claim),
        c.claim.len()
    )
}

/// The orders that win a clan by army (the reach's home part): the march of the army that can win the
/// nearest clan home, or the raise that starts one. A claim brings no clan.
pub(crate) fn home_orders(w: &World, me: u32) -> String {
    let mut out = String::new();
    if let Some(h) = outlook::reach(w, me).home {
        let on = format!("clan {} at {}", h.clan, tile(w, h.home));
        let ends = if h.ends == 1 { "one turn end" } else { "two turn ends" };
        match h.army {
            Some(id) if h.walk == 0 => {
                out += &format!("  army {id} stands on {on}: end turn there to win it ({ends})\n");
            }
            Some(id) => {
                out += &format!(
                    "  {{\"type\":\"move\",\"unit\":{id},\"to\":{}}}  march army {id} to {on}: {} turns, then {ends} there\n",
                    h.home, h.walk
                );
            }
            None => {
                out += &format!(
                    "  the raise above starts it at your capital; then march it to {on}: {} turns, then {ends} there\n",
                    h.walk
                );
            }
        }
    }
    out
}
