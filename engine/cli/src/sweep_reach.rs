//! The historical Reach player (`relay/retro/m5/game/reach.py`) as a native judge control: a led civ
//! that raises a warrior while its capital's army is small and sends the connected claim. It reads the
//! position once a turn, before its orders, as the text script read the text view; it gives no march,
//! no gift and reads nothing a player cannot.

use engine::data::REACH;
use engine::outlook;
use engine::script::Auto;
use engine::units::{self, UnitKind};
use engine::{Action, Order, World};

/// One order Reach sent: what it was, and whether the engine accepted it.
#[derive(Clone, Debug)]
pub(crate) struct Sent {
    pub(crate) action: Action,
    pub(crate) accepted: bool,
}

/// What one view of the text front end offered the Reach script: the people at the capital when an army
/// is on it (the view prints `held by your army, N warriors` only then), the legal warrior raise into an
/// army (the capital's first, else another's), the legal warrior raise into a new army at the capital,
/// and the connected claim (offered only while the current claim is itself legal).
#[derive(Clone, Debug)]
struct View {
    guard: Option<f64>,
    into: Option<Action>,
    new: Option<Action>,
    claim: Option<Action>,
}

impl View {
    fn read(w: &World, me: u32) -> View {
        let capital = w.civs[&me].capital;
        let raise = |into: Option<u32>| Action::Order {
            civ: me,
            order: Order::Raise { n: 1, kind: UnitKind::Camp, fighter: Default::default(), into, at: None },
        };
        let legal = |a: Action| w.validate(&a).is_ok().then_some(a);
        let camps: Vec<&units::Unit> = w.units.values().filter(|u| u.civ == me && u.kind() == UnitKind::Camp).collect();
        let (home, away): (Vec<_>, Vec<_>) = camps.into_iter().partition(|u| u.home == capital);
        let current = Action::Order { civ: me, order: Order::Claim { tiles: w.civs[&me].claim.clone() } };
        let claim = w.validate(&current).ok().and_then(|()| {
            let (_, tiles) = outlook::claim_order(w, me)?;
            Some(Action::Order { civ: me, order: Order::Claim { tiles } })
        });
        View {
            // The view prints the guard to one decimal, and the script reads that number.
            guard: (outlook::guard(w, me) > 0.0)
                .then(|| format!("{:.1}", outlook::guard(w, me)).parse().unwrap_or(0.0)),
            into: home.into_iter().chain(away).find_map(|u| legal(raise(Some(u.id)))),
            new: legal(raise(None)),
            claim,
        }
    }
}

/// The Reach player. The text script searched its previous call's whole output for each fact and took
/// the first view that held it: the views of the previous turn (its start, and after each accepted
/// order) and the one the end of the turn printed. Each turn so reads its facts from `views`, the
/// previous turn's views followed by this turn's starting position (the first turn's alone), then gives
/// the raise, if the people at the capital it first found are under the guard, and the claim.
#[derive(Default)]
pub(crate) struct Reach {
    /// The views the last turn printed before its end: its start and one after each order accepted.
    views: Vec<View>,
}

impl Reach {
    /// Gives the led civ's Reach orders for this turn, the raise first and the claim second, and leaves
    /// the turn to the caller. Nothing before the pick, when watching, or after the end. The engine
    /// refuses an order the world no longer allows, as the text front end did.
    pub(crate) fn orders(&mut self, w: &mut World) -> Vec<Sent> {
        let (engine::Phase::Main, Some(me)) = (w.phase, w.player) else { return Vec::new() };
        let now = View::read(w, me);
        let mut seen = std::mem::take(&mut self.views);
        seen.push(now.clone());
        let first = |f: &dyn Fn(&View) -> Option<Action>| seen.iter().find_map(f);
        let guard = seen.iter().find_map(|v| v.guard).unwrap_or(0.0);
        let raise = (guard < REACH.guard).then(|| first(&|v| v.into.clone()).or_else(|| first(&|v| v.new.clone())));
        let plan: Vec<Action> = raise.flatten().into_iter().chain(first(&|v| v.claim.clone())).collect();
        self.views = vec![now];
        plan.into_iter()
            .map(|action| {
                let accepted = w.act(action.clone()).is_ok();
                if accepted {
                    self.views.push(View::read(w, me));
                }
                Sent { action, accepted }
            })
            .collect()
    }
}

/// How near a rival army makes one of the civ's homes threatened, in steps (a reading, not a rule).
const THREAT_STEPS: i32 = 4;
/// The homes the trace lists a sample.
const HOMES_LISTED: usize = 8;

/// The home facts of a sample: the civ's own non-capital homes a rival army is within `THREAT_STEPS` of,
/// and the other clans' non-capital homes with the civ's nearest army (or its capital) and the nearest
/// rival army, `competing` when the rival is as near.
fn homes(w: &World, me: u32) -> serde_json::Value {
    use engine::land::steps;
    use serde_json::json;
    let capitals: Vec<usize> = w.civs.values().map(|c| c.capital).collect();
    let camps = |mine: bool| -> Vec<&units::Unit> {
        w.units.values().filter(|u| (u.civ == me) == mine && u.kind() == UnitKind::Camp && u.people > 0.0).collect()
    };
    let (mine, rivals) = (camps(true), camps(false));
    let capital = w.civs[&me].capital;
    let near = |from: &[&units::Unit], home: usize| from.iter().map(|u| (steps(w, u.home, home), u.civ, u.id)).min();
    let mut threatened = Vec::new();
    let mut open = Vec::new();
    for k in w.clans.values().filter(|k| k.people > 0.0 && !capitals.contains(&k.home)) {
        if k.civ == Some(me) {
            if let Some((s, civ, army)) = near(&rivals, k.home).filter(|r| r.0 <= THREAT_STEPS) {
                threatened.push(json!({"clan": k.id, "home": k.home, "people": k.people, "rivalCiv": civ, "rivalArmy": army, "steps": s}));
            }
        } else {
            let mine_steps = near(&mine, k.home).map_or_else(|| steps(w, capital, k.home), |m| m.0);
            let rival = near(&rivals, k.home);
            open.push((
                mine_steps,
                json!({"clan": k.id, "home": k.home, "people": k.people, "civ": k.civ,
                    "mySteps": mine_steps, "rivalCiv": rival.map(|r| r.1), "rivalSteps": rival.map(|r| r.0),
                    "competing": rival.is_some_and(|r| r.0 <= mine_steps)}),
            ));
        }
    }
    open.sort_by_key(|o| o.0);
    json!({"threatenedOwn": threatened, "nearestOthers": open.into_iter().take(HOMES_LISTED).map(|o| o.1).collect::<Vec<_>>()})
}

/// What a turn's new events did to `me`'s clans: wins and frees by its armies, its own clans freed or
/// taken, its armies fought.
fn deeds(w: &World, since: usize, me: u32) -> serde_json::Value {
    use engine::{events::By, EventKind as K};
    use serde_json::json;
    let new = &w.events[since.min(w.events.len())..];
    let list = |f: &dyn Fn(&engine::Event) -> bool| -> Vec<serde_json::Value> {
        new.iter()
            .filter(|e| f(e))
            .map(|e| json!({"clan": e.clan, "civ": e.civ, "other": e.other, "unit": e.unit}))
            .collect()
    };
    json!({
        "won": list(&|e| e.kind == K::ClanJoined && e.civ == Some(me) && e.by == Some(By::Army)),
        "freed": list(&|e| e.kind == K::ClanFreed && e.other == Some(me)),
        "ownFreed": list(&|e| e.kind == K::ClanFreed && e.civ == Some(me)),
        "ownJoinedOther": list(&|e| e.kind == K::ClanJoined && e.civ != Some(me) && e.by == Some(By::Army)),
        "otherJoined": list(&|e| e.kind == K::ClanJoined && e.civ == Some(me) && e.by != Some(By::Army)),
        "left": list(&|e| e.kind == K::ClanLeft && e.civ == Some(me)),
        "fights": new.iter().filter(|e| matches!(e.kind, K::Skirmish | K::Retreated | K::ArmySurrendered | K::CapitalFell) && (e.civ == Some(me) || e.other == Some(me))).count(),
    })
}

/// One turn's record: the orders it gave, its armies and reasons, the Standing and place, the people,
/// and (at a sample) the homes.
fn record(
    w: &World,
    me: u32,
    n: u32,
    orders: Vec<serde_json::Value>,
    sample: bool,
    watch: &[u32],
) -> serde_json::Value {
    use serde_json::json;
    let st = engine::stats::standing(w);
    let armies: Vec<_> = w
        .units
        .values()
        .filter(|u| u.civ == me && u.kind() == UnitKind::Camp)
        .map(|u| {
            let reason = w.notes.get(&u.id).and_then(|n| n.last()).map(|n| n.text.clone());
            // What the planner said this turn, with each reason: the planner's clan choices are read here.
            let said: Vec<String> = w.notes.get(&u.id).map_or(Vec::new(), |n| {
                n.iter().filter(|n| n.turn == w.turn).map(|n| n.text.clone()).collect()
            });
            json!({"id": u.id, "at": u.home, "people": u.people, "dest": u.camp().and_then(|c| c.dest), "reason": reason, "said": said})
        })
        .collect();
    let (people, all) = engine::stats::standing_people(w);
    let mut r = json!({
        "n": n, "turn": w.turn, "orders": orders, "armies": armies,
        "standing": st.get(&me), "rank": engine::judge::rank_of(&st, me),
        "peopleAligned": people.get(&me), "peopleAll": all, "peopleByCiv": people,
    });
    if sample {
        r["homes"] = homes(w, me);
    }
    // The clans a fork follows: whose they are, who freed them, where they live and how many.
    r["clans"] = serde_json::Value::Object(
        watch
            .iter()
            .filter_map(|id| w.clans.get(id))
            .map(|c| {
                let v = json!({"civ": c.civ, "freedBy": engine::allegiance::freed_by(w, c.id), "home": c.home, "people": c.people});
                (c.id.to_string(), v)
            })
            .collect(),
    );
    r
}

/// A player's pressure, by the legal orders alone: raise a warrior a turn into the army (a new army at the
/// capital the first time) until it has `people`, then march it to `tile` and let it stand there.
fn press_orders(w: &mut World, me: u32, people: f64, tile: usize) {
    let army = units::camp(w, me).map(|u| (u.id, u.people, u.home, u.dest()));
    let raise = |into: Option<u32>| Action::Order {
        civ: me,
        order: Order::Raise { n: 1, kind: UnitKind::Camp, fighter: Default::default(), into, at: None },
    };
    match army {
        Some((id, p, home, dest)) if p + 1e-9 >= people => {
            if home != tile && dest != Some(tile) {
                let _ = w.act(Action::Order { civ: me, order: Order::Move { unit: id, to: tile } });
            }
        }
        Some((id, ..)) => {
            let _ = w.act(raise(Some(id)));
        }
        None => {
            let _ = w.act(raise(None));
        }
    }
}

/// `sweep --trace-reach`: one civ of one map led by a control for a bounded number of turns, a JSON line a
/// turn: its orders (as the actions a replay sends), armies and their reasons, wins, frees and losses,
/// people, Standing and place, and every `--sample` turns the homes it competes for and defends. A line of
/// the last turn adds the replay check. `--save-at T,...` writes the save at those turns to
/// `OUT.t<T>.json` (a game `play --game` resumes), `--out FILE` the lines (else stdout).
pub(crate) fn trace(args: &[String]) -> Result<(), String> {
    use crate::sweep_led::Control;
    let (mut size, mut seed, mut civ, mut control, mut turns, mut sample) =
        ("small".to_string(), 2u32, 1u32, Control::Reach, 120u32, 10u32);
    let (mut out, mut save_at): (Option<String>, Vec<u32>) = (None, Vec::new());
    // A fork of the piece's clan play from turn `fork_at` on: what the planner does there (`units::Control`).
    let (mut fork_at, mut fork, mut easel) = (0u32, engine::units::Control::default(), false);
    let mut press: Option<(f64, usize)> = None;
    let mut yields = false;
    let mut watch: Vec<u32> = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = |name: &str| it.next().cloned().ok_or(format!("{name} needs a value"));
        match a.as_str() {
            "--trace-reach" => {}
            "--size" => size = val("--size")?,
            "--seed" => seed = val("--seed")?.parse().map_err(|_| "--seed needs a number")?,
            "--civ" => civ = val("--civ")?.parse().map_err(|_| "--civ needs a number (1-based, id order)")?,
            "--turns" => turns = val("--turns")?.parse().map_err(|_| "--turns needs a number")?,
            "--sample" => sample = val("--sample")?.parse().map_err(|_| "--sample needs a number")?,
            "--out" => out = Some(val("--out")?),
            "--save-at" => {
                save_at = val("--save-at")?
                    .split(',')
                    .map(|t| t.parse().map_err(|_| "--save-at needs turns".to_string()))
                    .collect::<Result<_, _>>()?
            }
            "--fork-at" => fork_at = val("--fork-at")?.parse().map_err(|_| "--fork-at needs a turn past the pick")?,
            "--no-clans" => fork.clans = false,
            "--easel" => easel = true,
            "--yield" => yields = true,
            "--watch" => {
                watch = val("--watch")?
                    .split(',')
                    .map(|c| c.trim_start_matches('#').parse().map_err(|_| "--watch needs clan ids".to_string()))
                    .collect::<Result<_, _>>()?
            }
            "--press" => {
                let v = val("--press")?;
                let (n, t) = v.split_once(':').ok_or("--press needs PEOPLE:TILE")?;
                press = Some((
                    n.parse().map_err(|_| "--press needs PEOPLE:TILE")?,
                    t.parse().map_err(|_| "--press needs PEOPLE:TILE")?,
                ));
            }
            "--no-defend" => fork.defend = false,
            "--skip-clans" => {
                fork.skip = val("--skip-clans")?
                    .split(',')
                    .map(|c| c.trim_start_matches('#').parse().map_err(|_| "--skip-clans needs clan ids".to_string()))
                    .collect::<Result<_, _>>()?
            }
            "--control" => {
                control = match val("--control")?.as_str() {
                    "reach" => Control::Reach,
                    "piece" | "auto" => Control::Auto,
                    "idle" => Control::Idle,
                    c => return Err(format!("--control: reach, piece or idle, not {c}")),
                }
            }
            a => return Err(format!("--trace-reach: unknown {a}")),
        }
    }
    let radius = crate::size(&size)?;
    let config = engine::Config { seed, radius, clans: !easel, defend: !yields, ..engine::Config::default() };
    let mut w = crate::retro::to_pick(config);
    let id = w.civs.keys().copied().nth(civ as usize - 1).ok_or("--civ: no such civ")?;
    w.act(engine::Action::ChooseCiv { civ: Some(id) }).map_err(|e| e.to_string())?;
    let mut reach = Reach::default();
    let mut lines = Vec::new();
    let mut n = 0;
    let mut check = None;
    while n < turns && !matches!(w.phase, engine::Phase::Over(_)) {
        let (log, since) = (w.log.len(), w.events.len());
        let mut sent = Vec::new();
        match control {
            Control::Idle => {
                if let Some((people, tile)) = press {
                    press_orders(&mut w, id, people, tile);
                }
            }
            Control::Auto if n >= fork_at => Auto::orders_by(&mut w, &fork),
            Control::Auto => Auto::orders(&mut w),
            Control::Reach => sent = reach.orders(&mut w),
        }
        let acted: Vec<serde_json::Value> = if control == Control::Reach {
            sent.iter().map(|s| serde_json::json!({"action": s.action, "accepted": s.accepted})).collect()
        } else {
            w.log[log..].iter().map(|a| serde_json::json!({"action": a, "accepted": true})).collect()
        };
        let mut r = record(&w, id, n, acted, n % sample == 0, &watch);
        w.act(engine::Action::EndTurn).map_err(|e| e.to_string())?;
        r["deeds"] = deeds(&w, since, id);
        // The other civs' armies after this end, with what the planner said for them in the turn that ended.
        r["others"] = serde_json::Value::Array(
            w.units
                .values()
                .filter(|u| u.civ != id && u.kind() == UnitKind::Camp)
                .map(|u| {
                    let said: Vec<String> = w.notes.get(&u.id).map_or(Vec::new(), |n| {
                        n.iter().filter(|n| n.turn + 1 == w.turn).map(|n| n.text.clone()).collect()
                    });
                    serde_json::json!({"civ": u.civ, "id": u.id, "at": u.home, "people": u.people,
                        "dest": u.camp().and_then(|c| c.dest), "said": said})
                })
                .collect(),
        );
        n += 1;
        if save_at.contains(&n) {
            let path = format!("{}.t{n}.json", out.as_deref().unwrap_or("trace"));
            std::fs::write(&path, serde_json::to_string(&w.save()).expect("a save serialises"))
                .map_err(|e| format!("{path}: {e}"))?;
            r["saved"] = serde_json::json!(path);
        }
        lines.push(r);
    }
    // The replay check: the save replays to the same world.
    let again = World::replay(&w.save())?;
    check = check.or(Some(serde_json::json!({
        "turnsPlayed": n, "ended": matches!(w.phase, engine::Phase::Over(_)),
        "digest": engine::stats::digest(&w), "replayDigest": engine::stats::digest(&again),
        "digestsAgree": engine::stats::digest(&w) == engine::stats::digest(&again),
        "finalStanding": engine::stats::standing(&w).get(&id),
        "finalPeople": {"aligned": engine::stats::standing_people(&w).0.get(&id), "all": engine::stats::standing_people(&w).1},
        "finalRank": engine::judge::rank_of(&engine::stats::standing(&w), id),
        "over": match w.phase { engine::Phase::Over(o) => serde_json::to_value(o).ok(), _ => None },
    })));
    lines.push(
        serde_json::json!({"check": check, "size": size, "seed": seed, "civ": id, "control": format!("{control:?}")}),
    );
    let text: String = lines.iter().map(|l| l.to_string() + "\n").collect();
    match out {
        Some(p) => std::fs::write(&p, text).map_err(|e| format!("{p}: {e}")),
        None => {
            print!("{text}");
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine::{Config, Phase};

    /// Small 2, Red from the pick: the Reach opening raises one warrior into a new army at the capital,
    /// then sends the connected claim (the current tiles and `claim_to`'s path, sorted, 307 among them);
    /// the next turn the raise goes into that army; at four people at the capital it raises no more.
    #[test]
    fn the_opening_raises_then_claims_and_the_guard_is_four() {
        let mut w =
            crate::retro::to_pick(Config { seed: 2, radius: crate::size("small").unwrap(), ..Config::default() });
        let me = *w.civs.keys().next().unwrap();
        w.act(Action::ChooseCiv { civ: Some(me) }).unwrap();
        let before = w.civs[&me].claim.clone();
        let mut reach = Reach::default();
        let sent = reach.orders(&mut w);
        assert_eq!(sent.len(), 2, "{sent:?}");
        assert!(sent.iter().all(|s| s.accepted), "{sent:?}");
        let Action::Order { order: Order::Raise { n: 1, into: None, at: None, .. }, .. } = &sent[0].action else {
            panic!("the raise comes first, into a new army: {:?}", sent[0]);
        };
        let Action::Order { order: Order::Claim { tiles }, .. } = &sent[1].action else { panic!("then the claim") };
        assert!(tiles.contains(&307), "the connected path reaches 307");
        assert!(before.iter().all(|t| tiles.contains(t)), "it keeps the current claim");
        assert!(tiles.windows(2).all(|p| p[0] < p[1]), "sorted, each once");
        w.act(Action::EndTurn).unwrap();
        let army = engine::units::camp(&w, me).expect("the raised army").id;
        // The script found the army in the view the previous turn's raise printed: the warrior joins it.
        let again = reach.orders(&mut w);
        let Action::Order { order: Order::Raise { into, .. }, .. } = &again[0].action else { panic!("{again:?}") };
        assert_eq!(*into, Some(army), "the next warrior joins the capital's army");
        w.act(Action::EndTurn).unwrap();
        while outlook::guard(&w, me) < REACH.guard && matches!(w.phase, Phase::Main) {
            reach.orders(&mut w);
            w.act(Action::EndTurn).unwrap();
        }
        let guard = outlook::guard(&w, me);
        assert!(guard >= REACH.guard, "{guard}");
        // The first guard the script found may be last turn's, so one raise more can follow; then none.
        for _ in 0..2 {
            reach.orders(&mut w);
            w.act(Action::EndTurn).unwrap();
        }
        let n = w.log.len();
        reach.orders(&mut w);
        assert!(
            w.log[n..].iter().all(|a| !matches!(a, Action::Order { order: Order::Raise { .. }, .. })),
            "no raise at the guard"
        );
    }
}
