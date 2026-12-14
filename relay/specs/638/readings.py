"""#638 build-5: the support readings of checks.md, on the seven retro maps, all civs on the AI.

    python3 -I relay/specs/638/readings.py BIN WORKDIR [events|d3|d6|notes|all] [--maps small2,medium8]

BIN is a release `sansfiat` (the piece's or the base's); WORKDIR holds the saves and event files.
Prints markdown tables. Every game runs 200 turns past the pick (`pregameEnded`) or to its end.
`events` is AC1, AC2, AC4, D2, D4 and the Standing at the pick (AC6, D5); `d3` is D3; `d6` is the freed
clans' answers; `notes` samples every army's newest planner note every 20 turns (small 2 and medium 8).
"""
import collections
import concurrent.futures as cf
import json
import os
import subprocess
import sys

MAPS = [("small", 2), ("small", 3), ("small", 6), ("small", 9), ("medium", 8), ("medium", 9), ("large", 8)]
WATCH = 200
WALK_TURNS = 5      # D6: an army "within 5 turns' walk"
TILES_A_TURN = 3    # an army moves three open-plains tiles a turn (notes.md)
# Standing at the pick on the base (base.md), civ order = id order.
BASE_STANDING = {
    ("small", 2): [21.5, 21.2, 8.4], ("small", 3): [13.7, 6.4, 5.4], ("small", 6): [11.5, 9.6, 10.0],
    ("small", 9): [9.9, 6.3, 13.6], ("medium", 8): [5.9, 3.8, 4.2], ("medium", 9): [7.6, 5.1, 5.1],
    ("large", 8): [2.6, 4.3, 2.6],
}
TRAVEL = ("its line", "marching", "arrived", "forages", "went hungry", "raised at", "its pack")


def sh(args):
    return subprocess.run(args, capture_output=True, text=True).stdout


def name(m):
    return "%s %d" % m


def paths(work, m):
    return os.path.join(work, "%s%d.save.json" % m), os.path.join(work, "%s%d.events.json" % m)


def game(bin_, work, m):
    """Run the map to well past its pick; return (events, pick turn, save path)."""
    save, evf = paths(work, m)
    if not os.path.exists(evf):
        out = sh([bin_, "run", "--seed", str(m[1]), "--size", m[0], "--turns", "700", "--events-json", "--save", save])
        open(evf, "w").write(out)
    ev = json.load(open(evf))["events"]
    pick = next(e["turn"] for e in ev if e["kind"] == "pregameEnded")
    end = max(e["turn"] for e in ev)
    return ev, pick, save, end


_MEMO = {}


def inspect(bin_, save, *a):
    k = (bin_, save, a)
    if k not in _MEMO:
        out = sh([bin_, "inspect", save, *a, "--compact"])
        try:
            _MEMO[k] = json.loads(out)
        except ValueError:
            _MEMO[k] = {}
    return _MEMO[k]


def prefetch(bin_, save, calls):
    """Run inspect calls (tuples of args) four at a time into the memo."""
    with cf.ThreadPoolExecutor(4) as ex:
        list(ex.map(lambda a: inspect(bin_, save, *a), sorted(set(calls))))


def hexd(a, b):
    dq, dr = a["q"] - b["q"], a["r"] - b["r"]
    return (abs(dq) + abs(dr) + abs(dq + dr)) // 2


def standing_at_pick(bin_, work, m):
    f = os.path.join(work, "pick-%s%d.json" % m)
    out = subprocess.run([bin_, "play", "--game", f, "--seed", str(m[1]), "--size", m[0], "--civ", "1"],
                         input="", capture_output=True, text=True).stdout
    rows = {}
    for l in out.splitlines():
        l = l.strip()
        if l.startswith("civ ") and "%," in l:
            rows[int(l.split()[1])] = float(l.split("%,")[0].split()[-1])
    return [rows[k] for k in sorted(rows)]


def win(ev, pick):
    return [e for e in ev if pick < e["turn"] <= pick + WATCH]


def table(head, rows):
    out = ["| " + " | ".join(head) + " |", "|" + "---|" * len(head)]
    out += ["| " + " | ".join(str(c) for c in r) + " |" for r in rows]
    return "\n".join(out)


def events_report(bin_, work, maps):
    print("## Clan changes after the pick (events, 200 turns past the pick, all on the AI)\n")
    rows, by_rows, freed_rows, follow = [], [], [], []
    for m in maps:
        ev, pick, save, end = game(bin_, work, m)
        w = win(ev, pick)
        j = collections.Counter(e.get("by") for e in w if e["kind"] == "clanJoined")
        lft = collections.Counter(e.get("by") for e in w if e["kind"] == "clanLeft")
        fr = [e for e in w if e["kind"] == "clanFreed"]
        capfell = sum(1 for e in w if e["kind"] in ("capitalFell", "civFell"))
        taken = sum(1 for e in w if e["kind"] == "claimTaken")
        rows.append((name(m), pick, min(end, pick + WATCH) - pick, dict(j), dict(lft), len(fr), taken))
        # AC1: joins by army per civ; AC2: frees per civ (freer) and lost (other)
        civs = sorted({e["civ"] for e in ev if e["kind"] == "civFounded"})
        for c in civs:
            won = sum(1 for e in w if e["kind"] == "clanJoined" and e.get("by") == "army" and e["civ"] == c)
            freed = sum(1 for e in fr if e["civ"] == c)
            lost = sum(1 for e in fr if e["other"] == c)
            by_rows.append((name(m), c, won, freed, lost,
                            sum(1 for e in w if e["kind"] == "clanJoined" and e.get("by") in ("gift", "trade") and e["civ"] == c)))
        # who took each freed clan next, how, how many turns later
        for e in fr:
            nxt = next((x for x in ev if x["kind"] == "clanJoined" and x["clan"] == e["clan"] and x["turn"] > e["turn"]), None)
            left = next((x for x in ev if x["kind"] == "clanLeft" and x["clan"] == e["clan"] and x["turn"] > e["turn"]), None)
            follow.append((name(m), e, nxt, left, end))
    print(table(["map", "pick", "turns watched", "joined by", "left by", "freed", "claims taken"], rows))
    print("\n### Per civ: won by army, freed (as freer), lost (freed from it), joined by gift/trade\n")
    print(table(["map", "civ", "won by army", "freed", "lost", "gift+trade"], by_rows))
    # AC2: follow-up of each freed clan
    print("\n### Each freed clan: who took it next, how, after how many turns\n")
    summ = collections.defaultdict(collections.Counter)
    gaps = collections.defaultdict(list)
    for mname, e, nxt, left, end in follow:
        k = mname
        if nxt is None or (left and left["turn"] < nxt["turn"]):
            summ[k]["not taken by the window's end"] += 1
            continue
        who = "freer" if nxt["civ"] == e["civ"] else ("freed-from civ" if nxt["civ"] == e["other"] else "third civ")
        summ[k]["%s, by %s" % (who, nxt.get("by"))] += 1
        gaps[(k, who)].append(nxt["turn"] - e["turn"])
    for k in summ:
        print("- %s: %s" % (k, dict(summ[k])))
    print()
    print(table(["map", "taker", "n", "turns later: min / median / max"],
                [(k[0], k[1], len(v), "%d / %d / %d" % (min(v), sorted(v)[len(v) // 2], max(v))) for k, v in sorted(gaps.items())]))
    first = collections.Counter()
    for mname, e, nxt, left, end in follow:
        if nxt and nxt["civ"] == e["civ"] and nxt.get("by") == "army":
            first[nxt["turn"] - e["turn"]] += 1
    print("\nfreed clans the freer's army wins on the very next turn(s), turns later: %s" % dict(sorted(first.items())))

    # AC4, D2, D4
    print("\n## AC4, D2, D4: joins and leaves after the pick by `by`\n")
    allby_j, allby_l = collections.Counter(), collections.Counter()
    for m in maps:
        ev, pick, save, end = game(bin_, work, m)
        w = win(ev, pick)
        allby_j.update(e.get("by") for e in w if e["kind"] == "clanJoined")
        allby_l.update(e.get("by") for e in w if e["kind"] == "clanLeft")
    print("joined, all maps: %s\nleft, all maps: %s\n" % (dict(allby_j), dict(allby_l)))
    print(table(["map", "joined by gift", "by trade", "by land", "left by land"],
                [(name(m), *[sum(1 for e in win(*game(bin_, work, m)[:2]) if e["kind"] == "clanJoined" and e.get("by") == b) for b in ("gift", "trade", "land")],
                  sum(1 for e in win(*game(bin_, work, m)[:2]) if e["kind"] == "clanLeft" and e.get("by") == "land")) for m in maps]))

    # AC6, D5
    print("\n## AC6, D5: Standing at the pick (civ id order) against base.md\n")
    srows = []
    for m in maps:
        s = standing_at_pick(bin_, work, m)
        srows.append((name(m), s, BASE_STANDING.get(m), "holds" if s == BASE_STANDING.get(m) else "DIFFERS"))
    print(table(["map", "now", "base.md", ""], srows))


def d3_report(bin_, work, maps):
    print("\n## D3: every ClaimTaken over a clan's home, and that clan's civ the turn after\n")
    print("`before` is the clan's civ at the end of the turn before the claim was taken, `after` at the end of the turn after. "
          "A change has to be one of the clan's own events (`ClanJoined`/`ClanFreed`/`ClanLeft`) on the turn or the next: "
          "an army that takes land stands on its clans' homes.\n")
    rows = []
    total = same = explained = unexplained = 0
    per_map = []
    for m in maps:
        ev, pick, save, end = game(bin_, work, m)
        w = win(ev, pick)
        taken = [e for e in w if e["kind"] == "claimTaken"]
        prefetch(bin_, save, [("--turn", str(e["turn"]), "--list", "clans") for e in taken])
        pairs = []
        for e in taken:
            for c in inspect(bin_, save, "--turn", str(e["turn"]), "--list", "clans").get("rows", []):
                if c["at"]["tile"] == e["tile"]:
                    pairs.append((e, c))
        prefetch(bin_, save, [("--turn", str(e["turn"] + d), "--id", str(c["id"])) for e, c in pairs for d in (-1, 1)])
        mt = ms = 0
        for e, c in pairs:
            a = inspect(bin_, save, "--turn", str(e["turn"] - 1), "--id", str(c["id"])).get("state", {}).get("civ")
            b = inspect(bin_, save, "--turn", str(e["turn"] + 1), "--id", str(c["id"])).get("state", {}).get("civ")
            cause = [x["kind"] for x in ev if x["clan"] == c["id"] and e["turn"] <= x["turn"] <= e["turn"] + 1
                     and x["kind"] in ("clanJoined", "clanFreed", "clanLeft")]
            mt += 1
            total += 1
            if a == b:
                same += 1
                ms += 1
                state = "unchanged"
            elif cause:
                explained += 1
                state = "changed by its own event: %s" % ", ".join(cause)
            else:
                unexplained += 1
                state = "CHANGED WITH NO EVENT"
            rows.append((name(m), e["turn"], e["tile"], "%s -> %s" % (e["civ"], e["other"]), c["id"], a, b, state))
        per_map.append((name(m), len(taken), mt, ms))
    print(table(["map", "claims taken", "clan homes under them", "civ unchanged"], per_map))
    print()
    print(table(["map", "turn", "tile", "land: loser -> taker", "clan", "before", "after", ""], rows))
    print("\nclan homes under a taken claim: %d; civ unchanged: %d; changed by the clan's own army event: %d; changed with no event: %d"
          % (total, same, explained, unexplained))


def camps(bin_, save, t):
    rows = inspect(bin_, save, "--turn", str(t), "--list", "units").get("rows", [])
    return [r for r in rows if r.get("kind") == "camp" and r.get("people", 0) > 0]


def d6_report(bin_, work, maps):
    print("\n## D6: each ClanFreed of a civ's clan: did it stand on it or win it back within 5 turns, and had it an army in reach\n")
    print("`near` = the freed-from civ had a camp at the end of the freeing turn within %d turns' walk, hex distance <= %d (an upper bound: "
          "terrain slows a walk); `near2` = within 6 steps, two turns, `PLAN.answer`. `answered` = one of its camps was on the clan's home at "
          "some end of turn in the next 5 (stood), or it joined the clan by army in the next 5 (won back).\n" % (WALK_TURNS, WALK_TURNS * TILES_A_TURN))
    rows = []
    agg = collections.Counter()
    for m in maps:
        ev, pick, save, end = game(bin_, work, m)
        fr = [e for e in win(ev, pick) if e["kind"] == "clanFreed"]
        turns = sorted({e["turn"] + d for e in fr for d in range(0, WALK_TURNS + 1) if e["turn"] + d <= end})
        prefetch(bin_, save, [("--turn", str(t), "--list", "units") for t in turns]
                 + [("--turn", str(e["turn"]), "--list", "clans") for e in fr])
        pm = collections.Counter()
        for e in fr:
            x = e["other"]
            at = [r for r in inspect(bin_, save, "--turn", str(e["turn"]), "--list", "units").get("rows", [])
                  if r.get("kind") == "camp" and r.get("people", 0) > 0 and r["civ"] == x]
            tpos = next((c["at"] for c in inspect(bin_, save, "--turn", str(e["turn"]), "--list", "clans").get("rows", [])
                         if c["id"] == e["clan"]), None)
            dist = min((hexd(c["at"], tpos) for c in at), default=None) if tpos else None
            near = dist is not None and dist <= WALK_TURNS * TILES_A_TURN
            near2 = dist is not None and dist <= 2 * TILES_A_TURN
            stood = any(r.get("kind") == "camp" and r["civ"] == x and r["at"]["tile"] == e["tile"] and r.get("people", 0) > 0
                        for d in range(1, WALK_TURNS + 1)
                        for r in inspect(bin_, save, "--turn", str(e["turn"] + d), "--list", "units").get("rows", []))
            back = any(y["kind"] == "clanJoined" and y["clan"] == e["clan"] and y["civ"] == x and y.get("by") == "army"
                       and e["turn"] < y["turn"] <= e["turn"] + WALK_TURNS for y in ev)
            ans = stood or back
            pm["n"] += 1
            pm["near", ans] += near
            pm["far", ans] += not near
            pm["near2", ans] += near2
            pm["stood"] += stood
            pm["back"] += back
        rows.append((name(m), pm["n"], pm["near", True], pm["near", False], pm["far", True], pm["far", False],
                     pm["near2", True], pm["near2", False], pm["stood"], pm["back"]))
        agg.update(pm)
    print(table(["map", "freed", "near, answered", "near, not", "far, answered", "far, not", "near2, answered", "near2, not",
                 "stood on it", "won back"], rows))
    nn = agg["near", True] + agg["near", False]
    n2 = agg["near2", True] + agg["near2", False]
    print("\ntotals: freed %d; with an army within 5 turns' walk: %d, of which answered %d (%.0f%%); without: %d, answered %d"
          % (agg["n"], nn, agg["near", True], 100.0 * agg["near", True] / max(nn, 1), agg["far", True] + agg["far", False], agg["far", True]))
    print("within 6 steps (two turns): %d, answered %d (%.0f%%)" % (n2, agg["near2", True], 100.0 * agg["near2", True] / max(n2, 1)))


def classify(t):
    for k, p in (("win a clan", "wins its"), ("free a rival's", "frees a rival"), ("defend", "threatens"), ("win back", "wins them back"),
                 ("capital", "capital"), ("post", "post"), ("home, no clan worth it", "no clan is worth"), ("muster", "raised")):
        if p in t:
            return k
    return "other"


def notes_report(bin_, work, maps):
    print("\n## D6: each AI civ's armies' newest non-travel note, every 20 turns after the pick\n")
    for m in maps:
        ev, pick, save, end = game(bin_, work, m)
        civnames = {e["civ"]: e["text"].split()[0] for e in ev if e["kind"] == "civFounded"}
        print("### %s (pick %d)\n" % (name(m), pick))
        times = [t for t in range(pick + 20, min(pick + WATCH, end) + 1, 20)]
        prefetch(bin_, save, [("--turn", str(t), "--list", "units") for t in times])
        jobs = [(t, c) for t in times for c in camps(bin_, save, t)]
        prefetch(bin_, save, [("--turn", str(t), "--id", str(c["id"])) for t, c in jobs])

        def one(job):
            t, c = job
            d = inspect(bin_, save, "--turn", str(t), "--id", str(c["id"]))
            n = [x for x in (d.get("notes") or []) if x["turn"] >= t - 1 and not x["text"].startswith(TRAVEL)]
            return (t, c, n[0]["text"] if n else "-")
        res = [one(j) for j in jobs]
        kinds = collections.defaultdict(collections.Counter)
        for t, c, text in res:
            kinds[c["civ"]][classify(text) if text != "-" else "travel only"] += 1
        for civ in sorted(kinds):
            print("- %s (%d): %s" % (civnames.get(civ, civ), civ, dict(kinds[civ])))
        print("\n```")
        for t in times:
            print("turn %d" % t)
            for tt, c, text in res:
                if tt == t:
                    print("  #%s %s %.1f: %s" % (c["id"], civnames.get(c["civ"], c["civ"]), c["people"], text[:110]))
        print("```\n")


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    bin_, work = os.path.abspath(args[0]), os.path.abspath(args[1])
    mode = args[2] if len(args) > 2 else "all"
    os.makedirs(work, exist_ok=True)
    maps = MAPS
    for a in sys.argv[1:]:
        if a.startswith("--maps="):
            want = a.split("=", 1)[1].split(",")
            maps = [m for m in MAPS if "%s%d" % m in want]
    # run the games in parallel first
    with cf.ThreadPoolExecutor(4) as ex:
        list(ex.map(lambda m: game(bin_, work, m), maps))
    if mode in ("events", "all"):
        events_report(bin_, work, maps)
    if mode in ("d3", "all"):
        d3_report(bin_, work, maps)
    if mode in ("d6", "all"):
        d6_report(bin_, work, maps)
    if mode in ("notes", "all"):
        notes_report(bin_, work, [m for m in maps if m in (("small", 2), ("medium", 8))])


main()
