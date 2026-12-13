//! The sweep's led games: each civ of each retro map led by the automatic player (`script::Auto`,
//! the planner through `act`) beside the Reach player (`script::Reach`, the fourth control) and the
//! idle control (the same civ led and given no order), each played to its end, and beside the map's
//! unled run (every civ on the AI). Doubt is read here: whether the led civ's place in Standing
//! changes after the pick, whether games end before the limit, what leading is worth over idling and
//! over the Reach player, and how the led civ's clans moved (`judge_clans`).

use engine::data::END;
use engine::judge::{rank_changes, rank_of};
use engine::judge_clans::{ClanCiv, ClanScores, Clans};
use engine::script::{Auto, Reach};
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
    /// The led civ's clans won, freed, lost and joined after the pick.
    pub(crate) clans: ClanCiv,
}

/// Who leads the civ in a led run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Leader {
    /// The automatic player, the planner.
    Auto,
    /// No order at all.
    Idle,
    /// The Reach player.
    Reach,
}

/// The civ in the map's unled run (every civ on the AI): its Standing and place at that run's end,
/// and its clan motion.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct Unled {
    pub(crate) standing: f64,
    pub(crate) rank: usize,
    pub(crate) clans: ClanCiv,
}

/// One civ led on one map: by the automatic player, by the Reach player and idle, and the same civ
/// in the unled run.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct LedGame {
    pub(crate) civ: u32,
    pub(crate) auto: LedRun,
    pub(crate) idle: LedRun,
    pub(crate) reach: LedRun,
    pub(crate) unled: Unled,
}

/// A control's clan motion summed over the games' led civs.
#[derive(Clone, Debug, Default, Serialize)]
pub(crate) struct ClanSum {
    pub(crate) won: u32,
    pub(crate) freed: u32,
    pub(crate) lost: u32,
    pub(crate) gift: u32,
    pub(crate) trade: u32,
}

impl ClanSum {
    fn of<'a>(all: impl Iterator<Item = &'a ClanCiv>) -> ClanSum {
        all.fold(ClanSum::default(), |s, c| ClanSum {
            won: s.won + c.won,
            freed: s.freed + c.freed,
            lost: s.lost + c.lost,
            gift: s.gift + c.gift,
            trade: s.trade + c.trade,
        })
    }

    fn text(&self) -> String {
        format!("won {} freed {} lost {} gift {} trade {}", self.won, self.freed, self.lost, self.gift, self.trade)
    }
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
    /// The Reach player's doubt, ends, wins and Standing at the end, as the played civ's.
    pub(crate) reach_rank_changed: u32,
    pub(crate) reach_rank_changes: u32,
    pub(crate) reach_lead_changes: u32,
    pub(crate) reach_early: u32,
    pub(crate) reach_fell: u32,
    pub(crate) reach_won: u32,
    pub(crate) reach_standing: f64,
    /// The unled civ's Standing at the end of the map's unled run, mean over the games.
    pub(crate) unled_standing: f64,
    /// The Reach player's lead over the AI-led civ, mean over the games, and the games it ended above it.
    pub(crate) reach_over_auto: f64,
    pub(crate) reach_ahead_of_auto: u32,
    /// The led civ's clan motion, summed, for each leader and in the unled run.
    pub(crate) clans_auto: ClanSum,
    pub(crate) clans_reach: ClanSum,
    pub(crate) clans_idle: ClanSum,
    pub(crate) clans_unled: ClanSum,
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

/// One led run of `config` with civ `led`, led by `who`. `draws` extra rolls of the world's rng are
/// taken after the pick (the null's difference).
fn led_run(config: Config, led: u32, who: Leader, draws: u32) -> LedRun {
    let mut w = to_pick(config);
    w.act(Action::ChooseCiv { civ: Some(led) }).expect("a civ can be led at the pick");
    for _ in 0..draws {
        rng::rand(&mut w.rng);
    }
    let mut clans = Clans::pick(&w);
    let backstop = END.limit.iter().map(|l| l.1).max().unwrap_or(0) + 10;
    let mut turns = 0;
    let over = loop {
        if let Phase::Over(o) = w.phase {
            break o;
        }
        assert!(turns < backstop, "a led game never ended");
        match who {
            Leader::Auto => Auto::orders(&mut w),
            Leader::Reach => Reach::orders(&mut w),
            Leader::Idle => {}
        }
        w.act(Action::EndTurn).expect("ending a turn is allowed");
        turns += 1;
    };
    clans.turn(&w);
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
        clans: clans.scores().of(led),
    }
}

/// Each civ in the map's unled run `w` (played past its end), its clan motion read from `clans`.
fn unled(w: &World, civ: u32, clans: &ClanScores) -> Unled {
    let end = match w.phase {
        Phase::Over(o) => o.turn as usize,
        _ => w.standing.len() - 1,
    };
    let last = &w.standing[end.min(w.standing.len() - 1)];
    Unled { standing: last.get(&civ).copied().unwrap_or(0.0), rank: rank_of(last, civ), clans: clans.of(civ) }
}

/// The led games of one map: each civ in id order, led by the planner, by the Reach player and idle,
/// all at once, beside the map's unled run `w` and its clan motion `clans`.
pub(crate) fn map_led(config: Config, civs: &[u32], draws: u32, w: &World, clans: &ClanScores) -> Vec<LedGame> {
    let runs: Vec<[LedRun; 3]> = std::thread::scope(|scope| {
        let handles: Vec<_> = civs
            .iter()
            .map(|&c| {
                [Leader::Auto, Leader::Idle, Leader::Reach]
                    .map(|who| scope.spawn(move || led_run(config, c, who, draws)))
            })
            .collect();
        handles.into_iter().map(|hs| hs.map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))).collect()
    });
    civs.iter()
        .zip(runs)
        .map(|(&civ, [auto, idle, reach])| LedGame { civ, auto, idle, reach, unled: unled(w, civ, clans) })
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
        unled_standing: avg(|g| g.unled.standing),
        reach_over_auto: avg(|g| g.reach.standing - g.auto.standing),
        reach_ahead_of_auto: count(|g| g.reach.standing > g.auto.standing),
        clans_auto: ClanSum::of(all.iter().map(|g| &g.auto.clans)),
        clans_reach: ClanSum::of(all.iter().map(|g| &g.reach.clans)),
        clans_idle: ClanSum::of(all.iter().map(|g| &g.idle.clans)),
        clans_unled: ClanSum::of(all.iter().map(|g| &g.unled.clans)),
    }
}

/// The led games as text: a row a civ (Standing and place at the end for Reach, the AI-led game,
/// idle and the unled game), a clan motion line a map, then the totals; with a `floor`, the gain over
/// idle is also read less it.
pub(crate) fn print_led(maps: &[MapJudged], t: &TotalLed, floor: Option<f64>) {
    println!("led games (each civ led by the Reach player, by the planner and idle, beside the unled game, every civ on the AI):");
    println!(
        "  {:<6} {:>4}  {:<6} {:>14} {:>14} {:>14} {:>14}",
        "map", "seed", "civ", "reach", "ai-led", "idle", "unled"
    );
    let cell = |s: f64, r: usize| format!("{:.3} #{r}", s);
    for m in maps {
        for g in &m.led {
            let name = m.names.get(&g.civ).map_or("?", |n| n.as_str());
            println!(
                "  {:<6} {:>4}  {:<6} {:>14} {:>14} {:>14} {:>14}   ({} +{} / {} +{} / {} +{}; moves {} / {} / {})",
                m.size,
                m.seed,
                name,
                cell(g.reach.standing, g.reach.rank),
                cell(g.auto.standing, g.auto.rank),
                cell(g.idle.standing, g.idle.rank),
                cell(g.unled.standing, g.unled.rank),
                g.reach.why,
                g.reach.turn,
                g.auto.why,
                g.auto.turn,
                g.idle.why,
                g.idle.turn,
                g.reach.rank_changes,
                g.auto.rank_changes,
                g.idle.rank_changes,
            );
        }
    }
    println!("clan motion of the led civs (reach / ai-led / idle / unled), summed over the map's civs:");
    for m in maps {
        let sum = |f: fn(&LedGame) -> &ClanCiv| ClanSum::of(m.led.iter().map(f)).text();
        println!(
            "  {:<6} seed {:>3}  {} / {} / {} / {}",
            m.size,
            m.seed,
            sum(|g| &g.reach.clans),
            sum(|g| &g.auto.clans),
            sum(|g| &g.idle.clans),
            sum(|g| &g.unled.clans)
        );
    }
    println!(
        "  doubt: the led civ's place changed in {} of {} games ({} changes; reach {} games, {}; idle {} games, {}); lead changes {} (reach {}, idle {})",
        t.rank_changed,
        t.games,
        t.rank_changes,
        t.reach_rank_changed,
        t.reach_rank_changes,
        t.idle_rank_changed,
        t.idle_rank_changes,
        t.lead_changes,
        t.reach_lead_changes,
        t.idle_lead_changes
    );
    println!(
        "  ends: before the limit {} of {} ({} by the led civ's fall); reach {} ({} by its fall); idle {} ({} by its fall); won {} (reach {}, idle {})",
        t.early, t.games, t.fell, t.reach_early, t.reach_fell, t.idle_early, t.idle_fell, t.won, t.reach_won, t.idle_won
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
        "  reach: Standing at the end {:.4} (unled {:.4}); lead over the AI-led civ {:+.4}, ahead of it in {} of {}",
        t.reach_standing, t.unled_standing, t.reach_over_auto, t.reach_ahead_of_auto, t.games
    );
    println!(
        "  clan motion, summed (reach / ai-led / idle / unled): {} / {} / {} / {}",
        t.clans_reach.text(),
        t.clans_auto.text(),
        t.clans_idle.text(),
        t.clans_unled.text()
    );
}
