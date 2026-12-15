//! `sansfiat reach`: the judge's Reach player (`sweep_reach`) leads one civ for some turns, and the
//! front is read each turn: the orders it gave, homes where armies of two civs stand, own homes a
//! rival army stands on, the armies' reasons, and what the allegiance step did.

use std::fs;

use engine::allegiance;
use engine::events::EventKind;
use engine::units::UnitKind;
use engine::{stats, Action, Config, Phase, World};

use crate::retro::to_pick;
use crate::size;
use crate::sweep_reach;
use crate::USAGE;

/// The front of civ `me` now, as one line.
fn front(w: &World, me: u32) -> String {
    let at = allegiance::presence(w);
    let cap = w.civs[&me].capital;
    let list = |v: Vec<String>| if v.is_empty() { "-".to_string() } else { v.join(",") };
    let contested: Vec<String> = at
        .iter()
        .filter(|(&t, cs)| t != cap && cs.len() > 1 && cs.contains(&me))
        .map(|(t, cs)| format!("{t}[{}]", cs.iter().map(u32::to_string).collect::<Vec<_>>().join("v")))
        .collect();
    let threatened: Vec<String> = w
        .clans
        .values()
        .filter(|k| k.civ == Some(me) && k.people > 0.0)
        .filter(|k| at.get(&k.home).is_some_and(|cs| cs.iter().any(|&o| o != me)))
        .map(|k| format!("#{}@{}", k.id, k.home))
        .collect();
    let armies: Vec<String> = w
        .units
        .values()
        .filter(|u| u.civ == me && u.kind() == UnitKind::Camp)
        .map(|u| {
            let why = w.notes.get(&u.id).and_then(|n| n.last()).map_or(String::new(), |n| format!(" \"{}\"", n.text));
            format!("#{}@{}:{:.1}{why}", u.id, u.home, u.people)
        })
        .collect();
    let s = stats::summary(w);
    format!(
        "contested non-capital homes {} | own homes with a rival army {} | armies {} | world people {:.0}",
        list(contested),
        list(threatened),
        list(armies),
        s.people
    )
}

pub(crate) fn reach(args: &[String]) -> Result<(), String> {
    let (mut seed, mut radius, mut civ, mut turns, mut save, mut trace) =
        (2u32, size("small")?, 1u32, 60u32, None, false);
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        if flag == "--trace" {
            trace = true;
            continue;
        }
        let value = it.next().ok_or(format!("{flag} needs a value\n{USAGE}"))?;
        let bad = |_| format!("{flag}: not a number: {value}");
        match flag.as_str() {
            "--seed" => seed = value.parse().map_err(bad)?,
            "--size" => radius = size(value)?,
            "--civ" => civ = value.parse().map_err(bad)?,
            "--turns" => turns = value.parse().map_err(bad)?,
            "--save" => save = Some(value.clone()),
            _ => return Err(format!("unknown flag {flag}\n{USAGE}")),
        }
    }
    let mut w = to_pick(Config { seed, radius, ..Config::default() });
    let ids: Vec<u32> = w.civs.keys().copied().collect();
    let me = *ids.get((civ as usize).wrapping_sub(1)).ok_or(format!("--civ {civ}: there are {} civs", ids.len()))?;
    w.act(Action::ChooseCiv { civ: Some(me) })?;
    let pick = w.turn;
    println!("civ {civ} = #{me} {} on radius {radius} seed {seed}; pick at turn {pick}", w.civs[&me].name);
    let mut seen = w.events.len();
    for _ in 0..turns {
        if matches!(w.phase, Phase::Over(_)) {
            break;
        }
        let before = format!("+{} {}", w.turn - pick, front(&w, me));
        let given = sweep_reach::orders(&mut w, me);
        for o in &given {
            println!("{}", serde_json::to_string(o).expect("an order serialises"));
        }
        println!("end");
        w.act(Action::EndTurn)?;
        if trace {
            println!("# {before}");
            for e in &w.events[seen..] {
                let mine = e.civ == Some(me) || e.other == Some(me);
                let war = matches!(
                    e.kind,
                    EventKind::ClanFreed
                        | EventKind::CapitalFell
                        | EventKind::ArmySurrendered
                        | EventKind::ClaimTaken
                        | EventKind::Skirmish
                        | EventKind::Retreated
                ) || (e.kind == EventKind::ClanJoined && e.by.is_some());
                if war && (mine || e.kind != EventKind::ClanJoined) {
                    println!(
                        "#   +{} {:?} clan {:?} civ {:?} other {:?} by {:?} at {}",
                        e.turn - pick,
                        e.kind,
                        e.clan,
                        e.civ,
                        e.other,
                        e.by,
                        e.tile
                    );
                }
            }
        }
        seen = w.events.len();
    }
    println!(
        "end: turn +{}, Standing {:.4}, phase {:?}",
        w.turn - pick,
        w.standing.last().and_then(|s| s.get(&me)).copied().unwrap_or(0.0),
        w.phase
    );
    if let Some(path) = save {
        fs::write(&path, serde_json::to_string(&w.save()).unwrap()).map_err(|e| format!("{path}: {e}"))?;
    }
    Ok(())
}
