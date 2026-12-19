"""Run with python3 -I readings.py [sansfiat]. Output Markdown for the seven watched games."""
import collections
import concurrent.futures
import json
import pathlib
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
ENGINE = HERE.parents[2] / "engine"
MAPS = [
    ("small", 2, [21.5, 21.2, 8.4], [30, 8, 1, 1, 14, 1]),
    ("small", 3, [13.7, 6.4, 5.4], [54, 3, 0, 0, 5, 1]),
    ("small", 6, [11.5, 9.6, 10.0], [28, 4, 0, 6, 3, 2]),
    ("small", 9, [9.9, 6.3, 13.6], [45, 1, 5, 0, 5, 0]),
    ("medium", 8, [5.9, 3.8, 4.2], [19, 0, 0, 0, 0, 0]),
    ("medium", 9, [7.6, 5.1, 5.1], [35, 0, 1, 0, 0, 0]),
    ("large", 8, [2.6, 4.3, 2.6], [41, 2, 0, 2, 6, 1]),
]

# Use the engine's own path and pace for D6 and the same inspect code as the CLI.
# The observer runs outside the workspace and makes no changes to the engine.
OBSERVER = r"""
use engine::{data::size_radius, inspect::{self, Target}, stats, units, Action, Config, Phase, World};
use serde_json::{json, Value};
use std::collections::BTreeMap;

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let mut w = World::new(Config {
        radius: size_radius(&args[1]).unwrap(), seed: args[2].parse().unwrap(),
        ..Config::default()
    });
    while w.phase == Phase::Pregame { w.run(1); }
    let pick = w.turn;
    println!("{}", json!({"pick": pick, "offset": w.events.len(), "standing": stats::standing(&w)}));
    w.act(Action::ChooseCiv { civ: None }).unwrap();
    for n in 0..=200 {
        let before = (n > 0).then(|| w.clone());
        let start = w.events.len();
        if n > 0 { w.run(1); }
        let new = &w.events[start..];
        let armies: Vec<_> = w.units.values().filter(|u| u.kind() == units::UnitKind::Camp).collect();
        let clans: BTreeMap<_, _> = w.clans.iter().map(|(id, k)| (id, (k.home, k.civ))).collect();
        let mut claim_homes = BTreeMap::new();
        if new.iter().any(|e| e.kind == engine::events::EventKind::ClaimTaken) {
            let mut at_claim = before.unwrap();
            for step in engine::world::TURN.iter().take_while(|step| step.name != "claim") {
                (step.run)(&mut at_claim);
            }
            for (&id, clan) in &at_claim.clans {
                claim_homes.insert(id, (clan.home, clan.civ));
            }
        }
        let mut reach = Vec::new();
        for (index, event) in new.iter().enumerate() {
            if event.kind != engine::events::EventKind::ClanFreed { continue; }
            let home = event.tile;
            let walks: Vec<_> = armies.iter().filter(|u| Some(u.civ) == event.other)
                .filter_map(|u| units::path_between(&w, u.home, home)
                    .map(|(path, _)| (u.id, units::turns(&w, &path, u.home, u.banked)))).collect();
            reach.push((start + index, walks));
        }
        let reasons: Vec<Value> = if n > 0 && n % 20 == 0 && (args[1] == "small" && args[2] == "2"
            || args[1] == "medium" && args[2] == "8") {
            armies.iter().map(|u| {
                let target = Target::parse(&w, &format!("#{}", u.id)).unwrap();
                let view = inspect::inspect(&w, target).unwrap();
                json!([u.civ, u.id, view["notes"].as_array().unwrap().first()])
            }).collect()
        } else { Vec::new() };
        let sites: Vec<_> = armies.iter().map(|u| (u.civ, u.home)).collect();
        println!("{}", json!({
            "turn": w.turn, "clans": clans, "armies": sites, "reasons": reasons,
            "reach": reach, "events": new.len(), "claim_homes": claim_homes
        }));
    }
}
"""


def run(*args):
    return subprocess.check_output(args, text=True)


def observer(directory):
    path = pathlib.Path(directory)
    (path / "Cargo.toml").write_text(
        '[package]\nname = "readings-observer"\nversion = "0.0.0"\nedition = "2021"\n'
        f'[dependencies]\nengine = {{path = {json.dumps(str(ENGINE / "core"))}}}\nserde_json = "1"\n'
    )
    (path / "src").mkdir()
    (path / "src/main.rs").write_text(OBSERVER)
    (path / "Cargo.lock").write_text((ENGINE / "Cargo.lock").read_text())
    subprocess.run(["cargo", "build", "--release", "--manifest-path", path / "Cargo.toml"], check=True)
    return path / "target/release/readings-observer"


def gather(binary, probe, map_spec):
    size, seed, expected, baseline = map_spec
    head, *states = map(json.loads, run(probe, size, str(seed)).splitlines())
    events = json.loads(run(binary, "run", "--size", size, "--seed", str(seed),
                            "--turns", str(head["pick"] + 200), "--events-json"))["events"]
    assert len(events) == head["offset"] + sum(s["events"] for s in states)
    return size, seed, expected, baseline, head, states, events


def table(header, rows):
    print("| " + " | ".join(header) + " |")
    print("| " + " | ".join("---" for _ in header) + " |")
    for row in rows:
        print("| " + " | ".join(map(str, row)) + " |")
    print()


def display(civ):
    return "unaligned" if civ is None else str(civ)


def report(games):
    print("## Watched games\n")
    print("200 turns after the pick. The event slice starts after founding, including the "
          "first main turn (events are stamped before the turn counter advances). "
          "The base counts in base.md use an approximate pick cut.\n")
    pick_rows, motion_rows, civ_rows, claim_rows, free_rows, why_rows = [], [], [], [], [], []
    reachable = answered = changes = 0
    for size, seed, expected, baseline, head, states, events in games:
        name = f"{size} {seed}"
        civs = head["standing"]
        shares = [round(100 * v, 1) for v in civs.values()]
        pick_rows.append((name, head["pick"], shares, expected, shares == expected))
        start = head["offset"]
        watched = events[start:]
        counts = collections.Counter((e["kind"], e.get("by")) for e in watched)
        army = counts["clanJoined", "army"]
        freed = sum(count for (kind, _), count in counts.items() if kind == "clanFreed")
        gift = counts["clanJoined", "gift"]
        trade = counts["clanJoined", "trade"]
        causes = collections.Counter(
            f'{e["kind"]}/{e.get("by")}' for e in watched
            if e["kind"] in {"clanJoined", "clanLeft", "clanFreed"}
        )
        motion_rows.append((name, army, freed, gift, trade, sum(n for (kind, _), n in counts.items() if kind == "claimTaken"),
                            sum(n for (kind, _), n in counts.items() if kind == "capitalFell"), ", ".join(f"{k}: {v}" for k, v in sorted(causes.items())),
                            " / ".join(map(str, baseline))))
        map_replies = collections.Counter()
        recoveries = collections.Counter()
        for i, state in enumerate(states[1:], 1):
            reach = dict(state["reach"])
            stop = start + state["events"]
            for index in range(start, stop):
                e = events[index]
                tile, turn = e["tile"], e["turn"]
                assert turn + 1 == state["turn"] or e["kind"] not in {"claimTaken", "clanFreed"}, e
                if e["kind"] == "claimTaken":
                    for clan, (home, old) in state["claim_homes"].items():
                        if home != tile:
                            continue
                        later = state["clans"].get(clan)
                        new = display(later[1]) if later else "gone"
                        changes += new != display(old)
                        same_turn = [x["kind"] + "/" + str(x.get("by")) for x in events[start:stop]
                                     if str(x["clan"]) == clan]
                        claim_rows.append((name, turn, tile, e["civ"], e["other"], clan, display(old), new,
                                           ", ".join(same_turn) or "—"))
                if e["kind"] != "clanFreed":
                    continue
                former, clan = e["other"], e["clan"]
                following = next((x for x in events[index + 1:] if x["kind"] == "clanJoined" and x["clan"] == clan), None)
                walk = min((n for _, n in reach[index]), default=None)
                stood = next((s["turn"] - state["turn"] for s in states[i:i + 6]
                              if [former, tile] in s["armies"]), None)
                retook = following and following["civ"] == former and following.get("by") == "army"
                if retook:
                    recoveries[former] += 1
                delay = following["turn"] - turn if following else None
                reply = stood is not None or (retook and delay <= 5)
                if reply:
                    map_replies[former] += 1
                if walk is not None and walk <= 5:
                    reachable += 1
                    answered += bool(reply)
                free_rows.append((name, turn, clan, former, e["civ"],
                                  following["civ"] if following else "—",
                                  following.get("by") if following else "—",
                                  delay if delay is not None else "—",
                                  walk if walk is not None else "—",
                                  stood if stood is not None else "—",
                                  "yes" if reply else ("partial window" if i > 195 else "no")))
            start = stop
            why_rows.extend((name, i, civ, army_id, note["turn"] if note else "—",
                             note["text"] if note else "—") for civ, army_id, note in state["reasons"])
        for civ, color in zip(map(int, civs), ["Red", "Blue", "Gold"]):
            wins = sum(e["kind"] == "clanJoined" and e.get("by") == "army" and e["civ"] == civ for e in watched)
            frees = sum(e["kind"] == "clanFreed" and e["civ"] == civ for e in watched)
            losses = sum(e["kind"] == "clanFreed" and e["other"] == civ for e in watched)
            civ_rows.append((name, f"{color} {civ}", wins, frees, losses, recoveries[civ], map_replies[civ]))
    table(["Map", "Pick", "Piece R/B/G %", "Base R/B/G %", "Match"], pick_rows)
    table(["Map", "Army joins", "Army frees", "Gift joins", "Trade joins", "ClaimTaken", "Capitals fell", "All alignment event causes",
           "Base land joins / leaves / gift / trade / claim taken / capitals fell"], motion_rows)
    table(["Map", "Civ", "Won", "Freed", "Lost by freeing", "Recovered by army", "Answered ≤5"], civ_rows)
    print(f"### D3 · ClaimTaken at a clan home\n\n{changes} alignment differences in {len(claim_rows)} readings. "
          "The before state is immediately before the claim step. The after state is the next turn. "
          "The tile is the event’s "
          "explicit target. Secondary tiles cut off from the claim are only represented by a count.\n")
    table(["Map", "Event turn", "Tile", "Owner", "Taker", "Clan", "Before", "Turn after",
           "Alignment events in the same turn"], claim_rows)
    print(f"### D6 · Every freeing\n\n{answered} of {reachable} freeings with a former owner’s army "
          "within five turns’ walk are answered. Walk uses the engine’s land path, stride and banked "
          "labour at the end of the freeing turn. Standing means the former owner has a camp on the "
          "home in the sampled end state. A reply is standing there or an army rejoin within five turns. "
          "Dashes indicate no observation through +200.\n")
    table(["Map", "Event turn", "Clan", "Former", "Freer", "Next civ", "By", "Wait", "Min walk",
           "Stood after", "Answered"], free_rows)
    print("### D6 · Latest army reasons at +20 intervals\n")
    table(["Map", "After pick", "Civ", "Army", "Note turn", "Latest note"], why_rows)


if __name__ == "__main__":
    binary = pathlib.Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else ENGINE / "target/release/sansfiat"
    with tempfile.TemporaryDirectory(prefix="sansfiat-readings-") as directory:
        probe = observer(directory)
        with concurrent.futures.ThreadPoolExecutor(max_workers=4) as pool:
            report(pool.map(lambda spec: gather(binary, probe, spec), MAPS))
