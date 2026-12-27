//! Each retro map's watched game and three led controls, each read at its own end.
//! The piece uses the planner through `act`, idle gives no order, and Reach guards and claims.
//! Doubt and the gain over idle are read from the led games.

use engine::data::END;
use engine::judge::{rank_changes, rank_of};
use engine::script::Auto;
use engine::{rng, stats, Action, Config, Phase, Why, World};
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

/// One civ on one map: watched, led idle, led by the piece and led by Reach.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct LedGame {
    pub(crate) civ: u32,
    pub(crate) auto: LedRun,
    pub(crate) idle: LedRun,
    pub(crate) ai: LedRun,
    pub(crate) reach: LedRun,
    /// The Reach orders at the pick and the digest after their first end.
    pub(crate) reach_opening: Vec<Action>,
    pub(crate) reach_first_digest: String,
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

/// Read the recorded end, even when the watched world has since run on.
fn read_end(w: &World, civ: u32) -> LedRun {
    let Phase::Over(over) = w.phase else { panic!("a judged game never ended") };
    let seen = &w.standing[..=over.turn as usize];
    let last = seen.last().expect("the pick's Standing");
    LedRun {
        standing: last.get(&civ).copied().unwrap_or(0.0),
        rank: rank_of(last, civ),
        rank_changes: rank_changes(seen, civ),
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
        won: over.winner == civ,
    }
}

#[derive(Clone, Copy)]
enum Controller {
    Auto,
    Idle,
    Reach,
}

/// Each led player receives the same pick, configuration and null draws.
fn led_run(mut w: World, led: u32, controller: Controller, draws: u32) -> (LedRun, Vec<Action>, String) {
    w.act(Action::ChooseCiv { civ: Some(led) }).expect("a civ can be led at the pick");
    for _ in 0..draws {
        rng::rand(&mut w.rng);
    }
    let backstop = END.limit.iter().map(|l| l.1).max().unwrap_or(0) + 10;
    let mut turns = 0;
    let mut opening = Vec::new();
    let mut digest = String::new();
    while !matches!(w.phase, Phase::Over(_)) {
        assert!(turns < backstop, "a led game never ended");
        match controller {
            Controller::Auto => Auto::orders(&mut w),
            Controller::Idle => {}
            Controller::Reach => {
                for action in crate::sweep_reach::orders(&w, led) {
                    if w.act(action.clone()).is_ok() && turns == 0 {
                        opening.push(action);
                    }
                }
            }
        }
        w.act(Action::EndTurn).expect("ending a turn is allowed");
        if turns == 0 && matches!(controller, Controller::Reach) {
            digest = stats::digest(&w);
        }
        turns += 1;
    }
    (read_end(&w, led), opening, digest)
}

/// The three led games per civ, alongside the watched game's recorded end, in civ id order.
pub(crate) fn map_led(config: Config, civs: &[u32], draws: u32, watched: &World) -> Vec<LedGame> {
    let pick = to_pick(config);
    std::thread::scope(|scope| {
        let handles: Vec<_> = civs
            .iter()
            .map(|&civ| {
                let play = |controller| {
                    let w = pick.clone();
                    scope.spawn(move || led_run(w, civ, controller, draws))
                };
                (civ, play(Controller::Auto), play(Controller::Idle), play(Controller::Reach))
            })
            .collect();
        handles
            .into_iter()
            .map(|(civ, auto, idle, reach)| {
                let join =
                    |h: std::thread::ScopedJoinHandle<_>| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e));
                let (auto, _, _) = join(auto);
                let (idle, _, _) = join(idle);
                let (reach, reach_opening, reach_first_digest) = join(reach);
                LedGame { civ, auto, idle, ai: read_end(watched, civ), reach, reach_opening, reach_first_digest }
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
    }
}

/// The led games as text: a line a map, then the totals; with a `floor`, the gain over idle is also read less it.
pub(crate) fn print_led(maps: &[MapJudged], t: &TotalLed, floor: Option<f64>) {
    println!("Standing and place at each game's own end (turns since pick): AI watched, idle led, piece led by planner, Reach led");
    for m in maps {
        for g in &m.led {
            let name = m.names.get(&g.civ).map_or("?", |n| n.as_str());
            let run =
                |r: &LedRun| format!("{:.3} #{} moves {} {} +{}", r.standing, r.rank, r.rank_changes, r.why, r.turn);
            println!(
                "  {:<6} seed {:>3} {name} #{} | AI {} | idle {} | piece {} | Reach {}",
                m.size,
                m.seed,
                g.civ,
                run(&g.ai),
                run(&g.idle),
                run(&g.auto),
                run(&g.reach)
            );
        }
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine::Over;

    #[test]
    fn watched_standing_is_read_at_the_recorded_end() {
        let mut w = World::new(Config::default());
        w.phase = Phase::Over(Over { turn: 1, winner: 7, why: Why::Conquest });
        w.standing = vec![[(7, 0.1), (8, 0.2)].into(), [(7, 0.3), (8, 0.0)].into(), [(7, 0.2), (8, 0.4)].into()];
        let row = read_end(&w, 7);
        assert_eq!((row.standing, row.rank, row.turn), (0.3, 1, 1));
    }
}
