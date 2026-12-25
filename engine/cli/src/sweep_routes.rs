//! Routes in the sweep: each map's run read against its no-trade control (`Config.trade` off, from its own world
//! creation, with exchange and lots on and every civ on the AI). Per good: `judge_goods`' mean steps from a store to
//! its nearest source at +200, the map's and the equal-map mean; the crossing shares of `judge_trade`, by count
//! over the watch and at +200; the trading clans, the true full-time traders, the cuts and the reroutes; the distinct
//! stores holding salt or obsidian, the camps carrying obsidian, and the foreign-market army-turns. Beside them the
//! starving clan-turns, Standing, motion, people, capitals fallen and the judge's health. Counts, no verdict.

use engine::data::{GOODS, OBSIDIAN, SALT};
use engine::judge::Scores;
use engine::judge_trade::RouteScores;
use engine::{stats, World};
use serde::Serialize;

use crate::sweep_judge::MapJudged;

/// What one run says of routes and of the goods they carry, summed over its civs and the watch.
#[derive(Clone, Debug, Default, Serialize)]
pub(crate) struct RouteCounts {
    /// Mean steps from a store to its nearest source at +200, for salt and obsidian (0 with no store).
    pub(crate) salt_steps_200: f64,
    pub(crate) obsidian_steps_200: f64,
    /// Trades (the denominator) and those that crossed, over the watch and at +200.
    pub(crate) trades: u32,
    pub(crate) trades_200: u32,
    pub(crate) crossing: u32,
    pub(crate) crossing_200: u32,
    /// Rows that sold salt or obsidian, over the watch and at +200.
    pub(crate) ware_sellers: u32,
    pub(crate) ware_sellers_200: u32,
    /// The salt and obsidian sold over the watch, and the part that traced to another market.
    pub(crate) volume_sold: f64,
    pub(crate) cross_volume: f64,
    pub(crate) routes: RouteScores,
    /// Distinct stores (clans' and civs') holding salt or obsidian at +200.
    pub(crate) stores_either_200: u32,
    /// Civ stores holding salt and obsidian at +200.
    pub(crate) salt_civ_stores_200: u32,
    pub(crate) obsidian_civ_stores_200: u32,
    /// Distinct camps whose pack held obsidian at some turn of the watch, and armies that were ever armed with it.
    pub(crate) camps_carrying_obsidian: u32,
    pub(crate) armies_armed: u32,
    /// Army-turns fed at a market not their civ's own.
    pub(crate) army_turns_foreign: u32,
    /// Starving clan-turns, and clan-turns (`herds`).
    pub(crate) starving: u32,
    pub(crate) clan_turns: u32,
    pub(crate) clans_joined: u32,
    /// Standing at +200 of the civs together, the people at the watch's end, and capitals fallen.
    pub(crate) standing_top_200: Option<f64>,
    pub(crate) people: f64,
    pub(crate) capitals_fallen: u32,
}

/// One map's run and its no-trade control, read as counts.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct MapRoutes {
    pub(crate) size: String,
    pub(crate) seed: u32,
    pub(crate) run: RouteCounts,
    pub(crate) control: RouteCounts,
}

/// The routes read over the maps: the counts summed, and each good's steps as the equal-map mean.
#[derive(Clone, Debug, Default, Serialize)]
pub(crate) struct TotalRoutes {
    pub(crate) run: RouteCounts,
    pub(crate) control: RouteCounts,
    /// Each map's mean steps from a store to its source at +200, averaged over the maps (salt, obsidian).
    pub(crate) run_salt_equal_map: f64,
    pub(crate) run_obsidian_equal_map: f64,
    pub(crate) control_salt_equal_map: f64,
    pub(crate) control_obsidian_equal_map: f64,
    /// Maps that judged, as the equal-map means' denominator.
    pub(crate) maps: u32,
}

/// The tally of one run: the counts `sweep_routes` reads, from its scores and its world at the watch's end.
fn counts_of(s: &Scores, w: &World) -> RouteCounts {
    let t = &s.trade;
    let g = &s.goods;
    let steps = |good: &str| g.goods.iter().find(|x| x.good == good).map_or(0.0, |x| x.mean_steps_200);
    let civ_stores = |good: &str| g.goods.iter().find(|x| x.good == good).map_or(0, |x| x.civ_stores_200);
    let herds = &s.herds.total;
    RouteCounts {
        salt_steps_200: steps(GOODS[SALT]),
        obsidian_steps_200: steps(GOODS[OBSIDIAN]),
        trades: t.trades,
        trades_200: t.trades_200,
        crossing: t.crossing,
        crossing_200: t.crossing_200,
        ware_sellers: t.ware_sellers,
        ware_sellers_200: t.ware_sellers_200,
        volume_sold: t.volume_sold,
        cross_volume: t.cross_volume,
        routes: t.routes.clone(),
        stores_either_200: g.stores_either_200,
        salt_civ_stores_200: civ_stores(GOODS[SALT]),
        obsidian_civ_stores_200: civ_stores(GOODS[OBSIDIAN]),
        camps_carrying_obsidian: g.camps_carrying_obsidian,
        armies_armed: g.armies_armed,
        army_turns_foreign: t.army_turns_foreign,
        starving: herds.herders_starving + herds.others_starving,
        clan_turns: herds.herders_turns + herds.others_turns,
        clans_joined: s.motion.clans_joined,
        standing_top_200: s.standing.top_200,
        people: stats::summary(w).people,
        capitals_fallen: s.end.capitals_fallen,
    }
}

/// One map's run read against its no-trade control. `w` and `control_w` are the worlds the two were scored in.
pub(crate) fn map_routes(
    run: &Scores,
    control: &Scores,
    w: &World,
    control_w: &World,
    size: &str,
    seed: u32,
) -> MapRoutes {
    MapRoutes { size: size.to_string(), seed, run: counts_of(run, w), control: counts_of(control, control_w) }
}

/// Sums one side's counts over the maps. Each good's steps are averaged over the maps; the standing is averaged
/// over the maps that read one.
fn sum_side(maps: &[&RouteCounts]) -> (RouteCounts, f64, f64) {
    let mut t = RouteCounts::default();
    let (mut salt, mut obsidian, mut standing, mut standing_n) = (0.0, 0.0, 0.0, 0u32);
    for r in maps {
        t.trades += r.trades;
        t.trades_200 += r.trades_200;
        t.crossing += r.crossing;
        t.crossing_200 += r.crossing_200;
        t.ware_sellers += r.ware_sellers;
        t.ware_sellers_200 += r.ware_sellers_200;
        t.volume_sold += r.volume_sold;
        t.cross_volume += r.cross_volume;
        t.routes.begun += r.routes.begun;
        t.routes.begun_after_cut += r.routes.begun_after_cut;
        t.routes.switched += r.routes.switched;
        t.routes.ended_cut += r.routes.ended_cut;
        t.routes.ended_rival_host += r.routes.ended_rival_host;
        t.routes.ended_market_gone += r.routes.ended_market_gone;
        t.routes.ended_changed += r.routes.ended_changed;
        t.routes.ended_unprofitable += r.routes.ended_unprofitable;
        t.routes.clans_trading += r.routes.clans_trading;
        t.routes.clans_full_time += r.routes.clans_full_time;
        t.routes.trading_200 += r.routes.trading_200;
        t.routes.full_time_200 += r.routes.full_time_200;
        t.routes.closed += r.routes.closed;
        t.routes.closed_turns += r.routes.closed_turns;
        t.routes.closed_max = t.routes.closed_max.max(r.routes.closed_max);
        t.routes.censored_200 += r.routes.censored_200;
        t.routes.route_turns += r.routes.route_turns;
        t.routes.offer_empty += r.routes.offer_empty;
        t.routes.unsold_turns += r.routes.unsold_turns;
        t.routes.gain_turns += r.routes.gain_turns;
        t.routes.realised += r.routes.realised;
        t.routes.route_days += r.routes.route_days;
        t.stores_either_200 += r.stores_either_200;
        t.salt_civ_stores_200 += r.salt_civ_stores_200;
        t.obsidian_civ_stores_200 += r.obsidian_civ_stores_200;
        t.camps_carrying_obsidian += r.camps_carrying_obsidian;
        t.armies_armed += r.armies_armed;
        t.army_turns_foreign += r.army_turns_foreign;
        t.starving += r.starving;
        t.clan_turns += r.clan_turns;
        t.clans_joined += r.clans_joined;
        t.people += r.people;
        t.capitals_fallen += r.capitals_fallen;
        salt += r.salt_steps_200;
        obsidian += r.obsidian_steps_200;
        if let Some(s) = r.standing_top_200 {
            standing += s;
            standing_n += 1;
        }
    }
    let n = maps.len().max(1) as f64;
    t.standing_top_200 = (standing_n > 0).then(|| standing / f64::from(standing_n));
    t.salt_steps_200 = salt / n;
    t.obsidian_steps_200 = obsidian / n;
    (t, salt / n, obsidian / n)
}

/// The routes read over the judged maps: both sides summed, and the equal-map means of each good's steps.
pub(crate) fn total_routes(maps: &[MapJudged]) -> TotalRoutes {
    let rs: Vec<&MapRoutes> = maps.iter().map(|m| &m.routes_vs_control).collect();
    let runs: Vec<&RouteCounts> = rs.iter().map(|r| &r.run).collect();
    let controls: Vec<&RouteCounts> = rs.iter().map(|r| &r.control).collect();
    let (run, run_salt, run_obsidian) = sum_side(&runs);
    let (control, control_salt, control_obsidian) = sum_side(&controls);
    TotalRoutes {
        run,
        control,
        run_salt_equal_map: run_salt,
        run_obsidian_equal_map: run_obsidian,
        control_salt_equal_map: control_salt,
        control_obsidian_equal_map: control_obsidian,
        maps: maps.len() as u32,
    }
}

/// A share as `n/d = p%`, with a zero denominator shown as `0/0`.
fn share(n: u32, d: u32) -> String {
    if d == 0 {
        "0/0 = n/a".to_string()
    } else {
        format!("{n}/{d} = {:.2}%", 100.0 * f64::from(n) / f64::from(d))
    }
}

/// The counts of one side, one line.
fn side_line(label: &str, r: &RouteCounts) -> String {
    format!(
        "{label}: steps at +200 salt {:.2} obsidian {:.2}; crossing over the watch {} and at +200 {}; ware sellers {} ({} at +200); \
         volume sold {:.1}, crossing {:.1}; trading clans {} (full-time {}; at +200 {} and {}); begun {} (after a cut {}, switched {}); \
         cuts {}, ended by a rival host {}, market gone {}, changed {}, no longer paying {}; closed spells {} ({} turns, longest {}), censored at +200 {}; \
         route-turns {} (offering nothing {}, returning stock unsold {}, gaining food {}; food {:.2} over {:.2} days, {:.3} a day); \
         stores holding salt or obsidian at +200 {} (civ stores: salt {}, obsidian {}); camps carrying obsidian {}, armies armed {}; \
         foreign-market army-turns {}; starving {} of {} clan-turns; clans joined {}; Standing at +200 {}; people {:.0}; capitals fallen {}",
        r.salt_steps_200,
        r.obsidian_steps_200,
        share(r.crossing, r.trades),
        share(r.crossing_200, r.trades_200),
        r.ware_sellers,
        r.ware_sellers_200,
        r.volume_sold,
        r.cross_volume,
        r.routes.clans_trading,
        r.routes.clans_full_time,
        r.routes.trading_200,
        r.routes.full_time_200,
        r.routes.begun,
        r.routes.begun_after_cut,
        r.routes.switched,
        r.routes.ended_cut,
        r.routes.ended_rival_host,
        r.routes.ended_market_gone,
        r.routes.ended_changed,
        r.routes.ended_unprofitable,
        r.routes.closed,
        r.routes.closed_turns,
        r.routes.closed_max,
        r.routes.censored_200,
        r.routes.route_turns,
        r.routes.offer_empty,
        r.routes.unsold_turns,
        r.routes.gain_turns,
        r.routes.realised,
        r.routes.route_days,
        if r.routes.route_days > 0.0 { r.routes.realised / r.routes.route_days } else { 0.0 },
        r.stores_either_200,
        r.salt_civ_stores_200,
        r.obsidian_civ_stores_200,
        r.camps_carrying_obsidian,
        r.armies_armed,
        r.army_turns_foreign,
        r.starving,
        r.clan_turns,
        r.clans_joined,
        r.standing_top_200.map_or("none".to_string(), |s| format!("{s:.3}")),
        r.people,
        r.capitals_fallen,
    )
}

/// The `routes` block of the text: each map's run beside its no-trade control, then the totals with the historic
/// readings of AC3 (2 civ stores, 7 armies, 21 army-turns on main), quoted, not targets.
pub(crate) fn print_routes(maps: &[MapJudged], total: &TotalRoutes) {
    println!("routes (against the no-trade control: Config.trade off, exchange and lots on):");
    for m in maps {
        let r = &m.routes_vs_control;
        println!("  {:<6} seed {:>3}  {}", r.size, r.seed, side_line("trade", &r.run));
        println!("  {:<6} seed {:>3}  {}", r.size, r.seed, side_line("no trade", &r.control));
    }
    println!("  total: {}", side_line("trade", &total.run));
    println!("  total: {}", side_line("no trade", &total.control));
    println!(
        "  equal-map mean steps at +200 over {} maps: salt {:.2} vs {:.2}, obsidian {:.2} vs {:.2} (trade vs no trade)",
        total.maps,
        total.run_salt_equal_map,
        total.control_salt_equal_map,
        total.run_obsidian_equal_map,
        total.control_obsidian_equal_map,
    );
    println!(
        "  historic (AC3, quoted not a target): 2 civ stores hold salt or obsidian, 7 armies carry obsidian, 21 army-turns in 1,400 fed at a foreign market; this sweep's no-trade control holds civ stores with salt {} and obsidian {} at +200, {} armies armed, {} foreign army-turns over the watch",
        total.control.salt_civ_stores_200,
        total.control.obsidian_civ_stores_200,
        total.control.armies_armed,
        total.control.army_turns_foreign,
    );
}
