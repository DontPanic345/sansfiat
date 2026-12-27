//! The clans in the text view, with allegiance read from each clan.

use crate::view::tile;
use engine::data::{LEANING, SETTLING};
use engine::{claim, fields, markets, Clan, World};

/// The largest clans the view names.
const CLANS_NAMED: usize = 5;
/// The unaligned clans in reach it names, the strongest leaning first.
const REACH_NAMED: usize = 8;
/// A clan's fields this turn for its line, `, fields 3 tiles, 9.4 days, 6.1 grain`; empty for a clan with no share.
fn fields_text(w: &World, k: &Clan) -> String {
    if k.fields <= 0.0 {
        return String::new();
    }
    let plots = fields::plots(w, k);
    let days: f64 = plots.iter().map(|p| p.1).sum();
    let grain: f64 = plots.iter().map(|p| p.2).sum();
    let tiles = if plots.len() == 1 { "tile" } else { "tiles" };
    format!(", fields {} {tiles}, {days:.1} days, {grain:.1} grain", plots.len())
}

/// What a civ's clan paid in levy last turn, or why it paid nothing.
fn levy_text(w: &World, k: &Clan) -> String {
    let capital = k.civ.and_then(|c| w.civs.get(&c)).map(|c| c.market);
    match w.levied.get(&k.id) {
        Some(paid) => format!("paid {paid:.2} food in levy"),
        None if k.market.is_some() && k.market == capital => "paid no levy".to_string(),
        None => "pays no levy: it doesn't trade at the capital's market".to_string(),
    }
}

pub(crate) fn lines(w: &World, me: u32) -> String {
    let mut out = String::new();
    let mut clans: Vec<&Clan> = w.clans.values().filter(|k| k.civ == Some(me)).collect();
    clans.sort_by(|a, b| b.people.total_cmp(&a.people).then(a.id.cmp(&b.id)));
    let people: f64 = clans.iter().map(|k| k.people).sum();
    let on_land = clans.iter().filter(|k| claim::tile_civ(w, k.home) == Some(me)).count();
    let levy = clans.iter().filter_map(|k| w.levied.get(&k.id)).fold(0.0, |a, p| a + p);
    let l = engine::settling::living(w, me);
    out += &format!(
        "clans: {} with {people:.1} people, {on_land} with their home on your land; they paid {levy:.1} food in levy last turn; living: gathering {:.1} people, farming {:.1} in {} settled clan(s), in the army {:.1} (a clan settles after {} turns with {:.0}% or more of its days on fields, and goes back after {} under {:.0}%); the largest:\n",
        clans.len(),
        l.gathering,
        l.farming,
        l.settled,
        l.army,
        SETTLING.settle_after,
        SETTLING.farms * 100.0,
        SETTLING.leave_after,
        SETTLING.gathers * 100.0
    );
    for k in clans.iter().take(CLANS_NAMED) {
        let home = if claim::tile_civ(w, k.home) == Some(me) { "on your land" } else { "off your land" };
        out += &format!(
            "  clan {} at {}: {:.1} people, yours, {}, fed {:.2}{}, {home}, {}\n",
            k.id,
            tile(w, k.home),
            k.people,
            if k.settled { "settled" } else { "gathering" },
            k.fed_ratio,
            fields_text(w, k),
            levy_text(w, k)
        );
    }

    let c = &w.civs[&me];
    let reach = w.markets.get(&c.market).map(|m| markets::in_reach(w, m.tile).0).unwrap_or_default();
    let mut loose: Vec<(f64, u32)> = reach
        .iter()
        .filter_map(|id| {
            let k = &w.clans[id];
            let best = k.leaning.values().copied().fold(0.0, f64::max);
            k.civ.is_none().then_some((best, *id))
        })
        .collect();
    loose.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    out += &format!(
        "unaligned clans in reach of your market: {} (listing {}), leaning to each civ (join at {:.1}; a gift reaches only those that trade there):\n",
        loose.len(),
        loose.len().min(REACH_NAMED),
        LEANING.join,
    );
    if loose.is_empty() {
        out += "  none\n";
    }
    for &(_, id) in loose.iter().take(REACH_NAMED) {
        let k = &w.clans[&id];
        let legs: Vec<String> =
            w.civs.keys().map(|c| format!("civ {c} {:.2}", k.leaning.get(c).copied().unwrap_or(0.0))).collect();
        let trades = match k.market {
            Some(m) if m == c.market => "trades at your market, so your gift reaches it".to_string(),
            Some(m) => format!("trades at market {m}, so your gift doesn't reach it"),
            None => "trades at no market, so your gift doesn't reach it".to_string(),
        };
        out += &format!(
            "  clan {id} at {}, {:.1} people{}, unaligned: {}; {trades}\n",
            tile(w, k.home),
            k.people,
            fields_text(w, k),
            legs.join(", ")
        );
    }

    // Every resident is addressable by id, including those outside the led market.
    let mut groups = Vec::new();
    for owner in w.civs.keys().copied().map(Some).chain(std::iter::once(None)) {
        let name = match owner {
            Some(id) if id == me => format!("{} (yours)", w.civs[&id].name),
            Some(id) => w.civs[&id].name.clone(),
            None => "unaligned".to_string(),
        };
        let ids =
            w.clans.values().filter(|k| k.civ == owner).map(|k| format!("#{}@{}", k.id, k.home)).collect::<Vec<_>>();
        if !ids.is_empty() {
            groups.push(format!("{name}: {}", ids.join(" ")));
        }
    }
    out += &format!("clan roster (ID@home): {}\n", groups.join("; "));
    for k in w.clans.values().filter(|k| k.freed.is_some()) {
        let by = k.freed.unwrap().by;
        let who = &w.civs[&by].name;
        let winner = if by == me { "yours".to_string() } else { format!("{who}'s") };
        out += &format!(
            "  clan {} unaligned: freed by {who}'s army; staying alone on its home another turn makes it {winner}\n",
            k.id
        );
    }
    out
}
