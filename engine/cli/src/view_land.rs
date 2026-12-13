//! The land and the settlements in the text view: the led civ's claim and its order, its signposts
//! and settlements, and the rivals' settlements. Every number is read off the world.

use engine::market::total;
use engine::{outlook, settle, Action, World};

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
             divide or move on may go there, and the first to settle founds a settlement\n",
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
        if let Some(lots) = crate::view_goods::settlement_lots(w, p.tile) {
            out += &crate::view_goods::store_chains(w, me, &p.store, lots);
        }
    }
    out
}

/// The claim order as the legal list offers it: the current claim's tiles, ready to copy, with what the
/// order does to the land. A claim brings no clan.
pub(crate) fn claim_orders(w: &World, me: u32) -> String {
    let c = &w.civs[&me];
    let ids = c.claim.iter().map(|t| t.to_string()).collect::<Vec<_>>().join(",");
    format!(
        "  {{\"type\":\"claim\",\"tiles\":[{ids}]}}  sets your land to exactly the tiles you list, with your capital and settlements: these are your {} tiles; a tile you leave out is dropped\n",
        c.claim.len()
    )
}

/// The Reach line's army order as the legal list offers it (`outlook::army_clan`), when it is legal.
pub(crate) fn reach_order(w: &World, me: u32) -> String {
    let Some(k) = outlook::army_clan(w, me) else { return String::new() };
    if w.validate(&Action::Order { civ: me, order: k.order.clone() }).is_err() {
        return String::new();
    }
    let json = match k.army {
        Some(unit) => format!("{{\"type\":\"move\",\"unit\":{unit},\"to\":{}}}", k.home),
        None => "{\"type\":\"raise\",\"n\":1}".to_string(),
    };
    let what = match k.rival {
        None => format!("wins clan {}, {:.1} people", k.clan, k.people),
        Some(o) => format!(
            "frees {}'s clan {}, {:.1} people: one more turn there makes it yours",
            w.civs.get(&o).map_or("a rival", |c| c.name.as_str()),
            k.clan,
            k.people
        ),
    };
    let how = if k.army.is_some() { "the army in reach" } else { "raise a warrior: the army in reach" };
    format!("  {json}  {how}: to {}, an army ending its turn alone there {what}\n", tile(w, k.home))
}
