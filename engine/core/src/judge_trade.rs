//! The `trade` group: what trades with whom, from the pick to +200. A trade is one row's part in a clearing
//! in which any good moved for it; a good is in a trade if that row gave or took it. Each good's share by count
//! is the trades it is in over the sum of every good's; by worth, its volume times the price it cleared at over
//! the sum. Also: the army-turns that bought food at a market that is not their civ's own (its capital market or
//! a settlement's), with the food they bought beside what those armies needed, and those whose line ended at one.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use crate::data::*;
use crate::judge_goods::wares;
use crate::markets::clearing::Settled;
use crate::settle;
use crate::trading::{self, Why};
use crate::units::UnitKind;
use crate::world::World;

/// Less than this moved is no part of a trade.
const MOVED: f64 = 1e-9;

/// What one clearing's rows say of crossing, the counts the watch adds up before any division. A seller is a row
/// that sold salt or obsidian (`ware_sellers`); it crosses when more than `MOVED` of what it sold traced to a last
/// market other than this one (`crossing`). First sales, lots last sold here and unsold returns trace to nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tally {
    /// Rows with any absolute net above `MOVED`: the trades.
    pub trades: u32,
    /// Rows that sold salt or obsidian, and those whose sold amount traced to another market.
    pub ware_sellers: u32,
    pub crossing: u32,
    /// The salt and obsidian the rows sold, and the part of it that traced to another market.
    pub volume_sold: f64,
    pub cross_volume: f64,
}

/// The counts of one clearing's rows.
pub fn tally(rows: &[Settled]) -> Tally {
    let mut t = Tally::default();
    for r in rows {
        t.trades += r.net.iter().any(|n| n.abs() > MOVED) as u32;
        let sold: f64 = wares().map(|g| (-r.net[g]).max(0.0)).sum();
        let crossed: f64 = wares().map(|g| r.crossed[g]).sum();
        t.volume_sold += sold;
        if sold > MOVED {
            t.ware_sellers += 1;
        }
        if crossed > MOVED {
            t.crossing += 1;
        }
        t.cross_volume += crossed;
    }
    t
}

/// The routes of the watch: each (clan, festival, second market) spell, how each route began and ended, and the
/// clans that walked one. Counts only: a spell open at +200 is censored there, and its turns are not closed.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct RouteScores {
    /// Routes begun from the pick to +200, and those a clan began after its last route was cut.
    pub begun: u32,
    pub begun_after_cut: u32,
    /// Routes that changed pair in the same turn their clan kept trading: a switch, not an end.
    pub switched: u32,
    /// Routes ended, by why.
    pub ended_cut: u32,
    pub ended_rival_host: u32,
    pub ended_market_gone: u32,
    pub ended_changed: u32,
    pub ended_unprofitable: u32,
    /// Clans that walked a route at some turn of the watch, and clans that were true full-time traders at some turn.
    pub clans_trading: u32,
    pub clans_full_time: u32,
    /// At +200: clans walking a route, and clans that were true full-time traders.
    pub trading_200: u32,
    pub full_time_200: u32,
    /// Spells closed from the pick to +200, their turns in all, and the longest; the spells open at +200 (censored).
    pub closed: u32,
    pub closed_turns: u32,
    pub closed_max: u32,
    pub censored_200: u32,
    /// Route-turns (a route whose clan gave it days that turn), those that offered nothing, those that brought
    /// stock back unsold, and those whose trip gained food. Their realised food and days: the realised value per day.
    pub route_turns: u32,
    pub offer_empty: u32,
    pub unsold_turns: u32,
    pub gain_turns: u32,
    pub realised: f64,
    pub route_days: f64,
}

/// One clan's continuous route spell: its pair, and the turn (in watch turns, from 1) it was first seen.
#[derive(Clone, Debug)]
struct Spell {
    pair: (u32, u32),
    since: u32,
}

/// One good's shares of the trades.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct TradeGood {
    pub good: String,
    /// Its share of the trades it is in, by count and by worth, at +200 and over the watch.
    pub count_200: f64,
    pub worth_200: f64,
    pub count_watch: f64,
    pub worth_watch: f64,
}

/// The trade group of one game.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct TradeScores {
    pub goods: Vec<TradeGood>,
    /// Trades from the pick to +200, and those at +200.
    pub trades: u32,
    pub trades_200: u32,
    /// The largest share any one good has at +200, by count and by worth, and which good.
    pub largest_count_200: f64,
    pub largest_count_good: String,
    pub largest_worth_200: f64,
    pub largest_worth_good: String,
    /// Trades that crossed: rows that sold salt or obsidian traced to another market, from the pick to +200 and at
    /// +200. The denominator is `trades` and `trades_200`.
    pub crossing: u32,
    pub crossing_200: u32,
    /// Rows that sold salt or obsidian, from the pick to +200 and at +200.
    pub ware_sellers: u32,
    pub ware_sellers_200: u32,
    /// The salt and obsidian sold over the watch, and the part that traced to another market.
    pub volume_sold: f64,
    pub cross_volume: f64,
    /// The routes of the watch (`RouteScores`).
    pub routes: RouteScores,
    /// Army-turns from the pick to +200 that bought food at a market not their civ's own, the food those
    /// trades bought, and what the armies making them needed (their people's food, `UNIT.food` a person).
    pub army_turns_foreign: u32,
    pub food_foreign: f64,
    pub need_foreign: f64,
    /// Army-turns that bought food at their civ's own markets.
    pub army_turns_own: u32,
    /// Unit-turns (armies and scouts) that bought food at any market.
    pub unit_turns: u32,
    /// Army-turns from the pick to +200 whose line ended at a market: fed from their stall there.
    pub line_at_market: u32,
}

/// The watch's trade counts.
#[derive(Clone, Debug)]
pub struct Trade {
    pick: u32,
    /// Per good: the trades it is in, and its worth moved, over the watch and at +200.
    count: [f64; N],
    worth: [f64; N],
    count_200: [f64; N],
    worth_200: [f64; N],
    scores: TradeScores,
    routes: RouteScores,
    spells: BTreeMap<u32, Spell>,
    /// Each clan's last route end read, by its turn, so one end counts once; and whether its last cut was a cut.
    ended: BTreeMap<u32, u32>,
    last_cut: BTreeSet<u32>,
    walked: BTreeSet<u32>,
    full: BTreeSet<u32>,
}

impl Trade {
    pub fn pick(w: &World) -> Trade {
        Trade {
            pick: w.turn,
            count: [0.0; N],
            worth: [0.0; N],
            count_200: [0.0; N],
            worth_200: [0.0; N],
            scores: TradeScores::default(),
            routes: RouteScores::default(),
            spells: BTreeMap::new(),
            ended: BTreeMap::new(),
            last_cut: BTreeSet::new(),
            walked: BTreeSet::new(),
            full: BTreeSet::new(),
        }
    }

    /// Reads the routes at the turn that has just ended, `after` turns past the pick.
    fn routes_turn(&mut self, w: &World, after: u32) {
        let at_200 = after == 200;
        for c in w.clans.values() {
            let now = c.trading.as_ref().map(|t| (t.home, t.market));
            if now.is_some() {
                self.walked.insert(c.id);
            }
            if let Some(t) = c.trading.as_ref().filter(|t| t.days > 1e-9) {
                let r = &mut self.routes;
                let unsold: f64 = (0..N).map(|g| t.offer[g].min(t.back[g])).sum();
                r.route_turns += 1;
                r.offer_empty += trading::none(&t.offer) as u32;
                r.unsold_turns += (unsold > MOVED) as u32;
                r.gain_turns += (t.realised > 0.0) as u32;
                r.realised += t.realised;
                r.route_days += t.days;
            }
            if trading::trader(c) {
                self.full.insert(c.id);
            }
            match (self.spells.get(&c.id).cloned(), now) {
                (Some(s), Some(pair)) if s.pair == pair => {}
                (old, now) => {
                    if let Some(s) = old {
                        let turns = after - s.since;
                        self.routes.closed += 1;
                        self.routes.closed_turns += turns;
                        self.routes.closed_max = self.routes.closed_max.max(turns);
                        self.spells.remove(&c.id);
                        if now.is_some() {
                            self.routes.switched += 1;
                        }
                    }
                    if let Some(pair) = now {
                        self.routes.begun += 1;
                        self.routes.begun_after_cut += self.last_cut.contains(&c.id) as u32;
                        self.spells.insert(c.id, Spell { pair, since: after });
                    }
                }
            }
            if let Some(e) = &c.route_end {
                if self.ended.get(&c.id) != Some(&e.turn) {
                    self.ended.insert(c.id, e.turn);
                    self.last_cut.remove(&c.id);
                    let r = &mut self.routes;
                    match e.why {
                        Why::Cut => {
                            r.ended_cut += 1;
                            self.last_cut.insert(c.id);
                        }
                        Why::RivalHost => r.ended_rival_host += 1,
                        Why::MarketGone => r.ended_market_gone += 1,
                        Why::Changed => r.ended_changed += 1,
                        Why::Unprofitable => r.ended_unprofitable += 1,
                    }
                }
            }
            if at_200 {
                self.routes.trading_200 += now.is_some() as u32;
                self.routes.full_time_200 += trading::trader(c) as u32;
            }
        }
        if at_200 {
            self.routes.censored_200 = self.spells.len() as u32;
            self.routes.clans_trading = self.walked.len() as u32;
            self.routes.clans_full_time = self.full.len() as u32;
        }
    }

    /// Reads the turn that has just ended.
    pub fn turn(&mut self, w: &World) {
        let after = w.turn - self.pick;
        if after > 200 {
            return;
        }
        self.routes_turn(w, after);
        let at_200 = after == 200;
        for m in w.markets.values() {
            for c in &m.cleared {
                let t = tally(&c.rows);
                let at = at_200 as u32;
                self.scores.trades += t.trades;
                self.scores.trades_200 += t.trades * at;
                self.scores.crossing += t.crossing;
                self.scores.crossing_200 += t.crossing * at;
                self.scores.ware_sellers += t.ware_sellers;
                self.scores.ware_sellers_200 += t.ware_sellers * at;
                self.scores.volume_sold += t.volume_sold;
                self.scores.cross_volume += t.cross_volume;
                let mut volume = [0.0; N];
                for net in c.rows.iter().map(|r| &r.net) {
                    if !(0..N).any(|g| net[g].abs() > MOVED) {
                        continue;
                    }
                    for g in (0..N).filter(|&g| net[g].abs() > MOVED) {
                        self.count[g] += 1.0;
                        self.count_200[g] += at as f64;
                        volume[g] += net[g].max(0.0);
                    }
                }
                for (g, moved) in volume.iter().enumerate() {
                    let worth = moved * c.prices[g];
                    self.worth[g] += worth;
                    self.worth_200[g] += worth * at as f64;
                }
            }
        }
        for u in w.units.values() {
            let end = u.routes.first().map(|r| r.to);
            if u.stall.as_ref().and_then(|s| w.markets.get(&s.market)).is_some_and(|m| Some(m.tile) == end) {
                self.scores.line_at_market += 1;
            }
            let Some(t) = u.traded.as_ref().filter(|t| t.food > 1e-6) else { continue };
            self.scores.unit_turns += 1;
            if u.kind() != UnitKind::Camp {
                continue;
            }
            let own = w.civs.get(&u.civ).map(|c| c.market) == Some(t.market)
                || settle::of(w, u.civ).any(|s| s.market == t.market);
            if own {
                self.scores.army_turns_own += 1;
            } else {
                self.scores.army_turns_foreign += 1;
                self.scores.food_foreign += t.food;
                self.scores.need_foreign += u.eats();
            }
        }
    }

    pub fn scores(&self) -> TradeScores {
        let mut s = self.scores.clone();
        s.routes = self.routes.clone();
        s.goods = (0..N)
            .map(|g| TradeGood {
                good: GOODS[g].to_string(),
                count_200: share(&self.count_200, g),
                worth_200: share(&self.worth_200, g),
                count_watch: share(&self.count, g),
                worth_watch: share(&self.worth, g),
            })
            .collect();
        let largest = |f: fn(&TradeGood) -> f64| {
            s.goods.iter().max_by(|a, b| f(a).total_cmp(&f(b))).map(|g| (f(g), g.good.clone())).unwrap_or_default()
        };
        (s.largest_count_200, s.largest_count_good) = largest(|g| g.count_200);
        (s.largest_worth_200, s.largest_worth_good) = largest(|g| g.worth_200);
        s
    }
}

/// Good `g`'s share of the total of `xs`; 0 with none.
fn share(xs: &[f64; N], g: usize) -> f64 {
    let total: f64 = xs.iter().sum();
    if total > 0.0 {
        xs[g] / total
    } else {
        0.0
    }
}
