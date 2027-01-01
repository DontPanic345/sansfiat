//! The text view's clan lines: what a clan works besides gathering, and what it pays.

use engine::trading::{self, Why};
use engine::{fields, herds, Clan, World, GOODS};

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

/// A clan's trading for its line, `, trades with market 12 on 4.1 days: took salt 1.27, brought back grain 0.68`,
/// `, a trader: …` when every working day went to it, and its last cut; empty for a clan with neither.
pub(crate) fn trade_text(w: &World, k: &Clan) -> String {
    let goods = |b: &[f64]| {
        let held: Vec<String> =
            GOODS.iter().zip(b).filter(|(_, &x)| x > 0.005).map(|(g, x)| format!("{g} {x:.2}")).collect();
        if held.is_empty() {
            "nothing".to_string()
        } else {
            held.join(", ")
        }
    };
    let mut out = String::new();
    if let Some(t) = &k.trading {
        let name = if trading::trader(k) { "a trader, trading" } else { "trades" };
        let (offer, back) = (goods(&t.offer), goods(&t.back));
        out += &format!(", {name} with market {} on {:.1} days: took {offer}, brought back {back}", t.market, t.days);
    }
    if let Some(e) = k.route_end.as_ref().filter(|e| e.why == Why::Cut) {
        let by = e.by.and_then(|c| w.civs.get(&c)).map_or("a rival", |c| c.name.as_str());
        out += &format!(", its route cut on turn {} by {by}'s land", e.turn);
    }
    out
}
