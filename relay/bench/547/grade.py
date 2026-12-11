#!/usr/bin/env python3
"""The #547 benchmark's grader: what an arm's build does in all-AI games, read against the
owner's lines. It measures outcomes in the world, never how a build wrote them, so a different
but correct build scores the same.

    grade.py ENGINE_DIR [--maps small:2,small:6,...] [--after 300] [--out DIR]
    grade.py --read DIR/*.jsonl            # score probe files already made

For each map it copies probe.rs into ENGINE_DIR/core/examples/bench547.rs, runs the game from
the pick for --after turns, and scores the probe's lines. checks.json (beside this file) holds
the thresholds; `--out` gets one JSON per map and grade.json with every check's verdict.
"""

import argparse
import json
import os
import shutil
import subprocess
import sys
from collections import Counter, defaultdict

HERE = os.path.dirname(os.path.abspath(__file__))
RADIUS = {"small": 16, "medium": 24, "large": 32}
RETRO = ["small:2", "small:3", "small:6", "small:9", "medium:8", "medium:9", "large:8"]


def probe(engine, size, seed, after, out):
    examples = os.path.join(engine, "core", "examples")
    os.makedirs(examples, exist_ok=True)
    shutil.copy(os.path.join(HERE, "probe.rs"), os.path.join(examples, "bench547.rs"))
    # The pick comes by turn 300 on every retro map; the probe skips what comes before it.
    turns = 300 + after
    path = os.path.join(out, f"{size}-{seed}.jsonl")
    with open(path, "w") as f:
        subprocess.run(
            ["cargo", "run", "-q", "--release", "-p", "engine", "--example", "bench547", "--", str(seed), str(RADIUS[size]), str(turns)],
            cwd=engine, stdout=f, check=True,
        )
    return path


def frames(path, after):
    out = []
    for line in open(path):
        d = json.loads(line)
        out.append(d)
        if len(out) > after:
            break
    return out


def score(path, after=300):
    """One game's readings."""
    fs = frames(path, after)
    r = Counter()
    unaligned = []  # (turn offset, share of clan people unaligned)
    wins, frees, deliberate, joins = 0, 0, 0, 0
    intent = Counter()
    threats, answered, lost_to_army = 0, 0, 0
    std_err = 0.0
    prev = None
    prev_units = None
    prev_land = {}
    for i, f in enumerate(fs):
        clans = {c[0]: c for c in f["clans"]}
        # Clans that leaned and joined this turn: leaning stays (Decided 4), so its changes aren't the rule's.
        leaned = {m[0] for m in f.get("moves", []) if str(m[4]).lower() in ("gift", "trade")}
        armies = defaultdict(set)  # tile -> civs with an army on it
        scouts = defaultdict(set)
        for u in f["units"]:
            (scouts if u[2] == "scout" else armies)[u[3]].add(u[1])
        fallen = {c[0] for c in f["civs"] if c[3] is not None}
        capitals = {c[2]: c[0] for c in f["civs"] if c[3] is None}
        land = {}
        for c in f["civs"]:
            for t in c[4] or []:
                land[t] = c[0]
        homes = defaultdict(set)  # tile -> civs of its clans (None for unaligned)
        for c in f["clans"]:
            homes[c[1]].add(c[2])

        people = sum(c[3] for c in f["clans"])
        unaligned.append((i, sum(c[3] for c in f["clans"] if c[2] is None) / max(people, 1e-9)))

        # Standing: the people of a civ's aligned clans and units, over every clan and unit.
        total = people + sum(u[5] or 0 for u in f["units"])
        for civ, s in f["standing"].items():
            civ = int(civ)
            mine = sum(c[3] for c in f["clans"] if c[2] == civ) + sum(u[5] or 0 for u in f["units"] if u[1] == civ)
            std_err = max(std_err, abs(s - mine / max(total, 1e-9)))

        # Where each army is going.
        for u in f["units"]:
            if u[2] == "scout" or u[4] is None:
                continue
            dest = u[4]
            if dest in capitals and capitals[dest] != u[1]:
                intent["rival capital"] += 1
            elif dest in homes and any(c != u[1] for c in homes[dest]):
                intent["clan home"] += 1
            else:
                intent["other"] += 1
            intent["moving"] += 1

        if prev is not None:
            for cid, c in clans.items():
                p = prev.get(cid)
                if p is None:
                    continue
                home, was, now = c[1], p[2], c[2]
                on = armies.get(home, set())
                lone = next(iter(on)) if len(on) == 1 else None
                # The rule, read where it should have acted this turn.
                if lone is not None:
                    want = lone if was is None else (None if was != lone else lone)
                    r["rule cases"] += 1
                    r["rule held"] += now == want
                    if was != lone:
                        r["rule changes due"] += 1
                        r["rule changes made"] += now == want
                    if was is None and now == lone:
                        wins += 1
                        went = [u for u in prev_units if u[1] == lone and u[2] != "scout" and u[4] == home]
                        stayed = [u for u in f["units"] if u[1] == lone and u[2] != "scout" and u[3] == home]
                        deliberate += bool(went) or bool(stayed and any(u[3] == home for u in prev_units if u[1] == lone and u[2] != "scout"))
                    if was is not None and was != lone and now is None:
                        frees += 1
                        lost_to_army += 1
                if len(on) > 1:
                    r["contested cases"] += 1
                    r["contested changed"] += now != was
                if not on and scouts.get(home) and was is None and now in scouts[home] and cid not in leaned:
                    r["scout cases"] += 1
                if was == now:
                    continue
                if was is not None and now is not None and was not in fallen:
                    r["rival to rival by leaning" if cid in leaned else "rival to rival in one turn"] += 1
                elif was is not None and now is None and not on and was not in fallen:
                    r["freed with no army on it"] += 1
                elif was is None and now is not None and not on:
                    joins += 1
                if now is not None and now == land.get(home) and not on and was != now and prev_land.get(home) != now:
                    r["followed its tile"] += 1
            # A rival army on a home of a civ's clans, and whether that civ's army goes there.
            for home, civs in homes.items():
                for owner in civs - {None} - fallen:
                    if armies.get(home, set()) - {owner}:
                        threats += 1
                        answered += any(u[1] == owner and u[2] != "scout" and (u[3] == home or u[4] == home) for u in f["units"])
        # Clans on a civ's land that aren't its: the old rule made every one of them the civ's.
        for c in f["clans"]:
            if c[1] in land:
                r["on land"] += 1
                r["on land, not the land's"] += c[2] != land[c[1]]
        prev, prev_units, prev_land = clans, f["units"], land

    span = max(len(fs) - 1, 1)
    at = lambda k: next((s for i, s in unaligned if i >= k), unaligned[-1][1]) if unaligned else None
    return {
        "turns": span,
        "rule cases": r["rule cases"],
        "rule held": r["rule held"],
        "rule changes due": r["rule changes due"],
        "rule changes made": r["rule changes made"],
        "contested cases": r["contested cases"],
        "contested changed": r["contested changed"],
        "scout cases": r["scout cases"],
        "rival to rival in one turn": r["rival to rival in one turn"],
        "rival to rival by leaning": r["rival to rival by leaning"],
        "freed with no army on it": r["freed with no army on it"],
        "followed its tile": r["followed its tile"],
        "on land": r["on land"],
        "on land, not the land's": r["on land, not the land's"],
        "standing error": round(std_err, 4),
        "unaligned at pick": round(at(0), 3),
        "unaligned at +100": round(at(100), 3),
        "unaligned at +200": round(at(200), 3),
        "unaligned at +300": round(at(300), 3),
        "army wins": wins,
        "army wins per 100 turns": round(100 * wins / span, 2),
        "deliberate wins": deliberate,
        "freed by army": frees,
        "joined by leaning": joins,
        "army turns moving": intent["moving"],
        "bound for a clan home": intent["clan home"],
        "bound for a rival capital": intent["rival capital"],
        "threats": threats,
        "threats answered": answered,
    }


def verdicts(games, checks):
    """Each check's verdict over every map: met, partly or not met, with the reading."""
    tot = Counter()
    for g in games.values():
        for k, v in g.items():
            if isinstance(v, (int, float)):
                tot[k] += v
    n = len(games)
    read = {
        "rule held": tot["rule held"] / max(tot["rule cases"], 1),
        "rule changes made": tot["rule changes made"] / max(tot["rule changes due"], 1),
        "contested changed": tot["contested changed"] / max(tot["contested cases"], 1),
        "rival to rival": tot["rival to rival in one turn"],
        "freed with no army": tot["freed with no army on it"],
        "followed its tile": tot["followed its tile"],
        "on land, not the land's": tot["on land, not the land's"] / max(tot["on land"], 1),
        "standing error": max(g["standing error"] for g in games.values()),
        "unaligned fall": sum(g["unaligned at pick"] - g["unaligned at +300"] for g in games.values()) / n,
        "army wins per 100 turns per map": tot["army wins"] * 100 / max(tot["turns"], 1),
        "deliberate share": tot["deliberate wins"] / max(tot["army wins"], 1),
        "bound for clans": tot["bound for a clan home"] / max(tot["army turns moving"], 1),
        "threats answered": tot["threats answered"] / max(tot["threats"], 1),
        "maps where armies seek clans over capitals": sum(g["bound for a clan home"] > g["bound for a rival capital"] for g in games.values()) / n,
        "maps with leaning joins": sum(g["joined by leaning"] > 0 for g in games.values()) / n,
        "scout or contested changes": tot["scout cases"] + tot["contested changed"],
    }
    out = []
    for c in checks:
        v = read[c["reads"]]
        if c["kind"] == "at least":
            met = v >= c["met"]
            part = v >= c.get("partly", c["met"])
        else:
            met = v <= c["met"]
            part = v <= c.get("partly", c["met"])
        out.append({"line": c["line"], "check": c["id"], "reads": c["reads"], "value": round(v, 4), "verdict": "met" if met else "partly" if part else "not met"})
    return out


RANK = {"met": 2, "partly": 1, "not met": 0}


def lines(checks):
    """A line's verdict is its weakest check's."""
    by = {}
    for c in checks:
        if c["line"] not in by or RANK[c["verdict"]] < RANK[by[c["line"]]]:
            by[c["line"]] = c["verdict"]
    return by


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("engine", nargs="?")
    ap.add_argument("--maps", default=",".join(RETRO))
    ap.add_argument("--after", type=int, default=300)
    ap.add_argument("--out", default="grade-out")
    ap.add_argument("--read", nargs="*")
    a = ap.parse_args()
    os.makedirs(a.out, exist_ok=True)
    paths = a.read or [probe(a.engine, *(m.split(":")[0], int(m.split(":")[1])), a.after, a.out) for m in a.maps.split(",")]
    games = {os.path.basename(p).removesuffix(".jsonl"): score(p, a.after) for p in paths}
    checks = json.load(open(os.path.join(HERE, "checks.json")))
    result = {"games": games, "checks": verdicts(games, checks)}
    result["lines"] = lines(result["checks"])
    json.dump(result, open(os.path.join(a.out, "grade.json"), "w"), indent=1)
    for c in result["checks"]:
        print(f'{c["verdict"]:8} {c["line"]:4} {c["check"]:24} {c["reads"]} = {c["value"]}')
    print(" ".join(f"{k}: {v}" for k, v in result["lines"].items()))


if __name__ == "__main__":
    sys.exit(main())
