//! The text view of the led civ: what a player of the page can see, in text, read at every decision
//! by `play`. Every number is read off the world; nothing here changes it.

use engine::data::{Fighter, CIV, FIGHT, LEANING, SETTLING};
use engine::data::{ARMS, GOOD, KEEPING, N};
use std::collections::BTreeMap;

use engine::market::total;
use engine::over::{self, Why};
use engine::units::{self, Unit, UnitKind};
use engine::{civs, claim, fields, markets, settle, stats, towns, Clan, Event, Phase, World, GOODS};

use crate::view_clans::{fields_text, herd_text, levy_text, trade_text, way_text};
use crate::view_land::{claim_lines, settle_lines};
use crate::view_orders::legal;

/// The largest clans the view names.
const CLANS_NAMED: usize = 5;
/// The unaligned clans in reach it names, the strongest leaning first.
const REACH_NAMED: usize = 8;
/// The events about the led civ the feed shows, the newest first.
const FEED_SHOWN: usize = 12;

/// A tile as the view names it: its id and its hex.
pub(crate) fn tile(w: &World, i: usize) -> String {
    format!("{i} {}", w.at(i))
}

/// Tiles as the view names them, comma-separated; `none` for an empty list.
pub(crate) fn tiles(w: &World, list: &[usize]) -> String {
    if list.is_empty() {
        return "none".to_string();
    }
    list.iter().map(|&i| tile(w, i)).collect::<Vec<_>>().join(", ")
}

/// The civs by Standing, the largest first, ties by id.
fn ranked(w: &World) -> Vec<(u32, f64)> {
    let mut rows: Vec<(u32, f64)> = stats::standing(w).into_iter().collect();
    rows.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    rows
}

/// Every clan by its civ, unaligned last, with its home and people, and each clan a release made this
/// turn end (`freed.turn + 1 == turn`) with who freed it and from whom.
fn roster_lines(w: &World, me: u32) -> String {
    let mut by: BTreeMap<Option<u32>, Vec<&Clan>> = BTreeMap::new();
    for k in w.clans.values() {
        by.entry(k.civ).or_default().push(k);
    }
    let mut out = String::new();
    for (civ, ks) in by.iter().rev() {
        let label = match civ {
            Some(c) => w.civs.get(c).map_or_else(|| format!("civ {c}"), |c| c.name.clone()),
            None => "unaligned".to_string(),
        };
        let rows: Vec<String> =
            ks.iter().map(|k| format!("clan {} at {} {:.1}", k.id, tile(w, k.home), k.people)).collect();
        out += &format!("  {label} ({}): {}\n", ks.len(), rows.join("; "));
    }
    for k in w.clans.values() {
        let Some(f) = k.freed.filter(|f| f.turn + 1 == w.turn) else { continue };
        let name = |o: u32| w.civs.get(&o).map_or_else(|| format!("civ {o}"), |c| c.name.clone());
        let cue = if f.by == me {
            "one more turn here makes it yours".to_string()
        } else if f.from == me {
            format!("lost to {}", name(f.by))
        } else {
            format!("watched: {} freed it", name(f.by))
        };
        out += &format!(
            "  freed this turn: clan {} at {} by {} from {}: {cue}\n",
            k.id,
            tile(w, k.home),
            name(f.by),
            name(f.from)
        );
    }
    out
}

/// Whether event `e` is about civ `me`: its civ, one of its units, or one of its clans.
fn about(w: &World, me: u32, e: &Event) -> bool {
    e.civ == Some(me)
        || e.unit.is_some_and(|u| w.units.get(&u).is_some_and(|x| x.civ == me))
        || e.clan.is_some_and(|k| w.clans.get(&k).is_some_and(|c| c.civ == Some(me)))
}

/// The view of the world for the led civ, the feed being the events from index `since` on. A
/// watched world (no civ led) has no view.
pub(crate) fn text(w: &World, since: usize) -> String {
    let Some(me) = w.player else { return "you lead no civ\n".to_string() };
    let mut out = String::new();
    let pick = w.picked.unwrap_or(w.turn);
    out += &match w.phase {
        Phase::Over(o) => {
            let winner = w.civs[&o.winner].name.as_str();
            let why = match o.why {
                Why::Conquest => "the last capital standing".to_string(),
                Why::Limit => "the highest Standing at the turn limit".to_string(),
                Why::Fell { by } => format!("the highest Standing once your capital fell to {}", w.civs[&by].name),
            };
            format!("turn {}, the game is over: {winner} won, {why}, turn +{}, leading civ {me}\n", w.turn, o.turn)
        }
        _ => format!(
            "turn {}, {} of {} turns since the pick at {pick}, phase main, leading civ {me}\n",
            w.turn,
            w.turn.saturating_sub(pick),
            over::limit(w)
        ),
    };

    out += "standing, share of the people:\n";
    for (rank, (id, share)) in ranked(w).into_iter().enumerate() {
        let lead = match (rank, id == me) {
            (0, true) => " leader, you",
            (0, false) => " leader",
            (_, true) => " you",
            _ => "",
        };
        out += &format!("  civ {id} {} {:.1}%, rank {}{lead}\n", w.civs[&id].name, share * 100.0, rank + 1);
    }

    let c = &w.civs[&me];
    out += &format!("store {:.1} food: {}\n", total(&c.store), crate::view_goods::stock(&c.store));
    out += &crate::view_goods::store_chains(w, me, &c.store, &c.actor.lots);
    out += &crate::view_goods::ledger_line(w, me, c.capital);
    out += &sources(w, me);
    let set = match c.keep {
        Some(k) => format!("set to {k:.1}"),
        None => format!("not set: the default, a full pack for its camps, {:.1} now", civs::keep(w, me)),
    };
    let reaches = engine::gifts::reach_words(w, me);
    out += &format!(
        "keep {:.1} in force ({set}); gift {:.1} a turn, the most {:.0}, {reaches}: gave {:.1}, left {:.1}; last turn \
         posted {:.1}; since founding gave {:.1}, clans joined {}; {}; ",
        civs::keep(w, me),
        c.gift,
        CIV.store_cap,
        c.given,
        (c.gift - c.given).max(0.0),
        c.posted,
        c.gifted,
        c.joined,
        crate::view_goods::feast_words(w, me)
    );

    out +=
        &format!("reach: {}; capital: {}\n", engine::outlook::reach_line(w, me), engine::outlook::capital_line(w, me));

    let units: Vec<&Unit> = w.units.values().filter(|u| u.civ == me).collect();
    if units.is_empty() {
        out += "units: none\n";
    }
    for u in &units {
        out += &unit_line(w, u);
    }
    out += &claim_lines(w, me);
    out += &settle_lines(w, me);

    let mut clans: Vec<&Clan> = w.clans.values().filter(|k| k.civ == Some(me)).collect();
    clans.sort_by(|a, b| b.people.total_cmp(&a.people).then(a.id.cmp(&b.id)));
    let people: f64 = clans.iter().map(|k| k.people).sum();
    let on_land = clans.iter().filter(|k| claim::tile_civ(w, k.home) == Some(me)).count();
    let levy = clans.iter().filter_map(|k| w.levied.get(&k.id)).fold(0.0, |a, p| a + p);
    let l = engine::settling::living(w, me);
    out += &format!(
        "clans: {} with {people:.1} people, {on_land} with their home on your land; they paid {levy:.1} food in levy last turn; living: gathering {:.1} people, farming {:.1} in {} settled clan(s), herding {:.1}, in the army {:.1} (a clan settles after {} turns with {:.0}% or more of its days on fields, and goes back after {} under {:.0}%); the largest:\n",
        clans.len(),
        l.gathering,
        l.farming,
        l.settled,
        l.herding,
        l.army,
        SETTLING.settle_after,
        SETTLING.farms * 100.0,
        SETTLING.leave_after,
        SETTLING.gathers * 100.0
    );
    for k in clans.iter().take(CLANS_NAMED) {
        let home = if claim::tile_civ(w, k.home) == Some(me) { "on your land" } else { "off your land" };
        out += &format!(
            "  clan {} at {}: {:.1} people, {}, fed {:.2}{}{}{}{}, {home}, {}\n",
            k.id,
            tile(w, k.home),
            k.people,
            way_text(k),
            k.fed_ratio,
            fields_text(w, k),
            herd_text(k),
            crate::view_goods::brew_text(k),
            trade_text(w, k),
            levy_text(w, k)
        );
    }

    out += &town_lines(w, me);
    out += &roster_lines(w, me);
    out += &format!("unaligned clans in reach of your market, leaning to each civ (join at {:.1}; an army on a clan's home wins it; a gift reaches only those that trade there):\n", LEANING.join);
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
    if loose.is_empty() {
        out += "  none\n";
    }
    for &(_, id) in loose.iter().take(REACH_NAMED) {
        let k = &w.clans[&id];
        let legs: Vec<String> =
            w.civs.keys().map(|c| format!("civ {c} {:.2}", k.leaning.get(c).copied().unwrap_or(0.0))).collect();
        let trades = match k.market {
            Some(m) if m == c.market => "trades at your market, so your gift reaches it".to_string(),
            Some(m) if settle::of(w, me).any(|s| s.market == m) => {
                "trades at your settlement's market, so your gift reaches it".to_string()
            }
            Some(m) => format!("trades at market {m}, so your gift doesn't reach it"),
            None => "trades at no market, so your gift doesn't reach it".to_string(),
        };
        out += &format!(
            "  clan {id} at {}, {:.1} people{}{}{}{}: {}; {trades}\n",
            tile(w, k.home),
            k.people,
            fields_text(w, k),
            herd_text(k),
            crate::view_goods::brew_text(k),
            trade_text(w, k),
            legs.join(", ")
        );
    }
    if loose.len() > REACH_NAMED {
        out += &format!("  and {} more\n", loose.len() - REACH_NAMED);
    }

    let capitals: Vec<String> = w.civs.values().map(|c| format!("civ {} {}", c.id, tile(w, c.capital))).collect();
    out += &format!("places: capitals {}\n", capitals.join(", "));
    if units::camp(w, me).is_some() {
        out += &format!("  the AI would post your camp at {}\n", tile(w, units::post(w, me)));
    }

    out += &feed(w, me, since);
    out += &legal(w, me);
    out
}

/// One line per town on the led civ's land, or with one of its clans living on it: the tile, its
/// clans and how many of them farm.
fn town_lines(w: &World, me: u32) -> String {
    let mut out = String::new();
    for t in towns::towns(w) {
        let civ_of = |id: u32| w.clans.get(&id).and_then(|c| c.civ);
        let mine = t.clans.iter().any(|&id| civ_of(id) == Some(me));
        let claimed = w.tiles[t.tile].claim.and_then(civ_of) == Some(me);
        if mine || claimed {
            let farmers = t.clans.iter().filter(|id| fields::farmer(&w.clans[id])).count();
            out += &format!("town at {}: {} clans, {farmers} farming\n", tile(w, t.tile), t.clans.len());
        }
    }
    out
}

/// What a unit draws on: the store its line ends at, and the line's days when it has one, or that it
/// has no line.
fn draws_on(w: &World, u: &Unit) -> String {
    match units::store_line(w, u.id) {
        Some((path, cost, _)) => {
            let at = path.last().copied().unwrap_or(u.home);
            let days = if path.is_empty() { String::new() } else { format!(", {cost:.1} days") };
            format!("draws on {}{days}", settle::seat(w, u.civ, at).map_or_else(String::new, |s| s.name(w)))
        }
        None => "draws on no store".to_string(),
    }
}

/// The map's sources of salt and obsidian, good by good: each source's tile and who gathers it, and
/// what the goods do.
fn sources(w: &World, me: u32) -> String {
    let mut out = String::new();
    for g in (0..N).filter(|&g| !GOOD[g].eaten) {
        let at: Vec<String> = engine::sources::of(w, g)
            .into_iter()
            .map(|t| {
                let who = match w.tiles[t].claim.and_then(|id| w.clans.get(&id)) {
                    None => "nobody".to_string(),
                    Some(k) if k.civ == Some(me) => format!("your clan {}", k.id),
                    Some(k) => match k.civ {
                        Some(c) => format!("civ {c}'s clan {}", k.id),
                        None => format!("unaligned clan {}", k.id),
                    },
                };
                format!("{} ({who})", tile(w, t))
            })
            .collect();
        if !at.is_empty() {
            out += &format!("{} sources: {}\n", GOODS[g], at.join(", "));
        }
    }
    if !out.is_empty() {
        out += &format!(
            "  a clan that holds a source gathers it and trades it at its festival; your store gets it by the levy and \
             at your market. A salt keeps {:.0} food in a store at half its spoiling for a turn and is used up; a \
             warrior raised takes {:.1} obsidian from the store he is raised from and fights {:.0}% stronger\n",
            KEEPING.keeps,
            ARMS.each,
            (ARMS.edge - 1.0) * 100.0
        );
    }
    out
}

/// One unit of the led civ: an army's stack, pack, line, zone and hunger; a scout's route.
fn unit_line(w: &World, u: &Unit) -> String {
    match u.kind() {
        UnitKind::Camp => {
            let cs = u.camp().expect("a camp");
            let pack: f64 = u.store.iter().sum();
            let need = u.eats();
            let feeds = if need > 0.0 { pack / need } else { 0.0 };
            let line = match units::line(w, u.id) {
                None => "no line".to_string(),
                Some((path, _, carry)) if carry.is_infinite() => {
                    let end = path.last().copied().unwrap_or(u.home);
                    match settle::seat(w, u.civ, end) {
                        Some(s) => format!("at {}, no limit", s.name(w)),
                        None => format!("at the market at {}, no limit", tile(w, end)),
                    }
                }
                Some((_, cost, carry)) => format!("line {cost:.1} days, carries {carry:.1} food a turn"),
            };
            let pay = match engine::exchange::pay_why(w, u.id) {
                Ok(p) => {
                    let what: Vec<String> = (0..N)
                        .filter(|&g| p.wares[g] > 1e-9)
                        .map(|g| format!("{:.2} {}", p.wares[g], GOODS[g]))
                        .collect();
                    format!("paid {} to buy at {}", what.join(" and "), tile(w, w.markets[&p.market].tile))
                }
                Err(why) => format!("pay none: {why}"),
            };
            let cut = if units::cut_off(w, u.id) { ", cut off" } else { "" };
            let cut_at = units::cut_at(w, u.id)
                .map(|(_, at, by)| format!(", cut at {} by civ {by}", tile(w, at)))
                .unwrap_or_default();
            let cut_at = match units::cut_by_rival(w, u.id) {
                Some(by) if cs.dest.is_none() => {
                    format!(
                        "{cut_at}, cut off by civ {by}'s land: surrenders hungry {} turns in a row",
                        FIGHT.surrender
                    )
                }
                _ => cut_at,
            };
            let draws = draws_on(w, u);
            let wares = crate::view_goods::pack_wares(u);
            let bows = if cs.bows { ", making bows" } else { "" };
            let bows = format!("{bows}, {:.0}% armed with obsidian", cs.armed * 100.0);
            let dest = cs.dest.map_or("none".to_string(), |t| tile(w, t));
            let beasts = format!(
                ", pack animals {:.1} (packing {}), saving {:.1} days a turn, keeping {:.1}",
                u.beasts,
                if cs.packs { "on" } else { "off" },
                engine::pack::saves(w, u.id),
                engine::pack::keeping(u.beasts)
            );
            format!(
                "  army {} at {}: {:.1} warriors, {:.1} archers, {:.1} horsemen, pack {pack:.1} of {:.1} ({feeds:.1} turns){wares}{beasts}, entrenched {} turns{bows}, dest {dest}, {line}, {draws}{cut}{cut_at}, hungry {} turns, {pay}, zone {}, held {}\n",
                u.id,
                tile(w, u.tile()),
                cs.stack[Fighter::Warriors.index()],
                cs.stack[Fighter::Archers.index()],
                cs.stack[Fighter::Horsemen.index()],
                units::cap_of(u),
                cs.still,
                u.hungry,
                tiles(w, &u.territory),
                tiles(w, &cs.held)
            )
        }
        UnitKind::Scout => {
            let route = match u.scout().and_then(|s| s.route) {
                Some((from, to)) => {
                    let plan = units::route_plan(w, u.civ, from, to);
                    let cost = |p: &Option<(Vec<usize>, f64)>| {
                        p.as_ref().map_or("none".to_string(), |(_, c)| {
                            format!("{c:.1} days ({} turns)", units::route_turns(*c))
                        })
                    };
                    format!(
                        "route {} to {}, known route {}, possible route {}, {} tiles to search",
                        tile(w, from),
                        tile(w, to),
                        cost(&plan.known),
                        cost(&plan.possible),
                        plan.candidates.len()
                    )
                }
                None => match u.dest() {
                    Some(dest) => format!("going to {}", tile(w, dest)),
                    None => "no route".to_string(),
                },
            };
            let store = match units::store_walk(w, u.id) {
                Some((at, path, _)) if path.is_empty() => {
                    format!("at {}", settle::seat(w, u.civ, at).map_or_else(String::new, |s| s.name(w)))
                }
                Some((at, _, n)) => format!(
                    "{n} turns' walk from {}",
                    settle::seat(w, u.civ, at).map_or_else(String::new, |s| s.name(w))
                ),
                None => "no walk to a store".to_string(),
            };
            format!(
                "  scout {} at {}: {}; {route}, pack {:.1} of {:.0} ({:.1} turns), {store}, hungry {} turns\n",
                u.id,
                tile(w, u.tile()),
                units::doing_text(w, u),
                u.store.iter().sum::<f64>(),
                units::cap_of(u),
                units::pack_turns(w, u.id),
                u.hungry
            )
        }
    }
}

/// The feed: the events since `since` about the led civ, the newest `FEED_SHOWN`, alerts marked `!`.
fn feed(w: &World, me: u32, since: usize) -> String {
    let rows = &w.events[since.min(w.events.len())..];
    let mine: Vec<&Event> = rows.iter().filter(|e| about(w, me, e)).collect();
    let mut out = format!("feed since the last call: {} about you, {} others\n", mine.len(), rows.len() - mine.len());
    let hidden = mine.len().saturating_sub(FEED_SHOWN);
    if hidden > 0 {
        out += &format!("  {hidden} earlier not shown\n");
    }
    for e in &mine[hidden..] {
        let mark = if e.alert { "!" } else { " " };
        out += &format!("  {:>5} {mark} {}\n", e.turn, e.text(w));
    }
    out
}

#[cfg(test)]
mod tests {
    use engine::clans::new_clan;
    use engine::hex::Hex;
    use engine::homes;
    use engine::map::index;
    use engine::stage::Stage;
    use engine::{settle, Order};

    use super::text;

    const RADIUS: i32 = 9;

    fn tile(q: i32, r: i32) -> usize {
        index(RADIUS, Hex { q, r }).unwrap()
    }

    /// Red leads, with a settlement on (−1, 0) and an army of 3 on it: the stores of `stores.rs`.
    #[test]
    fn an_army_on_a_settlement_names_it_and_not_its_store() {
        let mut stage = Stage::flat(RADIUS);
        let ids = stage.civs(&[tile(-6, 0), tile(6, 0)], 5.0);
        let red = ids[0];
        stage.lead(red).unwrap();
        let w = stage.world_mut();
        w.clans.clear();
        for t in &mut w.tiles {
            t.claim = None;
        }
        let t = tile(-1, 0);
        w.order(red, Order::Signpost { tile: t }).unwrap();
        let id = w.next_id;
        w.next_id += 1;
        let mut c = new_clan(id, t, 4.0);
        c.civ = Some(red);
        homes::claim_land(w, id, &[t]);
        w.clans.insert(id, c);
        settle::step(w);
        let sid = settle::at(w, t).expect("a settlement").id;
        w.settlements.get_mut(&sid).unwrap().store = [40.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        let army = stage.army(red, t, 3.0);
        let view = text(stage.world(), 0);
        let line = view.lines().find(|l| l.starts_with(&format!("  army {army} "))).expect("the army's line");
        assert!(line.contains("at its settlement at (-1, 0), no limit"), "{line}");
        assert!(!line.contains("at its store"), "{line}");
        assert!(line.contains("draws on its settlement at (-1, 0)"), "{line}");
    }
}
