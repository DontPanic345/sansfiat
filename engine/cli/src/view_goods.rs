//! The text view's goods: a store's wares as chains (where each lot was dug and the markets it changed hands at),
//! a unit's pack wares, a civ's feasts and a clan's brewing.

use engine::beer;
use engine::data::{BEER, BREW, FEAST, GOOD, N};
use engine::lots::Lots;
use engine::market::{total, Basket};
use engine::{gifts, ledger, markets, settle, Clan, Unit, World, GOODS};

/// A store's goods as its line lists them, `food 40.0, salt 0.0, …`, each to one decimal and never `-0.0`.
pub(crate) fn stock(store: &Basket) -> String {
    GOODS.iter().zip(store.iter()).map(|(f, v)| format!("{f} {:.1}", v.max(0.0))).collect::<Vec<_>>().join(", ")
}

/// Where a market is, for a chain: the holder's capital market, a settlement's, or a festival by its hex.
fn market_name(w: &World, civ: u32, mid: u32) -> String {
    let Some(m) = w.markets.get(&mid) else { return format!("market {mid}") };
    if w.civs.get(&civ).is_some_and(|c| c.market == mid) {
        "the capital's market".to_string()
    } else if settle::of(w, civ).any(|s| s.market == mid) {
        "a settlement's market".to_string()
    } else {
        format!("the festival at {}", w.at(m.tile))
    }
}

/// A store's wares as chains, one line a ware, its lots the largest first: `obsidian 4.2: 60% from (3, 9) via the
/// festival at (5, 7), the capital's market`. A lot never traded is dug where it stands. Nothing with no lots.
pub(crate) fn store_chains(w: &World, civ: u32, store: &Basket, lots: &Lots) -> String {
    let mut out = String::new();
    for g in (0..N).filter(|&g| !GOOD[g].eaten && store[g] > 1e-9) {
        let mut of: Vec<_> = lots.of(g).collect();
        if of.is_empty() {
            continue;
        }
        of.sort_by(|a, b| b.share.total_cmp(&a.share));
        let parts: Vec<String> = of
            .iter()
            .map(|l| {
                let from = w.at(l.source);
                if l.markets.is_empty() {
                    format!("{:.0}% dug at {from}", l.share * 100.0)
                } else {
                    let chain: Vec<String> = l.markets.iter().map(|&m| market_name(w, civ, m)).collect();
                    format!("{:.0}% from {from} via {}", l.share * 100.0, chain.join(", "))
                }
            })
            .collect();
        out += &format!("  {} {:.1}: {}\n", GOODS[g], store[g], parts.join("; "));
    }
    out
}

/// What filled and spent `civ`'s store on `tile` last turn, one line: each cause's food and wares, and
/// the change they add up to. Nothing at the pick, before a turn is played, or for a store nothing touched.
pub(crate) fn ledger_line(w: &World, civ: u32, tile: usize) -> String {
    if w.picked == Some(w.turn) {
        return String::new();
    }
    let entry = ledger::of(w, civ, tile);
    let amounts = |b: &Basket| {
        let mut parts = Vec::new();
        if total(b).abs() >= 0.05 {
            parts.push(format!("{:+.1} food", total(b)));
        }
        for g in (0..N).filter(|&g| !GOOD[g].eaten && b[g].abs() >= 0.005) {
            parts.push(format!("{:+.2} {}", b[g], GOODS[g]));
        }
        parts.join(" ")
    };
    let rows: Vec<String> = entry
        .rows()
        .iter()
        .filter_map(|(name, b)| Some(amounts(b)).filter(|a| !a.is_empty()).map(|a| format!("{name} {a}")))
        .collect();
    if rows.is_empty() {
        return String::new();
    }
    format!("  last turn: {}; change {}\n", rows.join(", "), amounts(&entry.sum()))
}

/// `civ`'s beer gift, the beer in its capital's store, and each feast its stores gave last turn.
pub(crate) fn feast_words(w: &World, civ: u32) -> String {
    let c = &w.civs[&civ];
    let at = markets::by_market(w);
    let feasts: Vec<String> = gifts::gift_places(w, civ)
        .iter()
        .filter_map(|p| {
            let given = -ledger::of(w, civ, p.tile).feast[BEER];
            let clans = at.get(&p.market).map_or(0, Vec::len);
            (given >= FEAST.least).then(|| format!("{given:.1} at {} to {clans} clan(s)", w.at(p.tile)))
        })
        .collect();
    let missed = gifts::gift_places(w, civ)
        .iter()
        .any(|p| at.contains_key(&p.market) && w.markets.get(&p.market).is_some_and(|m| beer::draw(m, 0.0) < 0.0));
    let missed = if missed { "; its clans miss the beer and may leave" } else { "" };
    let feasts = if feasts.is_empty() { "none".to_string() } else { feasts.join(", ") };
    format!("beer gift {:.1} a turn, held {:.1}, feasts last turn: {feasts}{missed}", c.beer, c.store[BEER].max(0.0))
}

/// What a clan brewed last turn, for its line: `, brews 2.9 beer from 2.9 grain`, or nothing.
pub(crate) fn brew_text(k: &Clan) -> String {
    if k.brewed <= 0.0 {
        return String::new();
    }
    format!(", brews {:.1} beer from {:.1} grain", k.brewed, k.brewed * BREW.grain)
}

/// A unit's pack wares, for its line: `, wares salt 0.50 and obsidian 0.20`, or nothing.
pub(crate) fn pack_wares(u: &Unit) -> String {
    let wares: Vec<String> = (0..N)
        .filter(|&g| !GOOD[g].eaten && u.store[g] > 1e-9)
        .map(|g| format!("{} {:.2}", GOODS[g], u.store[g]))
        .collect();
    if wares.is_empty() {
        String::new()
    } else {
        format!(", wares {}", wares.join(" and "))
    }
}

#[cfg(test)]
mod tests {
    use super::stock;

    #[test]
    fn a_store_never_prints_negative_zero() {
        let store = [40.0, 0.0, -0.0, -1e-12, 0.0, 0.0, 0.0, 0.0, 0.0];
        let line = stock(&store);
        assert!(line.contains("salt 0.0") && line.contains("obsidian 0.0"), "{line}");
        assert!(!line.contains("-0"), "{line}");
    }
}
