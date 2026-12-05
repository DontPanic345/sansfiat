//! The sweep's led games: each civ of each retro map led by the automatic player (`script::Auto`,
//! the planner through `act`) beside the idle control (the same civ led and given no order), each
//! played to its end. Doubt is read here: whether the led civ's place in Standing changes after the
//! pick, whether games end before the limit, and what leading is worth over idling.

use std::collections::BTreeMap;

use engine::data::END;
use engine::events::EventKind;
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
    /// Tiles the other civs won by fighting, by the end (their `army.taken`).
    pub(crate) taken: u32,
    /// Claimed tiles the led civ lost to a rival's unit (`ClaimTaken`), in all and by each taker.
    pub(crate) claims_lost: u32,
    pub(crate) claims_lost_by: BTreeMap<u32, u32>,
}

/// Who leads a civ in a run: the planner (`Auto`), the M5 Reach script (`Reach`), or nobody (idle).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Player {
    Idle,
    Planner,
    Reach,
}

/// The watched world's Standing at its own end (`standing[over.turn]` of the base world, the same for
/// every civ on the map): the civ's Standing, its place and that turn.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct Watched {
    pub(crate) standing: f64,
    pub(crate) rank: usize,
    pub(crate) turn: u32,
}

/// One civ led on one map: by the automatic player, by the Reach script, and idle; and the watched
/// world at the Reach run's end.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct LedGame {
    pub(crate) civ: u32,
    pub(crate) auto: LedRun,
    pub(crate) idle: LedRun,
    pub(crate) reach: LedRun,
    pub(crate) watched: Watched,
}

/// The led games over the maps.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct TotalLed {
    pub(crate) games: u32,
    /// Games in which the led civ's place changed after the pick, and the changes in all.
    pub(crate) rank_changed: u32,
    pub(crate) rank_changes: u32,
    pub(crate) idle_rank_changed: u32,
    pub(crate) idle_rank_changes: u32,
    pub(crate) lead_changes: u32,
    pub(crate) idle_lead_changes: u32,
    /// Games over before the limit, and those the led civ's fall ended.
    pub(crate) early: u32,
    pub(crate) fell: u32,
    pub(crate) idle_early: u32,
    pub(crate) idle_fell: u32,
    /// Games the led civ won.
    pub(crate) won: u32,
    pub(crate) idle_won: u32,
    /// The led civ's Standing at the end, mean over the games, played and idle, and the games the
    /// played civ ended above its idle self.
    pub(crate) standing: f64,
    pub(crate) idle_standing: f64,
    pub(crate) over_idle: f64,
    pub(crate) ahead_of_idle: u32,
    /// The Reach script's runs: the same counts as the planner's, its Standing at the end, the watched
    /// world's Standing at that end, the rival tiles won by fighting, and the claimed tiles lost.
    pub(crate) reach_rank_changed: u32,
    pub(crate) reach_rank_changes: u32,
    pub(crate) reach_lead_changes: u32,
    pub(crate) reach_early: u32,
    pub(crate) reach_fell: u32,
    pub(crate) reach_won: u32,
    pub(crate) reach_standing: f64,
    pub(crate) reach_taken: u32,
    pub(crate) reach_claims_lost: u32,
    pub(crate) reach_claims_lost_by: BTreeMap<u32, u32>,
    pub(crate) watched_standing: f64,
    pub(crate) watched_first: u32,
}

/// The lead's changes over `standing`, as `judge::Watch` counts them: the first place changes hands
/// only to a civ ahead by more than the margin, which `rank_changes` of the leader reads as its fall.
fn lead_changes(standing: &[std::collections::BTreeMap<u32, f64>]) -> u32 {
    let Some(first) = standing.first() else { return 0 };
    let margin = engine::data::JUDGE.lead_margin;
    let top = |s: &std::collections::BTreeMap<u32, f64>| {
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

/// One led run of `config` with civ `led`, played by `player`. `draws` extra rolls of the world's rng
/// are taken after the pick (the null's difference).
fn led_run(config: Config, led: u32, player: Player, draws: u32) -> LedRun {
    let mut w = to_pick(config);
    w.act(Action::ChooseCiv { civ: Some(led) }).expect("a civ can be led at the pick");
    for _ in 0..draws {
        rng::rand(&mut w.rng);
    }
    let backstop = END.limit.iter().map(|l| l.1).max().unwrap_or(0) + 10;
    let mut turns = 0;
    let mut reach = Reach::default();
    let over = loop {
        if let Phase::Over(o) = w.phase {
            break o;
        }
        assert!(turns < backstop, "a led game never ended");
        match player {
            Player::Planner => Auto::orders(&mut w),
            Player::Reach => reach.orders(&mut w),
            Player::Idle => {}
        }
        w.act(Action::EndTurn).expect("ending a turn is allowed");
        turns += 1;
    };
    let seen = &w.standing[..=(over.turn as usize).min(w.standing.len() - 1)];
    let last = seen.last().expect("the pick's Standing");
    let mut claims_lost_by: BTreeMap<u32, u32> = BTreeMap::new();
    for e in w.events.iter().filter(|e| matches!(e.kind, EventKind::ClaimTaken) && e.civ == Some(led)) {
        if let Some(by) = e.other.filter(|&o| o != led) {
            *claims_lost_by.entry(by).or_insert(0) += e.amount.unwrap_or(0.0) as u32;
        }
    }
    LedRun {
        taken: w.civs.iter().filter(|(&id, _)| id != led).map(|(_, c)| c.army.taken).sum(),
        claims_lost: claims_lost_by.values().sum(),
        claims_lost_by,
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

/// The watched world's Standing at `end` (an index of its `standing`), and `civ`'s place in it.
fn watched_at(standing: &[BTreeMap<u32, f64>], civ: u32, end: u32) -> Watched {
    let s = &standing[(end as usize).min(standing.len() - 1)];
    Watched { standing: s.get(&civ).copied().unwrap_or(0.0), rank: rank_of(s, civ), turn: end }
}

/// The led games of one map: each civ in id order, played by the planner, by the Reach script and
/// idle, all at once. Each civ's watched result is the base world's Standing at its end `watched_end`,
/// from `watched` (the base world's standing by turn), not the led run's own end.
pub(crate) fn map_led(
    config: Config,
    civs: &[u32],
    draws: u32,
    watched: &[BTreeMap<u32, f64>],
    watched_end: u32,
) -> Vec<LedGame> {
    let runs: Vec<(LedRun, LedRun, LedRun)> = std::thread::scope(|scope| {
        let handles: Vec<_> = civs
            .iter()
            .map(|&c| {
                (
                    scope.spawn(move || led_run(config, c, Player::Planner, draws)),
                    scope.spawn(move || led_run(config, c, Player::Idle, draws)),
                    scope.spawn(move || led_run(config, c, Player::Reach, draws)),
                )
            })
            .collect();
        handles
            .into_iter()
            .map(|(a, i, r)| {
                let join = |h: std::thread::ScopedJoinHandle<LedRun>| {
                    h.join().unwrap_or_else(|e| std::panic::resume_unwind(e))
                };
                (join(a), join(i), join(r))
            })
            .collect()
    });
    civs.iter()
        .zip(runs)
        .map(|(&civ, (auto, idle, reach))| {
            let watched = watched_at(watched, civ, watched_end);
            LedGame { civ, auto, idle, reach, watched }
        })
        .collect()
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
        idle_rank_changes: sum(|g| g.idle.rank_changes),
        lead_changes: sum(|g| g.auto.lead_changes),
        idle_lead_changes: sum(|g| g.idle.lead_changes),
        early: count(|g| g.auto.early),
        fell: count(|g| g.auto.fell),
        idle_early: count(|g| g.idle.early),
        idle_fell: count(|g| g.idle.fell),
        won: count(|g| g.auto.won),
        idle_won: count(|g| g.idle.won),
        standing: avg(|g| g.auto.standing),
        idle_standing: avg(|g| g.idle.standing),
        over_idle: avg(|g| g.auto.standing - g.idle.standing),
        ahead_of_idle: count(|g| g.auto.standing > g.idle.standing),
        reach_rank_changed: count(|g| g.reach.rank_changes > 0),
        reach_rank_changes: sum(|g| g.reach.rank_changes),
        reach_lead_changes: sum(|g| g.reach.lead_changes),
        reach_early: count(|g| g.reach.early),
        reach_fell: count(|g| g.reach.fell),
        reach_won: count(|g| g.reach.won),
        reach_standing: avg(|g| g.reach.standing),
        reach_taken: sum(|g| g.reach.taken),
        reach_claims_lost: sum(|g| g.reach.claims_lost),
        reach_claims_lost_by: all.iter().fold(BTreeMap::new(), |mut m, g| {
            for (&by, &n) in &g.reach.claims_lost_by {
                *m.entry(by).or_insert(0) += n;
            }
            m
        }),
        watched_standing: avg(|g| g.watched.standing),
        watched_first: count(|g| g.watched.rank == 1),
    }
}

/// One civ's led row as text: its Standing, place, the moves in its place and how the run ended, for
/// the planner, the Reach script and idle, and the watched world at the Reach run's end.
pub(crate) fn led_row(name: &str, g: &LedGame) -> String {
    let run = |r: &LedRun| format!("{:.3} #{} moves {} {} +{}", r.standing, r.rank, r.rank_changes, r.why, r.turn);
    format!(
        "{name} {} (idle {}) reach {} watched {:.3} #{} at +{}",
        run(&g.auto),
        run(&g.idle),
        run(&g.reach),
        g.watched.standing,
        g.watched.rank,
        g.watched.turn
    )
}

/// The led games as text: a line a map, then the totals; with a `floor`, the gain over idle is also read less it.
pub(crate) fn print_led(maps: &[MapJudged], t: &TotalLed, floor: Option<f64>) {
    println!(
        "led games (each civ led by the planner, by the Reach script, idle, and the watched world at Reach's end):"
    );
    for m in maps {
        let games: Vec<String> =
            m.led.iter().map(|g| led_row(m.names.get(&g.civ).map_or("?", |n| n.as_str()), g)).collect();
        println!("  {:<6} seed {:>3}  {}", m.size, m.seed, games.join("; "));
    }
    println!(
        "  doubt: the led civ's place changed in {} of {} games ({} changes; idle {} games, {}); lead changes {} (idle {})",
        t.rank_changed, t.games, t.rank_changes, t.idle_rank_changed, t.idle_rank_changes, t.lead_changes, t.idle_lead_changes
    );
    println!(
        "  ends: before the limit {} of {} ({} by the led civ's fall); idle {} ({} by its fall); won {} (idle {})",
        t.early, t.games, t.fell, t.idle_early, t.idle_fell, t.won, t.idle_won
    );
    let read = match floor {
        Some(f) => format!(", less the floor {f:.4} reads {:+.4}", t.over_idle - f),
        None => String::new(),
    };
    println!(
        "  leading: Standing at the end {:.4} against idle {:.4}, gain {:+.4}{read}; ahead of its idle self in {} of {}",
        t.standing, t.idle_standing, t.over_idle, t.ahead_of_idle, t.games
    );
    println!(
        "  reach: place changed in {} of {} games ({} changes; lead changes {}); before the limit {}, fell {}, won {}; Standing {:.4}; rival tiles taken by fighting {}; claimed tiles lost {}",
        t.reach_rank_changed,
        t.games,
        t.reach_rank_changes,
        t.reach_lead_changes,
        t.reach_early,
        t.reach_fell,
        t.reach_won,
        t.reach_standing,
        t.reach_taken,
        t.reach_claims_lost
    );
    println!(
        "  watched at Reach's end: Standing {:.4}, first in {} of {}",
        t.watched_standing, t.watched_first, t.games
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(standing: f64, rank: usize, turn: u32) -> LedRun {
        LedRun {
            standing,
            rank,
            rank_changes: 0,
            lead_changes: 0,
            why: "conquest".to_string(),
            turn,
            early: true,
            fell: false,
            won: rank == 1,
            taken: 0,
            claims_lost: 0,
            claims_lost_by: BTreeMap::new(),
        }
    }

    /// The small 6 Red row as the measured games read it (`probes.md`): the watched world at its own
    /// end, conquest +35, is 23.74% and first.
    #[test]
    fn a_row_reads_the_watched_result_at_the_watched_end() {
        let g = LedGame {
            civ: 1,
            auto: run(0.5755, 1, 200),
            idle: run(0.0, 4, 4),
            reach: run(0.4997, 1, 35),
            watched: Watched { standing: 0.2374, rank: 1, turn: 35 },
        };
        assert_eq!(
            led_row("Red", &g),
            "Red 0.576 #1 moves 0 conquest +200 (idle 0.000 #4 moves 0 conquest +4) reach 0.500 #1 moves 0 conquest +35 \
             watched 0.237 #1 at +35"
        );
    }
}
