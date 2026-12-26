//! Each retro civ's Standing at the recorded end: watched AI, led idle, led planner
//! (`script::Auto`) and led Reach. Doubt is read from the led games' changes of place.

use engine::data::END;
use engine::judge::{rank_changes, rank_of};
use engine::script::Auto;
use engine::{rng, Action, Config, Phase, Why, World};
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

/// Four independently observed endings for one map and civ. The AI column shares the watched game.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct LedGame {
    pub(crate) civ: u32,
    pub(crate) auto: LedRun,
    pub(crate) idle: LedRun,
    pub(crate) ai: LedRun,
    pub(crate) reach: LedRun,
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

/// One led run of `config` with civ `led`, playing the supplied controller.
/// `draws` extra rolls of the world's rng are taken after the pick (the null's difference).
fn led_run(config: Config, led: u32, orders: fn(&mut World), draws: u32) -> LedRun {
    let mut w = to_pick(config);
    w.act(Action::ChooseCiv { civ: Some(led) }).expect("a civ can be led at the pick");
    for _ in 0..draws {
        rng::rand(&mut w.rng);
    }
    let backstop = END.limit.iter().map(|l| l.1).max().unwrap_or(0) + 10;
    let mut turns = 0;
    while !matches!(w.phase, Phase::Over(_)) {
        assert!(turns < backstop, "a led game never ended");
        orders(&mut w);
        w.act(Action::EndTurn).expect("ending a turn is allowed");
        turns += 1;
    }
    end_run(&w, led)
}

/// Read the recorded end, even when the watched world has played beyond it.
fn end_run(w: &World, led: u32) -> LedRun {
    let Phase::Over(over) = w.phase else { panic!("a judged game has ended") };
    let seen = &w.standing[..=over.turn as usize];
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

/// The three led games for each civ in ID order, beside the watched end.
pub(crate) fn map_led(config: Config, civs: &[u32], draws: u32, watched: &World) -> Vec<LedGame> {
    let runs: Vec<(LedRun, LedRun, LedRun)> = std::thread::scope(|scope| {
        let handles: Vec<_> = civs
            .iter()
            .map(|&c| {
                (
                    scope.spawn(move || led_run(config, c, Auto::orders, draws)),
                    scope.spawn(move || led_run(config, c, |_| {}, draws)),
                    scope.spawn(move || led_run(config, c, crate::sweep_reach::orders, draws)),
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
        .map(|(&civ, (auto, idle, reach))| LedGame { civ, auto, idle, reach, ai: end_run(watched, civ) })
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
    }
}

/// The led games as text: a line per civ, then the totals; with a `floor`, the gain over idle is also read less it.
pub(crate) fn print_led(maps: &[MapJudged], t: &TotalLed, floor: Option<f64>) {
    println!("Standing and place at each game’s recorded end (+turns from pick): AI | idle | piece | Reach");
    for m in maps {
        let games: Vec<String> = m
            .led
            .iter()
            .map(|g| {
                let name = m.names.get(&g.civ).map_or("?", |n| n.as_str());
                let run = |r: &LedRun| {
                    format!("{:.3} #{} moves {} {} +{}", r.standing, r.rank, r.rank_changes, r.why, r.turn)
                };
                format!("{name} {} | {} | {} | {}", run(&g.ai), run(&g.idle), run(&g.auto), run(&g.reach))
            })
            .collect();
        for game in games {
            println!("  {:<6} seed {:>3}  {}", m.size, m.seed, game);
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
