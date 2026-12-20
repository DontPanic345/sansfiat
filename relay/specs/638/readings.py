"""Run the seven all-AI event logs and read the worlds at their event boundaries.

Build the release CLI first, then run python3 -I relay/specs/638/readings.py.
The temporary observer uses the same engine paths as inspect without replaying
the pre-game for each army or event. It has no orders of its own.
"""

import argparse
from collections import Counter
import json
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[3]
MAPS = (("small", 2, 281), ("small", 3, 179), ("small", 6, 250),
        ("small", 9, 249), ("medium", 8, 280), ("medium", 9, 294), ("large", 8, 309))
OBSERVER = r"""
use engine::{Config, World, events::EventKind, inspect::{inspect, Target}, stats, units};
use serde_json::json;

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let seed = args[1].parse().unwrap();
    let radius = engine::data::size_radius(&args[2]).unwrap();
    let pick: u32 = args[3].parse().unwrap();
    let sample = args[4] == "yes";
    let mut w = World::new(Config { seed, radius, ..Config::default() });
    while w.turn < pick {
        w.run(1);
    }
    println!("{}", json!({
        "kind": "pick", "turn": w.turn, "standing": stats::standing(&w),
        "names": w.civs.iter().map(|(&id, c)| (id, &c.name)).collect::<std::collections::BTreeMap<_, _>>(),
    }));
    while w.turn < pick + 200 {
        let clans: std::collections::BTreeMap<_, _> = w.clans.values()
            .map(|k| (k.id, (k.home, k.civ, engine::claim::tile_civ(&w, k.home)))).collect();
        let start = w.events.len();
        w.run(1);
        let camps: Vec<_> = w.units.values().filter(|u| u.camp().is_some()).collect();
        let occupying: Vec<_> = camps.iter().map(|u| (u.civ, u.home)).collect();
        println!("{}", json!({"kind": "occupying", "turn": w.turn, "camps": occupying}));
        for e in &w.events[start..] {
            match e.kind {
                EventKind::ClanFreed => {
                    let old = e.other.unwrap();
                    let mut walks = Vec::new();
                    for u in camps.iter().filter(|u| u.civ == old) {
                        if let Some((path, _)) = units::path_between(&w, u.home, e.tile) {
                            let banked = if u.dest() == Some(e.tile) { u.banked } else { 0.0 };
                            walks.push((units::turns(&w, &path, u.home, banked), u.id));
                        }
                    }
                    println!("{}", json!({
                        "kind": "walk", "turn": e.turn, "clan": e.clan,
                        "closest": walks.into_iter().min(),
                    }));
                }
                EventKind::ClaimTaken => {
                    // Include disconnected land, too. A detached home is attributable
                    // to this event when there is only one taking from this owner this turn.
                    let sole = w.events[start..].iter().filter(|x| {
                        x.kind == EventKind::ClaimTaken && x.civ == e.civ
                    }).count() == 1;
                    for (&id, &(home, civ, land)) in &clans {
                        let after = w.clans.get(&id);
                        let on_tile = home == e.tile || after.is_some_and(|k| k.home == e.tile);
                        let detached = sole && land == e.civ && engine::claim::tile_civ(&w, home) != land;
                        if on_tile || detached {
                            println!("{}", json!({
                                "kind": "claim", "turn": e.turn, "tile": e.tile, "home": home,
                                "clan": id, "before": civ, "after": after.map(|k| k.civ),
                                "existed": true, "exists": after.is_some(), "from": e.civ, "by": e.other,
                                "land_after": engine::claim::tile_civ(&w, home),
                                "cause": if on_tile { "event tile" } else { "detached land" },
                            }));
                        }
                    }
                    // A clan can split onto the taken tile earlier in the same turn.
                    for k in w.clans.values().filter(|k| k.home == e.tile && !clans.contains_key(&k.id)) {
                        println!("{}", json!({
                            "kind": "claim", "turn": e.turn, "tile": e.tile, "home": k.home,
                            "clan": k.id, "before": null, "after": k.civ,
                            "existed": false, "exists": true, "from": e.civ, "by": e.other,
                            "land_after": engine::claim::tile_civ(&w, k.home), "cause": "event tile",
                        }));
                    }
                }
                _ => {}
            }
        }
        if sample && (w.turn - pick).is_multiple_of(20) {
            for u in camps {
                let view = inspect(&w, Target::Id(u.id)).unwrap();
                println!("{}", json!({
                    "kind": "reason", "turn": w.turn, "unit": u.id, "civ": u.civ,
                    "where": view["at"], "note": view["notes"].get(0),
                }));
            }
        }
    }
}
"""


def command(*args, **kwargs):
    return subprocess.check_output(args, text=True, **kwargs)


def build_observer(tmp):
    core = ROOT / "engine/core"
    (tmp / "Cargo.toml").write_text(f"""[package]
name = "readings-observer"
version = "0.0.0"
edition = "2024"

[dependencies]
engine = {{ path = {json.dumps(str(core))} }}
serde_json = "1"
""")
    (tmp / "src").mkdir()
    (tmp / "src/main.rs").write_text(OBSERVER)
    command("cargo", "build", "--release", "--offline", "--manifest-path", tmp / "Cargo.toml")
    return tmp / "target/release/readings-observer"


def collect(cli, observer, size, seed, pick):
    args = ("--size", size, "--seed", str(seed), "--turns", str(pick + 200))
    events = json.loads(command(cli, "run", *args, "--events-json"))["events"]
    founding = [e for e in events if e["kind"] == "civFounded"]
    assert len(founding) == 3 and all(e["turn"] + 1 == pick for e in founding)
    events = [e for e in events if pick <= e["turn"] < pick + 200]
    sample = (size, seed) in {("small", 2), ("medium", 8)}
    observed = [json.loads(line) for line in command(
        observer, str(seed), size, str(pick), "yes" if sample else "no"
    ).splitlines()]
    assert observed[0]["turn"] == pick
    by_kind = {}
    for row in observed:
        by_kind.setdefault(row["kind"], []).append(row)
    return events, by_kind


def table(head, rows):
    def line(cells):
        return "| " + " | ".join(map(str, cells)) + " |"
    return "\n".join([line(head), line(["---"] * len(head)), *(line(row) for row in rows)])


def report(data):
    print("## All AI, pick through +200\n")
    print("A `ClanFreed` denotes an army freeing in the rule and text. The recorded `by` field is reported separately.\n")
    print("Events carry the turn that executes them. Inspection at the following turn number reads that step's settled state. Five-turn answers use end-of-turn positions or any return by army, gift or trade. Walks start immediately after the freeing, use the engine's path and turn costs, and credit banked labour only on a continuing march. A walk measures distance over terrain. Combat and provisioning can affect whether it succeeds.\n")
    motion, civs, standing, losses, claims, reasons = [], [], [], [], [], []
    for label, pick, events, observations in data:
        names = {int(k): v for k, v in observations["pick"][0]["names"].items()}
        name = lambda key: names[key] if key is not None else "unaligned"
        occupying = {q["turn"]: q["camps"] for q in observations["occupying"]}
        walks = {(q["turn"], q["clan"]): q["closest"] for q in observations.get("walk", [])}
        joins = [e for e in events if e["kind"] == "clanJoined"]
        left = [e for e in events if e["kind"] == "clanLeft"]
        transfers = [e for e in events if e["kind"] in {"clanJoined", "clanLeft"}]
        next_alignment = {}
        for e in reversed(events):
            if e["kind"] in {"clanJoined", "clanLeft", "clanFreed"}:
                clan = e["clan"]
                if e["kind"] == "clanFreed":
                    e["next"] = next_alignment.get(clan)
                else:
                    next_alignment[clan] = e
        frees = [e for e in events if e["kind"] == "clanFreed"]
        fell = [e for e in events if e["kind"] == "capitalFell"]
        standing.append((label, pick, *[f'{100*v:.1f}%' for v in observations["pick"][0]["standing"].values()]))
        assert len(walks) == len(frees), (label, len(walks), len(frees))
        stamp = lambda e: f'+{e["turn"] - pick}'
        responses = Counter()
        reachable = Counter()
        late = Counter()
        for f in frees:
            old, clan, turn, home = f["other"], f["clan"], f["turn"], f["tile"]
            next_win = f["next"]
            receiver = lambda e: e["civ"] if e["kind"] == "clanJoined" else e["other"]
            outcome = (f'{name(receiver(next_win))} by {next_win.get("by")} after '
                       f'{next_win["turn"] - turn} turns') if next_win else "none by +200"
            walk = walks[turn, clan]
            answer = None
            for t in range(turn + 1, min(turn + 6, pick + 200)):
                back = any(e["turn"] == t and e["clan"] == clan and receiver(e) == old for e in transfers)
                stood = [old, home] in occupying[t + 1]
                if back or stood:
                    answer = f'{"won back" if back else "stood on home"} after {t - turn} turns'
                    break
            complete = turn + 5 < pick + 200
            if not complete:
                late[old] += 1
            elif walk and walk[0] <= 5:
                reachable[old] += 1
                responses[old] += bool(answer)
            losses.append((label, stamp(f), clan, home, name(old), name(f["civ"]), outcome,
                           f'{walk[0]} turns (#{walk[1]})' if walk else "no route",
                           answer or ("no" if complete else "window cut short")))
        for cid, civ in names.items():
            wins = sum(e["civ"] == cid and e.get("by") == "army" for e in joins)
            civs.append((label, civ, wins, sum(e["civ"] == cid for e in frees),
                         sum(e["other"] == cid for e in frees),
                         f'{responses[cid]}/{reachable[cid]}', late[cid],
                         ", ".join(stamp(e) for e in fell if e["civ"] == cid) or "—"))
        causes = lambda rows: ", ".join(f'{k} {v}' for k, v in sorted(
            Counter(e.get("by", "missing") for e in rows).items())) or "—"
        motion.append((label, causes(joins), causes(left), causes(frees),
                       sum(e["kind"] == "claimTaken" for e in events), len(fell)))
        for q in observations.get("claim", []):
            same = [f'{e["kind"]} by {e.get("by", "—")}' for e in transfers + frees
                    if e["turn"] == q["turn"] and e["clan"] == q["clan"]]
            claims.append((label, stamp(q), q["tile"], q["home"], q["clan"], q["cause"],
                           name(q["from"]), name(q["by"]), name(q["land_after"]),
                           name(q["before"]) if q["existed"] else "new clan",
                           name(q["after"]) if q["exists"] else "gone",
                           ", ".join(same) or "—"))
        for q in observations.get("reason", []):
            note = q["note"]
            at = q["where"]
            reasons.append((label, stamp(q), name(q["civ"]), q["unit"], f'({at["q"]}, {at["r"]})',
                            f'{note["turn"]} · {note["text"]}' if note else "—"))
    for title, head, rows in [
        ("Standing at the pick", ["Map", "Turn", "Red", "Blue", "Gold"], standing),
        ("Clan motion by cause", ["Map", "Joins", "Leaves", "Freeing `by`", "Claims taken", "Capitals fell"], motion),
        ("Army motion and answers", ["Map", "Civ", "Army wins", "Freed", "Lost", "Answered / reachable", "Late", "Capital fell"], civs),
        ("Every freed clan", ["Map", "Turn", "Clan", "Tile", "From", "By", "Next alignment", "Closest old army", "Five-turn answer"], losses),
        ("ClaimTaken over a clan home", ["Map", "Turn", "Event tile", "Home", "Clan", "Coverage", "Land from", "Taken by", "Land after", "Civ before", "Civ after", "Same-step clan event"], claims),
        ("Latest inspect reason", ["Map", "Turn", "Civ", "Army", "At", "Reason"], reasons),
    ]:
        print(f'### {title}\n\n{table(head, rows)}\n')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cli", type=Path, default=ROOT / "engine/target/release/sansfiat")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="638-readings-") as directory:
        observer = build_observer(Path(directory))
        data = [(f'{size} {seed}', pick, *collect(args.cli.resolve(), observer, size, seed, pick))
                for size, seed, pick in MAPS]
    report(data)


if __name__ == "__main__":
    main()
