//! The sweep's led games: each civ of each retro map led by the automatic player (`script::Auto`,
//! the planner through `act`) beside the idle control (the same civ led and given no order), each
//! played to its end, alongside the Reach player. Doubt is read here: whether the led civ's place in Standing changes after the
//! pick, whether games end before the limit, and what leading is worth over idling.

use std::collections::BTreeMap;

use engine::data::END;
use engine::judge::{rank_changes, rank_of};
use engine::script::{Auto, Reach};
use engine::{rng, Action, Config, Phase, Why};
use serde::Serialize;

use crate::retro::to_pick;
use crate::sweep_judge::{mean, MapJudged};

/// One led run, read at its end.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct LedRun {
    /// The led civ's Standing and place at the end.
    pub(crate) standing: f64,
    pub(crate) rank: usize,
    /// How often its place changed after the pick (`judge::rank_changes`), and the game's lead.
    pub(crate) rank_changes: u32,
    pub(crate) lead_changes: u32,
    /// How it ended: `limit`, `conquest` or `fell`, and the turns after the pick.
    pub(crate) why: String,
    pub(crate) turn: u32,
    pub(crate) early: bool,
    /// The led civ's capital fell.
    pub(crate) fell: bool,
    /// The led civ won.
    pub(crate) won: bool,
}

/// The civ's Standing and place in the all-AI game at its end.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct Unled {
    standing: f64,
    rank: usize,
}

/// One civ's results in the four runs on the map.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct LedGame {
    pub(crate) civ: u32,
    pub(crate) auto: LedRun,
    pub(crate) idle: LedRun,
    pub(crate) reach: LedRun,
    pub(crate) unled: Unled,
}

/// The led games over the maps.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct TotalLed {
    pub(crate) games: u32,
    /// Games in which the led civ's place changed after the pick, and the changes in all.
    pub(crate) rank_changed: u32,
    pub(crate) rank_changes: u32,
    pub(crate) idle_rank_changed: u32,
    pub(crate) reach_rank_changed: u32,
    pub(crate) idle_rank_changes: u32,
    pub(crate) reach_rank_changes: u32,
    pub(crate) lead_changes: u32,
    pub(crate) idle_lead_changes: u32,
    pub(crate) reach_lead_changes: u32,
    /// Games over before the limit, and those the led civ's fall ended.
    pub(crate) early: u32,
    pub(crate) fell: u32,
    pub(crate) idle_early: u32,
    pub(crate) reach_early: u32,
    pub(crate) idle_fell: u32,
    pub(crate) reach_fell: u32,
    /// Games the led civ won.
    pub(crate) won: u32,
    pub(crate) idle_won: u32,
    pub(crate) reach_won: u32,
    /// The led civ's Standing at the end, mean over the games, played and idle, and the games the
    /// played civ ended above its idle self.
    pub(crate) standing: f64,
    pub(crate) idle_standing: f64,
    pub(crate) reach_standing: f64,
    pub(crate) over_idle: f64,
    pub(crate) reach_over_auto: f64,
    pub(crate) ahead_of_idle: u32,
}

/// The lead's changes over `standing`, as `judge::Watch` counts them: the first place changes hands
/// only to a civ ahead by more than the margin, which `rank_changes` of the leader reads as its fall.
fn lead_changes(standing: &[BTreeMap<u32, f64>]) -> u32 {
    let Some(first) = standing.first() else { return 0 };
    let margin = engine::data::JUDGE.lead_margin;
    let top = |s: &BTreeMap<u32, f64>| {
        s.iter()
            .fold(None, |b: Option<(u32, f64)>, (&k, &v)| if b.is_none_or(|(_, bv)| v > bv) { Some((k, v)) } else { b })
    };
    let Some((mut leader, _)) = top(first) else { return 0 };
    let mut changes = 0;
    for s in &standing[1..] {
        if let Some((k, v)) = top(s) {
            if k != leader && v > s.get(&leader).copied().unwrap_or(0.0) + margin {
                leader = k;
                changes += 1;
            }
        }
    }
    changes
}

enum Leader {
    Auto,
    Idle,
    Reach,
}

/// One run of `config` with civ `led` given orders by `leader`.
/// `draws` extra rolls of the world's rng are taken after the pick (the null's difference).
fn led_run(config: Config, led: u32, leader: Leader, draws: u32) -> LedRun {
    let mut w = to_pick(config);
    w.act(Action::ChooseCiv { civ: Some(led) }).expect("a civ can be led at the pick");
    for _ in 0..draws {
        rng::rand(&mut w.rng);
    }
    let backstop = END.limit.iter().map(|l| l.1).max().unwrap_or(0) + 10;
    let mut turns = 0;
    let over = loop {
        if let Phase::Over(o) = w.phase {
            break o;
        }
        assert!(turns < backstop, "a led game never ended");
        match leader {
            Leader::Auto => Auto::orders(&mut w),
            Leader::Idle => {}
            Leader::Reach => Reach::orders(&mut w),
        }
        w.act(Action::EndTurn).expect("ending a turn is allowed");
        turns += 1;
    };
    let seen = &w.standing[..=(over.turn as usize).min(w.standing.len() - 1)];
    let last = seen.last().expect("the pick's Standing");
    LedRun {
        standing: last.get(&led).copied().unwrap_or(0.0),
        rank: rank_of(last, led),
        rank_changes: rank_changes(seen, led),
        lead_changes: lead_changes(seen),
        why: match over.why {
            Why::Conquest => "conquest",
            Why::Limit => "limit",
            Why::Fell { .. } => "fell",
        }
        .to_string(),
        turn: over.turn,
        early: over.why != Why::Limit,
        fell: matches!(over.why, Why::Fell { .. }),
        won: over.winner == led,
    }
}

/// The led games of one map, all at once, with the unled game's Standing at its end.
pub(crate) fn map_led(config: Config, civs: &[u32], draws: u32, unled: &BTreeMap<u32, f64>) -> Vec<LedGame> {
    std::thread::scope(|scope| {
        let handles: Vec<_> = civs
            .iter()
            .map(|&c| {
                (
                    c,
                    scope.spawn(move || led_run(config, c, Leader::Auto, draws)),
                    scope.spawn(move || led_run(config, c, Leader::Idle, draws)),
                    scope.spawn(move || led_run(config, c, Leader::Reach, draws)),
                )
            })
            .collect();
        handles
            .into_iter()
            .map(|(civ, auto, idle, reach)| {
                let join = |h: std::thread::ScopedJoinHandle<LedRun>| {
                    h.join().unwrap_or_else(|e| std::panic::resume_unwind(e))
                };
                LedGame {
                    civ,
                    auto: join(auto),
                    idle: join(idle),
                    reach: join(reach),
                    unled: Unled { standing: unled.get(&civ).copied().unwrap_or(0.0), rank: rank_of(unled, civ) },
                }
            })
            .collect()
    })
}

/// The led games over `maps`.
pub(crate) fn total_led(maps: &[MapJudged]) -> TotalLed {
    let all: Vec<&LedGame> = maps.iter().flat_map(|m| &m.led).collect();
    let count = |f: fn(&LedGame) -> bool| all.iter().filter(|g| f(g)).count() as u32;
    let sum = |f: fn(&LedGame) -> u32| all.iter().map(|g| f(g)).sum::<u32>();
    let avg = |f: fn(&LedGame) -> f64| mean(&all.iter().map(|g| f(g)).collect::<Vec<_>>());
    TotalLed {
        games: all.len() as u32,
        rank_changed: count(|g| g.auto.rank_changes > 0),
        rank_changes: sum(|g| g.auto.rank_changes),
        idle_rank_changed: count(|g| g.idle.rank_changes > 0),
        reach_rank_changed: count(|g| g.reach.rank_changes > 0),
        idle_rank_changes: sum(|g| g.idle.rank_changes),
        reach_rank_changes: sum(|g| g.reach.rank_changes),
        lead_changes: sum(|g| g.auto.lead_changes),
        idle_lead_changes: sum(|g| g.idle.lead_changes),
        reach_lead_changes: sum(|g| g.reach.lead_changes),
        early: count(|g| g.auto.early),
        fell: count(|g| g.auto.fell),
        idle_early: count(|g| g.idle.early),
        reach_early: count(|g| g.reach.early),
        idle_fell: count(|g| g.idle.fell),
        reach_fell: count(|g| g.reach.fell),
        won: count(|g| g.auto.won),
        idle_won: count(|g| g.idle.won),
        reach_won: count(|g| g.reach.won),
        standing: avg(|g| g.auto.standing),
        idle_standing: avg(|g| g.idle.standing),
        reach_standing: avg(|g| g.reach.standing),
        reach_over_auto: avg(|g| g.reach.standing - g.auto.standing),
        over_idle: avg(|g| g.auto.standing - g.idle.standing),
        ahead_of_idle: count(|g| g.auto.standing > g.idle.standing),
    }
}

/// The four runs per civ, then the led totals.
pub(crate) fn print_led(maps: &[MapJudged], t: &TotalLed, floor: Option<f64>) {
    println!("led games (Standing and place at the end)");
    println!("  {:<24} {:<14} {:<14} {:<14} Unled", "Map and civ", "Reach", "AI-led", "Idle");
    for m in maps {
        for g in &m.led {
            let name = m.names.get(&g.civ).map_or("?", |n| n.as_str());
            let label = format!("{} seed {} {name}", m.size, m.seed);
            let run = |standing, rank| format!("{standing:.3} #{rank}");
            println!(
                "  {label:<24} {:<14} {:<14} {:<14} {}",
                run(g.reach.standing, g.reach.rank),
                run(g.auto.standing, g.auto.rank),
                run(g.idle.standing, g.idle.rank),
                run(g.unled.standing, g.unled.rank),
            );
        }
    }
    println!("  doubt (AI-led / idle / Reach), over {} games each: place changed in {} / {} / {}, changes {} / {} / {}, lead changes {} / {} / {}",
        t.games, t.rank_changed, t.idle_rank_changed, t.reach_rank_changed,
        t.rank_changes, t.idle_rank_changes, t.reach_rank_changes,
        t.lead_changes, t.idle_lead_changes, t.reach_lead_changes,
    );
    println!(
        "  ends (AI-led / idle / Reach): early {} / {} / {}, fell {} / {} / {}, won {} / {} / {}",
        t.early, t.idle_early, t.reach_early, t.fell, t.idle_fell, t.reach_fell, t.won, t.idle_won, t.reach_won,
    );
    println!("  Reach: Standing at the end {:.4}, lead over AI-led {:+.4}", t.reach_standing, t.reach_over_auto);
    let read = match floor {
        Some(f) => format!(", less the floor {f:.4} reads {:+.4}", t.over_idle - f),
        None => String::new(),
    };
    println!(
        "  leading: Standing at the end {:.4} against idle {:.4}, gain {:+.4}{read}; ahead of its idle self in {} of {}",
        t.standing, t.idle_standing, t.over_idle, t.ahead_of_idle, t.games
    );
}
