//! The text view's clan lines: what a clan works besides gathering, and what it pays.

use engine::{fields, herds, Clan, World};

/// A clan's fields this turn for its line, `, fields 3 tiles, 9.4 days, 6.1 grain`; empty for a clan with no share.
pub(crate) fn fields_text(w: &World, k: &Clan) -> String {
    if k.fields <= 0.0 {
        return String::new();
    }
    let plots = fields::plots(w, k);
    let days: f64 = plots.iter().map(|p| p.1).sum();
    let grain: f64 = plots.iter().map(|p| p.2).sum();
    let tiles = if plots.len() == 1 { "tile" } else { "tiles" };
    format!(", fields {} {tiles}, {days:.1} days, {grain:.1} grain", plots.len())
}

/// A clan's herd for its line, `, herd 13.9 animals of 27.8` (of what its land carries); empty for a clan
/// with no herding share.
pub(crate) fn herd_text(k: &Clan) -> String {
    if k.herds <= 0.0 {
        return String::new();
    }
    format!(", herd {:.1} animals of {:.1}", k.stock(), k.carry)
}

/// What a civ's clan paid in levy last turn, or why it paid nothing.
pub(crate) fn levy_text(w: &World, k: &Clan) -> String {
    let capital = k.civ.and_then(|c| w.civs.get(&c)).map(|c| c.market);
    match w.levied.get(&k.id) {
        Some(paid) => format!("paid {paid:.2} food in levy"),
        None if k.market.is_some() && k.market == capital => "paid no levy".to_string(),
        None => "pays no levy: it doesn't trade at the capital's market".to_string(),
    }
}

/// How a clan lives, in a word: `settled`, else `herding` for a herder, else `gathering`.
pub(crate) fn way_text(k: &Clan) -> &'static str {
    match (k.settled, herds::herder(k)) {
        (true, _) => "settled",
        (false, true) => "herding",
        (false, false) => "gathering",
    }
}
