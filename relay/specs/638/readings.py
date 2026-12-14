"""#638 build-5's readings: the support lines of checks.md that name readings.md.

    python3 -I relay/specs/638/readings.py PIECE_BIN BASE_BIN DIR > OUT.md

PIECE_BIN and BASE_BIN are `sansfiat` built on relay/647 and on origin/relay/638-base. DIR holds (or gets) the
games: `run --events-json` on the seven retro maps, all on the AI, to 200 turns past the pick, on both binaries,
and the piece's saves (for `inspect --turn`), plus `piece.json(.gz)` and `base.json(.gz)` from
`sweep --judge --json`. Prints markdown sections; readings.md quotes them.

Event turns: an event of turn T shows in `inspect --turn T+1` (the state after it).
"""
import gzip, json, os, subprocess, sys
from collections import Counter, defaultdict
from concurrent.futures import ThreadPoolExecutor
from statistics import median

PIECE, BASE, DIR = sys.argv[1], sys.argv[2], sys.argv[3]
MAPS = [("small", 2), ("small", 3), ("small", 6), ("small", 9), ("medium", 8), ("medium", 9), ("large", 8)]
NAME = lambda m: f"{m[0]} {m[1]}"
WALK = 10  # hex steps taken as "5 turns' walk": UNIT.labour is 3.5 days a turn, a step 1 to 2 days on most ground


def sh(*a):
    return subprocess.run(a, capture_output=True, text=True, check=True).stdout


def load(path):
    if os.path.exists(path + ".gz"):
        return json.load(gzip.open(path + ".gz"))
    return json.load(open(path))


sweep = {"piece": load(os.path.join(DIR, "piece.json")), "base": load(os.path.join(DIR, "base.json"))}
PICK = {(m["size"], m["seed"]): m["pick"] for m in sweep["piece"]["maps"]}


def games():
    def one(m):
        size, seed = m
        t = str(PICK[m] + 200)
        ev, sv, bev = (os.path.join(DIR, f) for f in (f"{size}-{seed}.ev.json", f"{size}-{seed}.save.json", f"base-{size}-{seed}.ev.json"))
        if not os.path.exists(ev):
            with open(ev, "w") as f:
                f.write(sh(PIECE, "run", "--seed", str(seed), "--size", size, "--turns", t, "--save", sv, "--events-json"))
        if not os.path.exists(bev):
            with open(bev, "w") as f:
                f.write(sh(BASE, "run", "--seed", str(seed), "--size", size, "--turns", t, "--events-json"))
    with ThreadPoolExecutor(4) as ex:
        list(ex.map(one, MAPS))


games()
EV = {m: json.load(open(os.path.join(DIR, f"{m[0]}-{m[1]}.ev.json")))["events"] for m in MAPS}
BEV = {m: json.load(open(os.path.join(DIR, f"base-{m[0]}-{m[1]}.ev.json")))["events"] for m in MAPS}
SAVE = {m: os.path.join(DIR, f"{m[0]}-{m[1]}.save.json") for m in MAPS}


def after(m, ev):
    p = PICK[m]
    return [e for e in ev if p < e["turn"] <= p + 200]


def civs(ev):
    return {e["civ"]: e["text"].split(" ")[0] for e in ev if e["kind"] == "civFounded"}


_cache = {}


def inspect(m, turn, *what):
    k = (m, turn, what)
    if k not in _cache:
        try:
            _cache[k] = json.loads(sh(PIECE, "inspect", SAVE[m], "--turn", str(turn), *what, "--compact"))
        except subprocess.CalledProcessError:
            _cache[k] = None
    return _cache[k]


def hexd(a, b):
    dq, dr = a["q"] - b["q"], a["r"] - b["r"]
    return max(abs(dq), abs(dr), abs(dq + dr))


def out(*a):
    print(*a)


# ---------------------------------------------------------------- 1. the sweep
def pct(x):
    return f"{100 * x:.1f}%"


def sweep_section():
    out("## The sweep (`sweep --judge --json`), piece against the base\n")
    out("Led table: the led civ's Standing at its game's end and its place, for each leader; unled is the all-AI run.")
    out("The base has no Reach and no unled run (`—`).\n")
    out("| map | civ | Reach | AI-led | idle | unled | base AI-led | base idle |")
    out("|---|---|---|---|---|---|---|---|")
    bmaps = {(m["size"], m["seed"]): m for m in sweep["base"]["maps"]}
    cell = lambda r: "—" if r is None else f"{pct(r['standing'])} #{r['rank']}" + (" (fell)" if r.get("fell") else "")
    for m in sweep["piece"]["maps"]:
        k = (m["size"], m["seed"])
        names = civs(EV[k])
        bl = {g["civ"]: g for g in bmaps[k]["led"]}
        for g in m["led"]:
            b = bl.get(g["civ"], {})
            out(f"| {m['size']} {m['seed']} | {names.get(g['civ'], g['civ'])} | {cell(g.get('reach'))} | {cell(g['auto'])} | {cell(g['idle'])} | {cell(g.get('unled'))} | {cell(b.get('auto'))} | {cell(b.get('idle'))} |")
    out("")
    tp, tb = sweep["piece"]["total"], sweep["base"]["total"]
    out("Totals (base → piece):\n")
    out("| total | base | piece |")
    out("|---|---|---|")
    rows = [("doubt", k) for k in ("lead_changes", "maps_with_lead_change", "swings", "spread_200")]
    rows += [("end", k) for k in ("capitals_fallen", "early", "turns_mean")]
    rows += [("standing", k) for k in ("top_200", "aligned_200")]
    rows += [("led", k) for k in ("standing", "idle_standing", "over_idle", "ahead_of_idle", "fell", "won", "reach_standing", "unled_standing", "reach_over_auto", "reach_ahead_of_auto", "reach_fell", "reach_won")]
    rows += [("health", k) for k in ("panics", "digest_mismatches", "pregame_by_centres")]
    for s, k in rows:
        f = lambda t: "—" if k not in t.get(s, {}) else (f"{t[s][k]:.3f}" if isinstance(t[s][k], float) else str(t[s][k]))
        out(f"| {s}.{k} | {f(tb)} | {f(tp)} |")
    out(f"\nPanics: base {len(sweep['base']['panics'])}, piece {len(sweep['piece']['panics'])}.\n")
    out("Health per map (pre-game ended by centres, digest mismatches):\n")
    out("| map | pick | pregame_by_centres | digest_mismatches | end |")
    out("|---|---|---|---|---|")
    for m in sweep["piece"]["maps"]:
        e = m["end"]["over"] or {}
        out(f"| {m['size']} {m['seed']} | {m['pick']} | {m['health']['pregame_by_centres']} | {m['health']['digest_mismatches']} | {e.get('why')} at {e.get('turn')}, capitals fallen {m['end']['capitals_fallen']} |")
    out("")
    out("Clan motion per map, the led civs summed per leader (won / freed / lost / gift / trade), with `base.md`'s joins by land:\n")
    out("| map | Reach | AI-led | idle | unled (all three civs, all-AI) | base: joined by land / gift / trade |")
    out("|---|---|---|---|---|---|")
    basemd = {"small 2": "30 / 1 / 1", "small 3": "54 / 0 / 0", "small 6": "28 / 0 / 6", "small 9": "45 / 5 / 0", "medium 8": "19 / 0 / 0", "medium 9": "35 / 1 / 0", "large 8": "41 / 0 / 2"}
    for m in sweep["piece"]["maps"]:
        def s(lead):
            c = Counter()
            for g in m["led"]:
                r = g.get(lead)
                if r and r.get("clans"):
                    c.update({k: v for k, v in r["clans"].items() if k != "id"})
            return f"{c['won']} / {c['freed']} / {c['lost']} / {c['gift']} / {c['trade']}"
        out(f"| {m['size']} {m['seed']} | {s('reach')} | {s('auto')} | {s('idle')} | {s('unled')} | {basemd[NAME((m['size'], m['seed']))]} |")
    out("")


# ---------------------------------------------------------------- 2. AC1, AC2
def ac12():
    out("## AC1, AC2: clans won by army and freed, all on the AI, 200 turns past the pick\n")
    out("Per civ: joined by army, freed by it, freed from it (lost). Then every freed clan: who took it next, how, how many turns later.\n")
    out("| map | civ | won by army | freed | lost |")
    out("|---|---|---|---|---|")
    nexts = {}
    for m in MAPS:
        ev = after(m, EV[m])
        names = civs(EV[m])
        c = defaultdict(Counter)
        for e in ev:
            if e["kind"] == "clanJoined" and e.get("by") == "army":
                c[e["civ"]]["won"] += 1
            if e["kind"] == "clanFreed":
                c[e["civ"]]["freed"] += 1
                c[e["other"]]["lost"] += 1
        for civ in sorted(names):
            out(f"| {NAME(m)} | {names[civ]} | {c[civ]['won']} | {c[civ]['freed']} | {c[civ]['lost']} |")
        # each freeing: the next join of the clan
        nx = Counter()
        lag = defaultdict(list)
        end = PICK[m] + 200
        for i, e in enumerate(ev):
            if e["kind"] != "clanFreed":
                continue
            j = next((x for x in ev[i + 1:] if x["clan"] == e["clan"] and x["kind"] in ("clanJoined", "clanFreed")), None)
            if j is None or j["kind"] != "clanJoined":
                nx["none by the end" if j is None else "freed again"] += 1
                continue
            who = "the freer" if j["civ"] == e["civ"] else ("the civ it left" if j["civ"] == e["other"] else "a third civ")
            key = f"{who} by {j.get('by')}"
            nx[key] += 1
            lag[key].append(j["turn"] - e["turn"])
        nexts[m] = (nx, lag)
    out("\nWho took each freed clan next (count; median and max turns after the freeing):\n")
    out("| map | freed | " + " | ".join(["the freer by army", "the civ it left by army", "a third civ by army", "by gift or trade", "none by the end"]) + " |")
    out("|---|---|---|---|---|---|---|")
    for m in MAPS:
        nx, lag = nexts[m]
        f = lambda k: f"{nx[k]}" + (f" ({median(lag[k]):g}, {max(lag[k])})" if lag[k] else "")
        gt = sum(v for k, v in nx.items() if k.endswith("gift") or k.endswith("trade"))
        out(f"| {NAME(m)} | {sum(nx.values())} | {f('the freer by army')} | {f('the civ it left by army')} | {f('a third civ by army')} | {gt} | {nx['none by the end']} |")
    tot = Counter()
    for m in MAPS:
        tot.update(nexts[m][0])
    out(f"\nAll seven: {dict(tot)}. A freer that wins it on the very next turn shows as 1.\n")


# ---------------------------------------------------------------- 3. AC4, D2, D4
def by_kind(ev):
    c = Counter()
    for e in ev:
        if e["kind"] in ("clanJoined", "clanLeft"):
            c[(e["kind"], e.get("by") or "none")] += 1
        elif e["kind"] == "clanFreed":
            c[("clanFreed", "army")] += 1
    return c


def ac4():
    out("## AC4, D2, D4: every clan join, leave and freeing after the pick, by `by`\n")
    out("| map | piece: joined army / gift / trade / land / other | left (by) | freed | base: joined land / gift / trade, left land |")
    out("|---|---|---|---|---|")
    land = 0
    for m in MAPS:
        c, b = by_kind(after(m, EV[m])), by_kind(after(m, BEV[m]))
        other = sum(v for (k, by), v in c.items() if k == "clanJoined" and by not in ("army", "gift", "trade", "land"))
        left = ", ".join(f"{by} {v}" for (k, by), v in sorted(c.items()) if k == "clanLeft") or "0"
        land += c[("clanJoined", "land")] + c[("clanLeft", "land")]
        out(f"| {NAME(m)} | {c[('clanJoined','army')]} / {c[('clanJoined','gift')]} / {c[('clanJoined','trade')]} / {c[('clanJoined','land')]} / {other} | {left} | {c[('clanFreed','army')]} | {b[('clanJoined','land')]} / {b[('clanJoined','gift')]} / {b[('clanJoined','trade')]}, {b[('clanLeft','land')]} |")
    out(f"\nJoins and leaves by land on the piece, all seven maps: {land}.\n")
    # clanLeft carries a by; anything but gift/trade is listed
    odd = [(NAME(m), e["turn"], e["text"]) for m in MAPS for e in after(m, EV[m]) if e["kind"] == "clanLeft" and e.get("by") not in ("gift", "trade")]
    out(f"Leaves not by gift or trade: {len(odd)}" + ("".join(f"\n- {n} t{t}: {x}" for n, t, x in odd[:20])) + "\n")


# ---------------------------------------------------------------- 4. AC6
def ac6():
    out("## AC6, D5: Standing at the pick (`play --civ 1` on the piece, its standing lines) against `base.md`\n")
    base = {"small 2": "Red 21.5, Blue 21.2, Gold 8.4", "small 3": "Red 13.7, Blue 6.4, Gold 5.4", "small 6": "Red 11.5, Gold 10.0, Blue 9.6",
            "small 9": "Gold 13.6, Red 9.9, Blue 6.3", "medium 8": "Red 5.9, Gold 4.2, Blue 3.8", "medium 9": "Red 7.6, Gold 5.1, Blue 5.1", "large 8": "Blue 4.3, Gold 2.6, Red 2.6"}
    out("| map | piece | base.md | same |")
    out("|---|---|---|---|")
    same = 0
    for m in MAPS:
        g = os.path.join(DIR, f"pick-{m[0]}-{m[1]}.json")
        for f in (g, g + ".lines.jsonl"):
            if os.path.exists(f):
                os.remove(f)
        sh(PIECE, "play", "--game", g, "--seed", str(m[1]), "--size", m[0], "--civ", "1")
        view = subprocess.run([PIECE, "play", "--game", g], input="", capture_output=True, text=True).stdout.splitlines()
        i = next(k for k, l in enumerate(view) if l.startswith("standing, share"))
        rows = []
        for l in view[i + 1:i + 4]:
            w = l.split()
            rows.append((float(w[3].rstrip("%,")), w[2]))
        rows.sort(key=lambda r: -r[0])
        s = ", ".join(f"{n} {v:.1f}" for v, n in rows)
        ok = set(s.split(", ")) == set(base[NAME(m)].split(", "))
        same += ok
        out(f"| {NAME(m)} | {s} | {base[NAME(m)]} | {'yes' if ok else 'NO'} |")
    out(f"\n{same} of 7 maps give the base's Standing at the pick.\n")


# ---------------------------------------------------------------- 5. D3
def d3():
    out("## D3: every `ClaimTaken` whose tile is a clan's home, and that clan's civ the turn after\n")
    out("The event names one tile of the land taken. For each such tile that is a clan's home (inspect the tile the turn after),")
    out("the clan's civ before the take (`inspect --turn T`) and the turn after (`--turn T+2`), and any join or freeing of it between.\n")
    out("| map | ClaimTaken | over a clan's home | clans there | civ unchanged | changed by army (event) | changed otherwise |")
    out("|---|---|---|---|---|---|---|")
    odd = []
    for m in MAPS:
        ev = after(m, EV[m])
        taken = [e for e in ev if e["kind"] == "claimTaken"]
        homes = clans_n = same = army = other = 0
        def look(e):
            t = inspect(m, e["turn"] + 1, "--tile", str(e["tile"]))
            return e, (t or {}).get("here", {}).get("clans", [])
        with ThreadPoolExecutor(4) as ex:
            looked = list(ex.map(look, taken))
        for e, cl in looked:
            if not cl:
                continue
            homes += 1
            for c in cl:
                clans_n += 1
                a = inspect(m, e["turn"], f"#{c}")
                b = inspect(m, e["turn"] + 2, f"#{c}")
                if a is None or b is None:
                    continue
                if a["civ"] == b["civ"]:
                    same += 1
                    continue
                moved = [x for x in ev if x["clan"] == c and e["turn"] <= x["turn"] <= e["turn"] + 1 and x["kind"] in ("clanJoined", "clanFreed", "clanLeft")]
                if moved and all(x["kind"] == "clanFreed" or x.get("by") == "army" for x in moved):
                    army += 1
                else:
                    other += 1
                    odd.append((NAME(m), e["turn"], c, a["civ"], b["civ"], [x["text"] for x in moved]))
        out(f"| {NAME(m)} | {len(taken)} | {homes} | {clans_n} | {same} | {army} | {other} |")
    out("")
    for o in odd:
        out(f"- {o[0]} turn {o[1]} clan {o[2]}: {o[3]} → {o[4]}: {o[5]}")
    out("")


# ---------------------------------------------------------------- 6. D6
def d6():
    out("## D6: each freeing of an AI civ's clan, and whether that civ answered within 5 turns\n")
    out(f"Answered: the civ it left won it back by army, or had an army on its home, within 5 turns of the freeing.")
    out(f"Near: the civ had an army (a camp, not a scout) within {WALK} steps of the home on the turn after the freeing (5 turns' walk, roughly).\n")
    out("| map | civ | freed from it | near | near and answered | far | far and answered | won back by army (any time) |")
    out("|---|---|---|---|---|---|---|---|")
    for m in MAPS:
        ev = after(m, EV[m])
        names = civs(EV[m])
        st = defaultdict(Counter)
        frees = [(i, e) for i, e in enumerate(ev) if e["kind"] == "clanFreed" and e["other"] is not None]
        def units(t):
            r = inspect(m, t, "--list", "units")
            return [u for u in (r or {}).get("rows", []) if u["kind"] == "camp"]
        need = sorted({e["turn"] + k for _, e in frees for k in range(1, 7)})
        with ThreadPoolExecutor(4) as ex:
            U = dict(zip(need, ex.map(units, need)))
        for i, e in frees:
            civ, home = e["other"], e["tile"]
            s = st[civ]
            s["freed"] += 1
            t0 = e["turn"]
            hq = next((u["at"] for u in U[t0 + 1] if u["at"]["tile"] == home), None)
            if hq is None:
                # the home's place: the freer's army stands on it
                hq = (inspect(m, t0 + 1, "--tile", str(home)) or {}).get("at")
            near = hq is not None and any(u["civ"] == civ and hexd(u["at"], hq) <= WALK for u in U[t0 + 1])
            later = [x for x in ev[i + 1:] if x["clan"] == e["clan"] and x["kind"] in ("clanJoined", "clanFreed")]
            back = next((x for x in later if x["kind"] == "clanJoined"), None)
            won_back = back is not None and back["civ"] == civ and back.get("by") == "army"
            soon = won_back and back["turn"] - t0 <= 5
            stood = any(u["civ"] == civ and u["at"]["tile"] == home for k in range(1, 7) for u in U[t0 + k])
            ans = soon or stood
            s["near" if near else "far"] += 1
            s[("near" if near else "far") + "_ans"] += ans
            s["back"] += won_back
        for civ in sorted(names):
            s = st[civ]
            out(f"| {NAME(m)} | {names[civ]} | {s['freed']} | {s['near']} | {s['near_ans']} | {s['far']} | {s['far_ans']} | {s['back']} |")
    out("")


def reasons():
    out("## D6: each AI civ's armies' latest reason, every 20 turns from the pick (small 2, medium 8)\n")
    for m in [("small", 2), ("medium", 8)]:
        names = civs(EV[m])
        out(f"### {NAME(m)}\n")
        out("| turn | army | civ | people | at | latest note |")
        out("|---|---|---|---|---|---|")
        for t in range(PICK[m] + 20, PICK[m] + 201, 20):
            for u in [u for u in (inspect(m, t, "--list", "units") or {}).get("rows", []) if u["kind"] == "camp"]:
                d = inspect(m, t, f"#{u['id']}") or {}
                n = (d.get("notes") or [{}])[0]
                out(f"| {t} | {u['id']} | {names.get(u['civ'], u['civ'])} | {u['people']:.0f} | ({u['at']['q']}, {u['at']['r']}) | t{n.get('turn', '?')}: {n.get('text', '—')} |")
        out("")


section = sys.argv[4] if len(sys.argv) > 4 else "all"
for name, f in [("sweep", sweep_section), ("ac12", ac12), ("ac4", ac4), ("ac6", ac6), ("d3", d3), ("d6", d6), ("reasons", reasons)]:
    if section in ("all", name):
        f()
