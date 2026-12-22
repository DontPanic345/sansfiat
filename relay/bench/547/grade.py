#!/usr/bin/env python3
"""The #547 benchmark's grader: what an arm's build does in all-AI games, read against the
owner's lines. It measures outcomes in the world, never how a build wrote them, so a different
but correct build scores the same.

    grade.py ENGINE_DIR [--maps small:2,small:6,...] [--after 300] [--out DIR] [--no-rival] [--no-stages]
    grade.py --read DIR/*.jsonl [--rival-read DIR/rival.jsonl] [--stages-read DIR/stages.jsonl]   # score files already made
    grade.py ENGINE_DIR --moments [--out DIR]   # the judged decision moments, DIR/moments.json

For each map it copies probe.rs into ENGINE_DIR/core/examples/bench547.rs, runs the game from
the pick for --after turns, and scores the probe's lines. Then, for D7, it copies rival.rs and
plays each map once per seat with that seat led twice: by the arm's planner, and by the planner
with the scripted player's clan choices (rival.rs says how), 200 turns past the pick, and reads
how much better the seat does under the arm's own choices. Last, for D6, it plays the eight
staged take and defend trials (stages.py writes them, stages.rs plays them) with the arm's AI.
checks.json (beside this file) holds the thresholds; `--out` gets one JSON per map, rival.jsonl,
stages.jsonl and grade.json with every verdict.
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


RIVAL_AFTER = 200


def rival(engine, maps, out):
    """Every seat of every map, led by the arm's planner and by the scripted player."""
    examples = os.path.join(engine, "core", "examples")
    os.makedirs(examples, exist_ok=True)
    shutil.copy(os.path.join(HERE, "rival.rs"), os.path.join(examples, "bench547rival.rs"))
    subprocess.run(["cargo", "build", "-q", "--release", "-p", "engine", "--example", "bench547rival"], cwd=engine, check=True)
    exe = os.path.join(engine, "target", "release", "examples", "bench547rival")
    path = os.path.join(out, "rival.jsonl")
    with open(path, "w") as f:
        for m in maps:
            size, seed = m.split(":")
            seat, seats = 1, 1
            while seat <= seats:
                for mode in ("ai", "greedy"):
                    run = subprocess.run([exe, seed, str(RADIUS[size]), str(RIVAL_AFTER), str(seat), mode], cwd=engine, check=True, capture_output=True, text=True)
                    d = json.loads(run.stdout.strip().splitlines()[-1])
                    d["map"] = m
                    seats = d["civs"]
                    f.write(json.dumps(d) + "\n")
                seat += 1
    return path


def stages(engine, out):
    """The staged take and defend trials, played by the arm's AI."""
    sys.path.insert(0, HERE)
    sys.dont_write_bytecode = True
    import stages as worlds
    trials = os.path.abspath(os.path.join(out, "stages"))
    worlds.write(trials)
    examples = os.path.join(engine, "core", "examples")
    os.makedirs(examples, exist_ok=True)
    shutil.copy(os.path.join(HERE, "stages.rs"), os.path.join(examples, "bench547stages.rs"))
    subprocess.run(["cargo", "build", "-q", "--release", "-p", "engine", "--example", "bench547stages"], cwd=engine, check=True)
    exe = os.path.join(engine, "target", "release", "examples", "bench547stages")
    run = subprocess.run([exe, trials], cwd=engine, check=True, capture_output=True, text=True)
    path = os.path.join(out, "stages.jsonl")
    open(path, "w").write(run.stdout)
    return path


def stages_score(path):
    """How many of the four take trials and the four defend trials the AI chose well."""
    rows = [json.loads(l) for l in open(path) if l.strip()]
    trials = [r for r in rows if "name" in r]
    if not trials:
        return None
    won = lambda kind: sum(1 for r in trials if r["name"].startswith(kind) and r.get("success"))
    return {"staged takes": won("take"), "staged defences": won("defend"),
            "unplayable": [r["name"] for r in trials if not r.get("playable")]}


def rival_score(path):
    """D7's readings: each seat's place and share of Standing under the arm's planner beside the
    same seat under the scripted player's clan choices."""
    by = defaultdict(dict)
    for line in open(path):
        d = json.loads(line)
        by[(d["map"], d["seat"])][d["mode"]] = d
    pairs = [(v["ai"], v["greedy"]) for v in by.values() if "ai" in v and "greedy" in v]
    # A seat where the script changed no move played the same game twice and says nothing.
    changed = [(a, g) for a, g in pairs if g["redirected"] > 0]
    edges = sorted(a["share"] - g["share"] for a, g in changed)
    mid = (edges[(len(edges) - 1) // 2] + edges[len(edges) // 2]) / 2 if edges else 0.0
    n = max(len(changed), 1)
    return {
        "seats": len(pairs),
        "seats the script changed": len(changed),
        "clan moves redirected": sum(g["redirected"] for _, g in pairs),
        "seats the AI beats the script": sum(a["share"] > g["share"] + 1e-9 for a, g in changed) / n,
        "median share edge over the script": mid,
        "mean share edge over the script": sum(edges) / n,
        "place edge over the script": sum(g["place"] - a["place"] for a, g in changed) / n,
        "per map": {m: round(sum(a["share"] - g["share"] for a, g in changed if a["map"] == m) / max(sum(a["map"] == m for a, _ in changed), 1), 4) for m in sorted({a["map"] for a, _ in pairs})},
    }


MOMENT_MAPS = ["small:2", "medium:8"]
MOMENTS_PER_MAP = 6
MOMENT_KINDS = ("pick", "threat", "capital")
OPEN_STEPS = 8


def moments(engine, out, after=300):
    """The judged decision moments: on small 2 and medium 8, the probe with each army's
    surroundings and a save, then six moments a map picked by fixed rules, each with what the army
    had to choose from, what it did, the reasons it gave and what followed. The file names no arm,
    so the judge reads it blind (judge-moments.md)."""
    examples = os.path.join(engine, "core", "examples")
    os.makedirs(examples, exist_ok=True)
    shutil.copy(os.path.join(HERE, "probe.rs"), os.path.join(examples, "bench547.rs"))
    subprocess.run(["cargo", "build", "-q", "--release", "-p", "engine", "--example", "bench547"], cwd=engine, check=True)
    subprocess.run(["cargo", "build", "-q", "--release", "-p", "sansfiat"], cwd=engine, check=True)
    exe = os.path.join(engine, "target", "release", "examples", "bench547")
    cli = os.path.join(engine, "target", "release", "sansfiat")
    picked = []
    for m in MOMENT_MAPS:
        size, seed = m.split(":")
        path = os.path.join(out, f"near-{size}-{seed}.jsonl")
        save = os.path.abspath(os.path.join(out, f"near-{size}-{seed}.json"))
        with open(path, "w") as f:
            subprocess.run([exe, seed, str(RADIUS[size]), str(300 + after), save, "near"], cwd=engine, stdout=f, check=True)
        for mo in pick_moments(frames(path, after), m):
            mo["reasons"] = reasons(cli, save, mo["turn"], mo["army"])
            picked.append(mo)
    path = os.path.join(out, "moments.json")
    json.dump(picked, open(path, "w"), indent=1)
    return path


def reasons(cli, save, turn, army):
    """The army's notes from the turn before the moment to the turn after, newest first."""
    run = subprocess.run([cli, "inspect", save, "--turn", str(turn + 1), f"#{army}"], capture_output=True, text=True)
    try:
        notes = json.loads(run.stdout).get("notes") or []
    except json.JSONDecodeError:
        return []
    return [n["text"] for n in notes if turn - 1 <= n.get("turn", -1) <= turn + 1]


def pick_moments(fs, m):
    """Every moment where an army had a real choice, then MOMENTS_PER_MAP of them by fixed rules.

    - pick: its goal changed, with two or more clan homes not its civ's within OPEN_STEPS steps;
    - threat: a rival army stands on a home of its civ's clans within the army's reach;
    - capital: a rival army is within 4 steps of its civ's capital and none of its armies within 2.
    The same army and kind count once in any 10 turns. Two of each kind are taken, evenly spread
    over the game, and a kind with too few lends its places to the others in MOMENT_KINDS order."""
    cand = {k: [] for k in MOMENT_KINDS}
    last = {}
    prev_dest = {}
    for i, f in enumerate(fs):
        for a in f.get("near", []):
            aid, civ, at, dest, homes, threat = a
            open_ = [h for h in homes if h[1] != civ and h[3] <= OPEN_STEPS]
            hit = [h for h in homes if h[1] == civ and any(c != civ for c in h[4])]
            kinds = []
            if i > 0 and aid in prev_dest and dest != prev_dest[aid] and len(open_) >= 2:
                kinds.append("pick")
            if hit:
                kinds.append("threat")
            if threat and threat[0] is not None and threat[0] <= 4 and threat[1] == 0:
                kinds.append("capital")
            for k in kinds:
                if f["turn"] - last.get((aid, k), -99) < 10:
                    continue
                last[(aid, k)] = f["turn"]
                cand[k].append((i, a))
            prev_dest[aid] = dest
    want = {k: MOMENTS_PER_MAP // len(MOMENT_KINDS) for k in MOMENT_KINDS}
    spare = sum(max(0, want[k] - len(cand[k])) for k in MOMENT_KINDS)
    for k in MOMENT_KINDS:
        want[k] = min(want[k], len(cand[k]))
    for k in MOMENT_KINDS:
        more = min(spare, len(cand[k]) - want[k])
        want[k] += more
        spare -= more
    out = []
    for k in MOMENT_KINDS:
        c, n = cand[k], want[k]
        idx = [round(j * (len(c) - 1) / max(n - 1, 1)) for j in range(n)] if n > 1 else ([len(c) // 2] if n else [])
        for j in idx:
            i, a = c[j]
            out.append(describe(fs, i, a, k, m))
    return sorted(out, key=lambda mo: mo["turn"])


def describe(fs, i, a, kind, m):
    """One moment as the judge reads it: tiles by index, distances in steps."""
    aid, civ, at, dest, homes, threat = a
    f = fs[i]
    capitals = {c[2]: c[0] for c in f["civs"] if c[3] is None}
    open_ = sorted((h for h in homes if h[1] != civ and h[3] <= OPEN_STEPS), key=lambda h: h[3])[:6]
    hit = [h for h in homes if h[1] == civ and any(c != civ for c in h[4])]
    clan_at = {h[0]: h for h in homes}
    goal = "no goal: it stays where it is or forages"
    if dest is not None:
        if dest == at:
            goal = "stays where it is"
        elif dest in capitals:
            goal = f"the capital of civ {capitals[dest]}" + (" (its own)" if capitals[dest] == civ else "")
        elif dest in clan_at:
            h = clan_at[dest]
            goal = f"the clan home at tile {dest}, {h[3]} steps off, " + ("its civ's" if h[1] == civ else "unaligned" if h[1] is None else f"civ {h[1]}'s")
        else:
            goal = f"tile {dest}, not a clan home or capital"
    def tile_of(j):
        if j >= len(fs):
            return None
        return next((u[3] for u in fs[j]["units"] if u[0] == aid), None)
    later = fs[min(i + 10, len(fs) - 1)]
    after = {c[1]: c[2] for c in later["clans"]}
    followed = []
    for h in open_ + hit:
        now = after.get(h[0], h[1])
        if now != h[1]:
            followed.append(f"the clan home at tile {h[0]} went from {h[1] or 'unaligned'} to {now or 'unaligned'}")
    mine = f["standing"].get(str(civ))
    return {
        "map": m, "turn": f["turn"], "turns since the pick": i, "kind": kind, "army": aid, "civ": civ,
        "army people": next((u[5] for u in f["units"] if u[0] == aid), None),
        "at tile": at,
        "its civ's Standing": round(mine, 3) if mine is not None else None,
        "clans it could go for": [{"tile": h[0], "civ": h[1], "people": h[2], "steps": h[3], "armies on it": h[4]} for h in open_],
        "its civ's clans with a rival army on them": [{"tile": h[0], "people": h[2], "steps": h[3], "armies on it": h[4]} for h in hit],
        "nearest rival army to its capital, in steps": threat[0] if threat else None,
        "its armies within 2 steps of its capital": threat[1] if threat else None,
        "what it did": goal,
        "its tile after 1, 5 and 10 turns": [tile_of(i + 1), tile_of(i + 5), tile_of(i + 10)],
        "what followed in 10 turns": followed,
    }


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


def verdicts(games, checks, edge=None, staged=None):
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
    # D7 holds only where the script had clan choices to change: with none, the seat played the
    # same both ways and the line can't be read.
    void = not edge or edge["clan moves redirected"] == 0
    for k in ("seats the AI beats the script", "median share edge over the script"):
        read[k] = float("-inf") if void else edge[k]
    for k in ("staged takes", "staged defences"):
        if staged:
            read[k] = staged[k]
    out = []
    for c in checks:
        if c["reads"] not in read:
            continue
        v = read[c["reads"]]
        if c["kind"] == "at least":
            met = v >= c["met"]
            part = v >= c.get("partly", c["met"])
        else:
            met = v <= c["met"]
            part = v <= c.get("partly", c["met"])
        out.append({"line": c["line"], "check": c["id"], "reads": c["reads"], "value": round(v, 4) if v != float("-inf") else None, "verdict": "met" if met else "partly" if part else "not met"})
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
    ap.add_argument("--rival-read")
    ap.add_argument("--no-rival", action="store_true")
    ap.add_argument("--stages-read")
    ap.add_argument("--no-stages", action="store_true")
    ap.add_argument("--moments", action="store_true", help="only make the judged decision moments")
    a = ap.parse_args()
    os.makedirs(a.out, exist_ok=True)
    if a.moments:
        print(moments(a.engine, a.out, a.after))
        return
    paths = a.read or [probe(a.engine, *(m.split(":")[0], int(m.split(":")[1])), a.after, a.out) for m in a.maps.split(",")]
    games = {os.path.basename(p).removesuffix(".jsonl"): score(p, a.after) for p in paths}
    checks = json.load(open(os.path.join(HERE, "checks.json")))
    rival_path = a.rival_read or (None if a.no_rival or a.read else rival(a.engine, a.maps.split(","), a.out))
    edge = rival_score(rival_path) if rival_path else None
    if not edge:
        checks = [c for c in checks if c["line"] != "D7"]
    stages_path = a.stages_read or (None if a.no_stages or a.read else stages(a.engine, a.out))
    staged = stages_score(stages_path) if stages_path else None
    if not staged:
        checks = [c for c in checks if c["reads"] not in ("staged takes", "staged defences")]
    result = {"games": games, "rival": edge, "staged": staged, "checks": verdicts(games, checks, edge, staged)}
    result["lines"] = lines(result["checks"])
    json.dump(result, open(os.path.join(a.out, "grade.json"), "w"), indent=1)
    for c in result["checks"]:
        print(f'{c["verdict"]:8} {c["line"]:4} {c["check"]:28} {c["reads"]} = {c["value"]}')
    print(" ".join(f"{k}: {v}" for k, v in result["lines"].items()))


if __name__ == "__main__":
    sys.exit(main())
