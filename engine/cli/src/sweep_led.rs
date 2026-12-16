//! The sweep's led games: each civ of each retro map led by the automatic player (`script::Auto`,
//! the planner through `act`), by the historical Reach player (`sweep_reach.rs`) and idle (given no
//! order), each played to its own end, beside the watched all-AI game of the same map read at its
//! recorded end. Doubt is read here: whether the led civ's place in Standing changes after the pick,
//! whether games end before the limit, and what leading is worth over idling.

use engine::data::END;
use engine::judge::{rank_changes, rank_of};
use engine::script::Auto;
use engine::{rng, Action, Config, Phase, Why, World};
use serde::{Deserialize, Serialize};

use crate::retro::to_pick;
use crate::sweep_judge::{mean, MapJudged};
use crate::sweep_reach;

/// One led run, read at its end.
#[derive(Clone, Debug, Serialize, Deserialize)]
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

/// One civ in the watched all-AI game of the map, read at that game's recorded end: the turn its `Over`
/// came (the frozen end, not the +200 sample, which can fall after the result or before the limit).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct AiRun {
    pub(crate) standing: f64,
    pub(crate) rank: usize,
    /// How the watched game ended and the turns after the pick it did.
    pub(crate) why: String,
    pub(crate) turn: u32,
    pub(crate) won: bool,
}

/// One civ on one map, four ways, each at its own end: watched on the AI (`ai`), led by the automatic
/// player (`auto`, the piece's), led idle (`idle`) and led by the Reach player (`reach`).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct LedGame {
    pub(crate) civ: u32,
    /// The civ's name, so the rows read without the map.
    pub(crate) name: String,
    pub(crate) ai: AiRun,
    pub(crate) auto: LedRun,
    pub(crate) idle: LedRun,
    pub(crate) reach: LedRun,
}

/// Who gives a led civ's orders.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Control {
    Idle,
    Auto,
    Reach,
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
    /// The watched all-AI game's mean Standing at its end, and the Reach player's counts and means.
    pub(crate) ai_standing: f64,
    pub(crate) reach_standing: f64,
    pub(crate) reach_over_idle: f64,
    pub(crate) reach_ahead_of_idle: u32,
    pub(crate) reach_rank_changed: u32,
    pub(crate) reach_early: u32,
    pub(crate) reach_fell: u32,
    pub(crate) reach_won: u32,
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

/// One led run of `config` with civ `led`, given orders by `control`. `draws` extra rolls of the
/// world's rng are taken after the pick (the null's difference).
pub(crate) fn led_run(config: Config, led: u32, control: Control, draws: u32) -> LedRun {
    let mut w = to_pick(config);
    w.act(Action::ChooseCiv { civ: Some(led) }).expect("a civ can be led at the pick");
    for _ in 0..draws {
        rng::rand(&mut w.rng);
    }
    let mut reach = sweep_reach::Reach::default();
    let backstop = END.limit.iter().map(|l| l.1).max().unwrap_or(0) + 10;
    let mut turns = 0;
    let over = loop {
        if let Phase::Over(o) = w.phase {
            break o;
        }
        assert!(turns < backstop, "a led game never ended");
        match control {
            Control::Idle => {}
            Control::Auto => Auto::orders(&mut w),
            Control::Reach => {
                reach.orders(&mut w);
            }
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

/// The watched game's end for `civ`: its Standing and place at the frozen end (`Over.turn`), where the
/// world's Standing history holds the turn the game was decided, however far the watch ran on.
fn ai_run(watched: &World, civ: u32) -> AiRun {
    let Phase::Over(over) = watched.phase else { panic!("the watched game was never over") };
    let at = over.turn as usize;
    assert!(at < watched.standing.len(), "the watched game's Standing stops before its end");
    let last = &watched.standing[at];
    AiRun {
        standing: last.get(&civ).copied().unwrap_or(0.0),
        rank: rank_of(last, civ),
        why: match over.why {
            Why::Conquest => "conquest",
            Why::Limit => "limit",
            Why::Fell { .. } => "fell",
        }
        .to_string(),
        turn: over.turn,
        won: over.winner == civ,
    }
}

/// The led games of one map: each civ in id order, led by the planner, by Reach and idle, all at once,
/// and read in the `watched` all-AI game of the same map.
pub(crate) fn map_led(config: Config, civs: &[u32], draws: u32, watched: &World) -> Vec<LedGame> {
    let runs: Vec<[LedRun; 3]> = std::thread::scope(|scope| {
        let handles: Vec<_> = civs
            .iter()
            .map(|&c| {
                [Control::Auto, Control::Idle, Control::Reach]
                    .map(|k| scope.spawn(move || led_run(config, c, k, draws)))
            })
            .collect();
        handles.into_iter().map(|hs| hs.map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))).collect()
    });
    civs.iter()
        .zip(runs)
        .map(|(&civ, [auto, idle, reach])| LedGame {
            civ,
            name: watched.civs[&civ].name.clone(),
            ai: ai_run(watched, civ),
            auto,
            idle,
            reach,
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
        ai_standing: avg(|g| g.ai.standing),
        reach_standing: avg(|g| g.reach.standing),
        reach_over_idle: avg(|g| g.reach.standing - g.idle.standing),
        reach_ahead_of_idle: count(|g| g.reach.standing > g.idle.standing),
        reach_rank_changed: count(|g| g.reach.rank_changes > 0),
        reach_early: count(|g| g.reach.early),
        reach_fell: count(|g| g.reach.fell),
        reach_won: count(|g| g.reach.won),
    }
}

/// The led games as text: a line a map, then the totals; with a `floor`, the gain over idle is also read less it.
pub(crate) fn print_led(maps: &[MapJudged], t: &TotalLed, floor: Option<f64>) {
    println!("led games (each civ led by the planner, beside the same civ led and idle):");
    for m in maps {
        let games: Vec<String> = m
            .led
            .iter()
            .map(|g| {
                let name = m.names.get(&g.civ).map_or("?", |n| n.as_str());
                let run = |r: &LedRun| {
                    format!("{:.3} #{} moves {} {} +{}", r.standing, r.rank, r.rank_changes, r.why, r.turn)
                };
                format!("{name} {} (idle {})", run(&g.auto), run(&g.idle))
            })
            .collect();
        println!("  {:<6} seed {:>3}  {}", m.size, m.seed, games.join("; "));
    }
    print_four_ways(maps);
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
        "  reach: Standing at the end {:.4} (AI {:.4}), gain over idle {:+.4}; ahead of idle in {} of {}; place changed in {}; before the limit {} ({} by its fall); won {}",
        t.reach_standing, t.ai_standing, t.reach_over_idle, t.reach_ahead_of_idle, t.games, t.reach_rank_changed, t.reach_early, t.reach_fell, t.reach_won
    );
    println!(
        "  leading: Standing at the end {:.4} against idle {:.4}, gain {:+.4}{read}; ahead of its idle self in {} of {}",
        t.standing, t.idle_standing, t.over_idle, t.ahead_of_idle, t.games
    );
}

/// One map's led games, as a saved sweep's JSON holds them (`maps[]`).
#[derive(Debug, Deserialize)]
pub(crate) struct MapRows {
    pub(crate) size: String,
    pub(crate) seed: u32,
    pub(crate) led: Vec<LedGame>,
}

/// Every civ of every map in id order, four ways: Standing and place at each source's own end, with the
/// horizon beside it (`+turns` after the pick and how it ended).
pub(crate) fn four_ways(maps: &[MapRows]) -> Vec<String> {
    let mut out = vec![
        "four ways (Standing #place at each game's own end, +turns and how it ended; AI is the watched all-AI game):"
            .to_string(),
    ];
    for m in maps {
        for g in &m.led {
            let led = |r: &LedRun| format!("{:.3} #{} +{} {}", r.standing, r.rank, r.turn, r.why);
            out.push(format!(
                "  {:<6} seed {:>3} civ {} {:<8} AI {:.3} #{} +{} {} | idle {} | piece {} | Reach {}",
                m.size,
                m.seed,
                g.civ,
                g.name,
                g.ai.standing,
                g.ai.rank,
                g.ai.turn,
                g.ai.why,
                led(&g.idle),
                led(&g.auto),
                led(&g.reach),
            ));
        }
    }
    out
}

fn print_four_ways(maps: &[MapJudged]) {
    let rows: Vec<MapRows> =
        maps.iter().map(|m| MapRows { size: m.size.clone(), seed: m.seed, led: m.led.clone() }).collect();
    for line in four_ways(&rows) {
        println!("{line}");
    }
}

/// `sweep --four-ways FILE`: the four-way rows of a saved `sweep --judge --json` report, in the text the
/// sweep prints them in.
pub(crate) fn print_saved(path: &str) -> Result<(), String> {
    #[derive(Deserialize)]
    struct Saved {
        maps: Vec<MapRows>,
    }
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    let saved: Saved = serde_json::from_str(&text).map_err(|e| format!("{path}: {e}"))?;
    for line in four_ways(&saved.maps) {
        println!("{line}");
    }
    Ok(())
}
