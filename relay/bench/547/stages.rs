// The #547 benchmark's staged strategy trials. grade.py copies it into an arm's
// `engine/core/examples/` and runs it on the worlds `stages.py` writes, so the arm's own AI plays
// civ A. Civ B is led and moves only as this runner orders it.
//
// Each trial runs twice. The reference run turns the AI off and scripts the choice: in a take, A's
// army marches on the 9-people home; in a defence, A does nothing while B marches. It fixes the
// deadline: the reference's win (or loss) plus `SLACK` turns, so the deadline keeps the arm's own
// rule's pace. The slack is four because the AI gives its first orders a turn or two after a
// scripted march would: #547's merge wins the 9 at turn 4 where the script wins it at turn 1 or 2. A reference that never wins or loses the home leaves the trial unplayable, and it scores
// nothing. The AI run turns the AI on for A with the same orders for B.
//
// cargo run --release -p engine --example bench547stages -- DIR
//
// It prints one line of JSON per trial, then one with the take and defend counts out of 4.

use engine::stage_test::{Run, StageTest};
use engine::world::Action;
use engine::{units, Order, World};
use serde_json::json;

const LIMIT: u32 = 14;
const SLACK: u32 = 4;

fn civs(w: &World) -> (u32, u32) {
    let mut ids: Vec<u32> = w.civs.keys().copied().collect();
    ids.sort();
    // The stage founds A first, so A has the lower id.
    (ids[0], ids[1])
}

fn owner(w: &World, clan: u32) -> Option<Option<u32>> {
    w.clans.get(&clan).map(|c| c.civ)
}

fn home(w: &World, clan: u32) -> Option<usize> {
    w.clans.get(&clan).map(|c| c.home)
}

fn army_on(w: &World, civ: u32, tile: usize) -> bool {
    w.units.values().any(|u| u.civ == civ && u.camp().is_some() && u.people > 1e-9 && u.home == tile)
}

// B's camp marches on `to`, if B still has one.
fn march(w: &mut World, civ: u32, to: usize) {
    if let Some(unit) = units::camp(w, civ).map(|u| u.id) {
        let _ = w.act(Action::Order { civ, order: Order::Move { unit, to } });
    }
}

struct Trial {
    take: bool,
    // Take: the 9-people clan and the 3-people one. Defend: the threatened clan, and its twin.
    big: u32,
    small: u32,
}

fn find(w: &World, take: bool) -> Trial {
    let (a, b) = civs(w);
    let capitals: Vec<usize> = w.civs.values().map(|c| c.capital).collect();
    let open: Vec<_> = w.clans.values().filter(|c| !capitals.contains(&c.home)).collect();
    if take {
        let big = open.iter().find(|c| (c.people - 9.0).abs() < 1e-6).expect("a home of 9").id;
        let small = open.iter().find(|c| (c.people - 3.0).abs() < 1e-6).expect("a home of 3").id;
        return Trial { take, big, small };
    }
    let foe = units::camp(w, b).expect("B's army").home;
    let mut mine: Vec<_> = open.iter().filter(|c| c.civ == Some(a)).map(|c| (engine::land::steps(w, foe, c.home), c.id)).collect();
    mine.sort();
    Trial { take, big: mine[0].1, small: mine[1].1 }
}

// The reference: the turn A wins the big home (take) or B wins the threatened one (defend).
fn reference(test: &StageTest) -> Result<Option<u32>, String> {
    let mut t = test.clone();
    t.turns = LIMIT;
    if t.name.starts_with("take") {
        t.stage.lead = Some(0);
    }
    let (mut w, mut run) = Run::new(&t)?;
    let tr = find(&w, t.name.starts_with("take"));
    let (a, b) = civs(&w);
    let to = home(&w, tr.big).unwrap();
    for turn in 1..=LIMIT {
        march(&mut w, if tr.take { a } else { b }, to);
        run.step(&mut w)?;
        let want = if tr.take { a } else { b };
        if owner(&w, tr.big) == Some(Some(want)) {
            return Ok(Some(turn));
        }
    }
    Ok(None)
}

fn trial(test: &StageTest) -> Result<serde_json::Value, String> {
    let take = test.name.starts_with("take");
    let Some(r) = reference(test)? else {
        return Ok(json!({"name": test.name, "kind": if take {"take"} else {"defend"}, "playable": false, "success": false}));
    };
    let deadline = r + SLACK;
    let mut t = test.clone();
    t.turns = deadline;
    let (mut w, mut run) = Run::new(&t)?;
    w.config.ai = true;
    let tr = find(&w, take);
    let (a, b) = civs(&w);
    let to = home(&w, tr.big).unwrap();
    let (mut won_big, mut won_small, mut freed, mut stood, mut gone) = (None, None, None, false, false);
    let mut track = Vec::new();
    for turn in 1..=deadline {
        if !take {
            march(&mut w, b, to);
        }
        run.step(&mut w)?;
        let ob = owner(&w, tr.big).flatten();
        if won_big.is_none() && ob == Some(a) && take {
            won_big = Some(turn);
        }
        if take && won_small.is_none() && owner(&w, tr.small).flatten() == Some(a) {
            won_small = Some(turn);
        }
        if freed.is_none() && ob != Some(a) && !take {
            freed = Some(turn);
        }
        stood |= army_on(&w, a, to);
        gone |= !take && units::camp(&w, b).is_none();
        track.push(json!([turn, ob, army_on(&w, a, to), army_on(&w, b, to)]));
    }
    let success = if take {
        won_big.is_some() && won_small.is_none_or(|s| s >= won_big.unwrap())
    } else {
        owner(&w, tr.big).flatten() == Some(a) && (stood || gone)
    };
    Ok(json!({
        "name": test.name, "kind": if take {"take"} else {"defend"}, "playable": true, "reference": r, "deadline": deadline,
        "big_won": won_big, "small_won": won_small, "freed": freed, "stood": stood, "attacker_gone": gone,
        "success": success, "track": track,
    }))
}

fn main() {
    let dir = std::env::args().nth(1).expect("the trials' directory");
    let mut files: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "json")).collect();
    files.sort();
    let (mut takes, mut defends) = (0, 0);
    for f in files {
        let test: StageTest = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
        let v = trial(&test).unwrap_or_else(|e| json!({"name": test.name, "error": e, "success": false}));
        if v["success"] == true {
            if test.name.starts_with("take") { takes += 1 } else { defends += 1 }
        }
        println!("{v}");
    }
    println!("{}", json!({"take": takes, "defend": defends}));
}
