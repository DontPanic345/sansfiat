"""#638 build-5: the event readings behind readings.md.

    python3 -I relay/specs/638/readings.py [--piece BIN] [--base BIN] [--sweep PIECE.json] [--out FILE]

The seven retro maps, every civ on the AI, 200 turns past the pick, on the piece's binary (and the base's for
the gift/trade, claim and Standing comparisons). It writes markdown to --out (stdout by default): AC1/AC2 joins
and freed clans, AC4/D2 `by` after the pick, AC6/D5 Standing at the pick, D3 claims taken over a clan's home,
D4 gift and trade joins, D6 answers and the armies' reasons.

An army "within 5 turns' walk" is read as within 5 tiles (hex distance) of the clan's home the turn before it
was freed: an army walks a tile a turn. (`inspect --turn N` shows the world as turn N begins, so a turn's events are seen at N + 1.)
"""

import argparse
import collections
import json
import os
import re
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
MAPS = [("small", 2), ("small", 3), ("small", 6), ("small", 9), ("medium", 8), ("medium", 9), ("large", 8)]
REASON_MAPS = [("small", 2), ("medium", 8)]
ANSWER = 5

ap = argparse.ArgumentParser()
ap.add_argument("--piece", default=os.path.join(ROOT, "engine/target/release/sansfiat"))
ap.add_argument("--base", default="/tmp/base/engine/target/release/sansfiat")
ap.add_argument("--sweep", default=os.path.join(ROOT, "relay/specs/638/sweep-piece.json.gz"))
ap.add_argument("--out", default="-")
ap.add_argument("--tables", action="store_true", help="only the sweep tables, from the two gzipped sweep JSONs")
args = ap.parse_args()


def sh(*cmd, stdin=None):
    return subprocess.run(cmd, input=stdin, capture_output=True, text=True, check=False).stdout


def load_sweep(path):
    import gzip

    op = gzip.open if path.endswith(".gz") else open
    with op(path, "rt") as f:
        return json.load(f)


picks = {(m["size"], m["seed"]): m["pick"] for m in load_sweep(args.sweep)["maps"]}


def events(binary, size, seed, turns, save=None):
    cmd = [binary, "run", "--seed", str(seed), "--size", size, "--turns", str(turns), "--events-json"]
    if save:
        cmd += ["--save", save]
    return json.loads(sh(*cmd))["events"]


def inspect(binary, save, turn, *what):
    out = sh(binary, "inspect", save, "--turn", str(turn), *what, "--compact")
    return json.loads(out) if out.strip() else None


def standing_at_pick(binary, size, seed):
    with tempfile.TemporaryDirectory() as d:
        out = sh(binary, "play", "--game", os.path.join(d, "g.json"), "--seed", str(seed), "--size", size, "--civ", "1", stdin="")
    return {m[1]: float(m[2]) for m in re.finditer(r"civ \d+ (\w+) ([\d.]+)%", out)}


def hexd(a, b):
    dq, dr = a["q"] - b["q"], a["r"] - b["r"]
    return max(abs(dq), abs(dr), abs(dq + dr))


def civ_names(binary, save, turn):
    rows = inspect(binary, save, turn, "--list", "civs")["rows"]
    return {r["id"]: r["name"] for r in rows}


def read_map(size, seed):
    pick = picks[(size, seed)]
    end = pick + 200
    tmp = tempfile.mkdtemp(prefix=f"r-{size}{seed}-")
    save = os.path.join(tmp, "g.json")
    ev = events(args.piece, size, seed, end, save)
    after = [e for e in ev if e["turn"] >= pick]
    last = max((e["turn"] for e in ev), default=0)
    r = {"size": size, "seed": seed, "pick": pick, "last_turn": last}
    names = civ_names(args.piece, save, pick)
    r["names"] = names
    r["joined_by"] = collections.Counter(e.get("by") for e in after if e["kind"] == "clanJoined")
    r["left_by"] = collections.Counter(e.get("by") for e in after if e["kind"] == "clanLeft")
    r["joined_by_civ"] = collections.Counter((e["civ"], e.get("by")) for e in after if e["kind"] == "clanJoined")
    r["freed_by_civ"] = collections.Counter(e["civ"] for e in after if e["kind"] == "clanFreed")
    r["freed_from_civ"] = collections.Counter(e["other"] for e in after if e["kind"] == "clanFreed")
    r["claims_taken"] = sum(1 for e in after if e["kind"] == "claimTaken")
    r["fell"] = sorted({names.get(e["civ"], e["civ"]) for e in after if e["kind"] == "capitalFell"})
    r["capitals_fell"] = sum(1 for e in after if e["kind"] == "capitalFell")

    # AC2: who took each freed clan next, how and when (the clan's next join, or left, after its freeing)
    freed = [e for e in after if e["kind"] == "clanFreed"]
    nxt = []
    for f in freed:
        later = [e for e in after if e["clan"] == f["clan"] and e["turn"] >= f["turn"] and e["kind"] in ("clanJoined", "clanLeft", "clanFreed") and e is not f]
        n = None
        for e in later:
            if e["kind"] == "clanFreed":
                n = ("freed again", e["civ"], e["turn"] - f["turn"])
            elif e["kind"] == "clanJoined":
                n = (e["by"], e["civ"], e["turn"] - f["turn"])
            else:
                n = (e["by"] + " (left)", e["other"], e["turn"] - f["turn"])
            break
        nxt.append((f, n))
    r["freed_next"] = nxt

    # D3: claims taken over a clan's home
    r["d3"] = d3(save, after, size, seed)
    # D6: answers to freed AI clans
    r["d6"] = d6(save, freed, after)
    if (size, seed) in REASON_MAPS:
        r["reasons"] = reasons(save, pick, last, names)
    return r


_cache = {}


def listed(save, turn, kind):
    key = (save, turn, kind)
    if key not in _cache:
        _cache[key] = inspect(args.piece, save, turn, "--list", kind)["rows"]
    return _cache[key]


def clan_homes(save, turn):
    return {c["id"]: c["at"] for c in listed(save, turn, "clans")}


def clan_civ(save, turn, cid):
    i = inspect(args.piece, save, turn, f"#{cid}")
    if i is None:
        return ("gone", None)  # the clan merged away
    return i["state"]["civ"], i["state"]["freed"]


def d3(save, after, size, seed):
    rows = []
    for e in (x for x in after if x["kind"] == "claimTaken"):
        t = e["turn"]
        loser, taker = e["civ"], e["other"]
        # `inspect --turn N` shows the world as turn N begins: what turn T's step did is seen at T + 1.
        before = set(inspect(args.piece, save, t, f"#{loser}")["state"]["claim"])
        now = set(inspect(args.piece, save, t + 1, f"#{loser}")["state"]["claim"])
        lost = before - now
        homes = clan_homes(save, t)
        over = [cid for cid, at in homes.items() if at["tile"] in lost]
        clans = []
        for cid in over:
            b = clan_civ(save, t, cid)
            a = clan_civ(save, t + 1, cid)
            n = clan_civ(save, t + 2, cid)
            explained = [x["kind"] for x in after if x["clan"] == cid and t <= x["turn"] <= t + 1 and x["kind"] in ("clanJoined", "clanLeft", "clanFreed")]
            # a civ that falls drops its clans (D2: "or when its civ falls")
            explained += ["civFell" for x in after if x["kind"] in ("capitalFell", "civFell") and x["civ"] == b[0] and t <= x["turn"] <= t + 1]
            if "gone" in (b[0], a[0], n[0]):
                continue
            clans.append((cid, b[0], a[0], n[0], explained))
        rows.append({"turn": t, "loser": loser, "taker": taker, "lost_tiles": len(lost), "clans": clans})
    return rows


def d6(save, freed, after):
    rows = []
    for f in freed:
        t, cid, owner = f["turn"], f["clan"], f["other"]
        if owner is None:
            continue
        home = clan_homes(save, t).get(cid) or clan_homes(save, t + 1).get(cid)
        if home is None:
            continue  # the clan merged away the turn it was freed
        walk = None
        for back in (t,):
            units = listed(save, back, "units")
            near = [hexd(u["at"], home) for u in units if u["civ"] == owner and u["kind"] == "camp"]
            if near:
                walk = min(near)
                break
        stood = False
        for k in range(1, ANSWER + 1):
            units = listed(save, t + 1 + k, "units")
            if any(u["civ"] == owner and u["kind"] == "camp" and u["at"]["tile"] == home["tile"] for u in units):
                stood = True
                break
        won_back = any(x["kind"] == "clanJoined" and x["clan"] == cid and x["civ"] == owner and t < x["turn"] <= t + ANSWER for x in after)
        rows.append({"turn": t, "clan": cid, "freer": f["civ"], "owner": owner, "walk": walk, "reach": walk is not None and walk <= ANSWER, "stood": stood, "won_back": won_back})
    return rows


def reasons(save, pick, last, names):
    out = []
    for t in range(pick, min(last, pick + 200) + 1, 20):
        units = listed(save, t, "units")
        for u in units:
            if u["kind"] != "camp":
                continue
            info = inspect(args.piece, save, t, f"#{u['id']}")
            notes = sorted(info.get("notes", []), key=lambda n: n["turn"])
            note = notes[-1] if notes else None
            out.append((t, names.get(u["civ"], u["civ"]), u["id"], round(u["people"], 1), u["at"]["q"], u["at"]["r"], note))
    return out


def main():
    with ThreadPoolExecutor(4) as ex:
        results = list(ex.map(lambda m: read_map(*m), MAPS))
        base_ev = list(ex.map(lambda m: events(args.base, m[0], m[1], picks[m] + 200), MAPS))
        st_piece = list(ex.map(lambda m: standing_at_pick(args.piece, *m), MAPS))
        st_base = list(ex.map(lambda m: standing_at_pick(args.base, *m), MAPS))
    out = []
    w = out.append

    w("## Events, all on the AI, 200 turns past the pick\n")
    w("`sansfiat run --events-json` to pick+200 on each retro map; events from the pick on. Base = `origin/relay/638-base`.\n")
    w("### AC1, AC2: clans won and freed by army\n")
    w("| map | joined by army | freed | civ: won by army / freed / freed from | capitals fallen |")
    w("|---|---|---|---|---|")
    for r in results:
        per = []
        for cid, nm in sorted(r["names"].items()):
            per.append(f"{nm} {r['joined_by_civ'][(cid, 'army')]} / {r['freed_by_civ'][cid]} / {r['freed_from_civ'][cid]}")
        w(f"| {r['size']} {r['seed']} | {r['joined_by']['army']} | {sum(r['freed_by_civ'].values())} | " + "; ".join(per) + f" | {', '.join(r['fell']) or '-'} |")
    w("\nWhat took each freed clan next (the clan's next join or leave after the freeing; turns later):\n")
    w("| map | freed | taken next by army | by gift | by trade | freed again | nobody by pick+200 | same civ it left (army) | same civ it left (gift/trade) | turns later: median / max |")
    w("|---|---|---|---|---|---|---|---|---|---|")
    for r in results:
        c = collections.Counter()
        gaps = []
        for f, n in r["freed_next"]:
            if n is None:
                c["none"] += 1
                continue
            how, civ, gap = n
            gaps.append(gap)
            if how == "army":
                c["army"] += 1
                if civ == f["other"]:
                    c["army_back"] += 1
            elif how.startswith("gift") or how.startswith("trade"):
                c[how.split()[0]] += 1
                if civ == f["other"]:
                    c["lean_back"] += 1
            else:
                c["again"] += 1
        gaps.sort()
        med = gaps[len(gaps) // 2] if gaps else "-"
        w(f"| {r['size']} {r['seed']} | {len(r['freed_next'])} | {c['army']} | {c['gift']} | {c['trade']} | {c['again']} | {c['none']} | {c['army_back']} | {c['lean_back']} | {med} / {gaps[-1] if gaps else '-'} |")
    w("")

    w("### AC4, D2: `by` of every join and leave after the pick\n")
    w("| map | joined by | left by | `land` |")
    w("|---|---|---|---|")
    bad = 0
    for r in results:
        bad += r["joined_by"]["land"] + r["left_by"]["land"]
        w(f"| {r['size']} {r['seed']} | {dict(r['joined_by'])} | {dict(r['left_by'])} | {r['joined_by']['land'] + r['left_by']['land']} |")
    w(f"\nJoins or leaves by `land` on the seven maps: {bad}. The base's:\n")
    w("| map | base joined by | base left by |")
    w("|---|---|---|")
    for m, be in zip(MAPS, base_ev):
        aft = [e for e in be if e["turn"] >= picks[m]]
        j = collections.Counter(e.get("by") for e in aft if e["kind"] == "clanJoined")
        l = collections.Counter(e.get("by") for e in aft if e["kind"] == "clanLeft")
        w(f"| {m[0]} {m[1]} | {dict(j)} | {dict(l)} |")
    w("")

    w("### AC6, D5: Standing at the pick (civ 1 led, text view), piece beside base\n")
    w("| map | piece | base | same |")
    w("|---|---|---|---|")
    for m, a, b in zip(MAPS, st_piece, st_base):
        w(f"| {m[0]} {m[1]} | {a} | {b} | {'yes' if a == b else 'NO'} |")
    w("")

    w("### D3: claims taken over a clan's home\n")
    w("For each `ClaimTaken` the tiles the loser's claim lost that turn (its claim at the end of the turn before and of the turn), the clans whose home is on one, and each clan's civ before, at the end of the turn and the turn after. `explained` is a `ClanJoined`/`ClanLeft`/`ClanFreed` event for the clan on that turn or the next.\n")
    w("| map | claims taken | taken tiles over a clan's home | clans on them | civ unchanged | changed, explained by an event or its civ's fall | changed, unexplained |")
    w("|---|---|---|---|---|---|---|")
    d3rows = []
    for r in results:
        n_over = sum(1 for x in r["d3"] if x["clans"])
        clans = [c for x in r["d3"] for c in x["clans"]]
        same = [c for c in clans if c[1] == c[2] == c[3]]
        exp = [c for c in clans if not (c[1] == c[2] == c[3]) and c[4]]
        un = [c for c in clans if not (c[1] == c[2] == c[3]) and not c[4]]
        d3rows += [(r, c) for c in un]
        w(f"| {r['size']} {r['seed']} | {len(r['d3'])} | {n_over} | {len(clans)} | {len(same)} | {len(exp)} | {len(un)} |")
    if d3rows:
        w("\nUnexplained changes:\n")
        for r, c in d3rows:
            w(f"- {r['size']} {r['seed']}: clan {c[0]} civ {c[1]} -> {c[2]} -> {c[3]}")
    w("")

    w("### D4: joins by gift and trade, piece beside base\n")
    w("| map | piece gift / trade | base gift / trade |")
    w("|---|---|---|")
    for r, m, be in zip(results, MAPS, base_ev):
        aft = [e for e in be if e["turn"] >= picks[m]]
        bj = collections.Counter(e.get("by") for e in aft if e["kind"] in ("clanJoined", "clanLeft"))
        pj = r["joined_by"] + r["left_by"]
        w(f"| {r['size']} {r['seed']} | {pj['gift']} / {pj['trade']} | {bj['gift']} / {bj['trade']} |")
    w("\n(joins and leaves for a civ by leaning: a clan that leans from one civ to another is a `ClanLeft`.)\n")

    w("### D6: freed AI clans, answered or not\n")
    w(f"For each `ClanFreed` of a civ's clan: did the civ it was freed from stand an army on the clan's home, or win it back (`ClanJoined` for that civ), within {ANSWER} turns; and had it an army within {ANSWER} tiles of the home the turn before the freeing (hex distance, an army walks a tile a turn).\n")
    w("| map | freed | civ had an army within 5 | answered of those (stood or won back) | no army near: answered | answered in all |")
    w("|---|---|---|---|---|---|")
    tot = collections.Counter()
    for r in results:
        rows = r["d6"]
        near = [x for x in rows if x["reach"]]
        far = [x for x in rows if not x["reach"]]
        ans = lambda xs: sum(1 for x in xs if x["stood"] or x["won_back"])
        tot["freed"] += len(rows)
        tot["near"] += len(near)
        tot["near_ans"] += ans(near)
        tot["far"] += len(far)
        tot["far_ans"] += ans(far)
        w(f"| {r['size']} {r['seed']} | {len(rows)} | {len(near)} | {ans(near)} | {len(far)}: {ans(far)} | {ans(rows)} |")
    w(f"| total | {tot['freed']} | {tot['near']} | {tot['near_ans']} | {tot['far']}: {tot['far_ans']} | {tot['near_ans'] + tot['far_ans']} |")
    w("")
    for r in results:
        if r["d6"]:
            w(f"- {r['size']} {r['seed']}: " + "; ".join(f"T{x['turn']} clan {x['clan']} {r['names'].get(x['freer'])} from {r['names'].get(x['owner'])}: army {x['walk']} tiles off, {'stood' if x['stood'] else ''}{' won back' if x['won_back'] else ''}{'' if (x['stood'] or x['won_back']) else 'not answered'}" for x in r["d6"]))
    w("")
    for r in results:
        if "reasons" not in r:
            continue
        w(f"### D6: the armies' latest reason every 20 turns, {r['size']} {r['seed']}\n")
        w("| turn | civ | army | people | at | latest reason (turn) |")
        w("|---|---|---|---|---|---|")
        for t, nm, uid, ppl, q, rr, note in r["reasons"]:
            txt = f"{note['text']} ({note['turn']})" if note else "-"
            w(f"| {t} | {nm} | {uid} | {ppl} | ({q}, {rr}) | {txt} |")
        w("")
    text = "\n".join(out)
    if args.out == "-":
        print(text)
    else:
        with open(args.out, "w") as f:
            f.write(text + "\n")




def tables():
    """The sweep's tables (D8, Goal): from the two gzipped sweep JSONs, no runs."""
    piece = load_sweep(args.sweep)
    base = load_sweep(args.sweep.replace("piece", "base"))
    pc = lambda x: f"{100 * x:.1f}%"
    out = []
    w = out.append
    w("### The led table: Standing at +200 and its place, per civ (D8)\n")
    w("Reach = the Reach player leads the civ; AI-led = the planner leads it (`story auto`); idle = the civ is led and does nothing; unled = the all-AI control. `fell` marks a civ that fell before +200. The base's AI-led and idle beside.\n")
    w("| map | civ | Reach | AI-led | idle | unled | base AI-led | base idle |")
    w("|---|---|---|---|---|---|---|---|")
    pm, bm = piece["maps"], base["maps"]
    cell = lambda g: "-" if g is None else f"{pc(g['standing'])} ({g['rank']}){' fell' if g['fell'] else ''}"
    reach_ahead = auto_ahead = 0
    for a, b in zip(pm, bm):
        names = {c["id"]: i + 1 for i, c in enumerate(a["standing"]["civs"])}
        for g, gb in zip(a["led"], b["led"]):
            cid = g["civ"]
            unled = a["end"]["standings"][str(cid)]
            rank = a["end"]["ranks"][str(cid)]
            w(f"| {a['size']} {a['seed']} | {names[cid]} | {cell(g['reach'])} | {cell(g['auto'])} | {cell(g['idle'])} | {pc(unled)} ({rank}) | {cell(gb['auto'])} | {cell(gb['idle'])} |")
    w("")
    w("### Totals, 21 civs: the piece beside the base\n")
    pt, bt = piece["total"], base["total"]
    rows = [
        ("doubt: lead changes (all-AI)", "doubt", "lead_changes"),
        ("doubt: maps with a lead change", "doubt", "maps_with_lead_change"),
        ("doubt: spread at +200", "doubt", "spread_200"),
        ("ends: early (all-AI)", "end", "early"),
        ("ends: mean turns", "end", "turns_mean"),
        ("ends: capitals fallen", "end", "capitals_fallen"),
        ("Standing: top at +200", "standing", "top_200"),
        ("Standing: aligned at +200", "standing", "aligned_200"),
        ("led: AI-led standing", "led", "standing"),
        ("led: idle standing", "led", "idle_standing"),
        ("led: AI-led over idle", "led", "over_idle"),
        ("led: games ahead of idle (of 21)", "led", "ahead_of_idle"),
        ("led: AI-led early ends", "led", "early"),
        ("led: idle early ends", "led", "idle_early"),
        ("led: AI-led won", "led", "won"),
        ("led: Reach standing", "led", "reach_standing"),
        ("led: Reach early ends", "led", "reach_early"),
        ("led: Reach won", "led", "reach_won"),
        ("led: Reach over AI-led", "led", "reach_over_auto"),
        ("led: Reach ahead of AI-led (of 21)", "led", "reach_ahead_of_auto"),
        ("led: unled standing", "led", "unled_standing"),
        ("motion: clans changed", "motion", "clans_changed"),
        ("motion: claims taken", "motion", "claim_taken"),
        ("health: pregame ended by centres (of 7)", "health", "pregame_by_centres"),
        ("health: panics", "health", "panics"),
    ]
    w("| metric | base | piece |")
    w("|---|---|---|")
    for label, sec, key in rows:
        bv, pv = bt.get(sec, {}).get(key), pt.get(sec, {}).get(key)
        f = lambda v: "-" if v is None else (f"{v:.4f}" if isinstance(v, float) else str(v))
        w(f"| {label} | {f(bv)} | {f(pv)} |")
    w("")
    w("### The m5 Reach figures beside (civ 1, Red)\n")
    w("m5: the Reach player of the base's claim (`docs/proposals/m6.md`). Here: the Reach player of this piece's rule, and the planner leading the same civ, beside the base's planner.\n")
    w("| map | m5 Reach | m5 AI | m5 margin | Reach now | AI-led now | margin now | base AI-led (this base run) |")
    w("|---|---|---|---|---|---|---|---|")
    m5 = {("small", 2): (89.5, 33.8), ("small", 6): (51.7, 26.7), ("medium", 8): (51.9, 16.3)}
    for a, b in zip(pm, bm):
        k = (a["size"], a["seed"])
        if k not in m5:
            continue
        g, gb = a["led"][0], b["led"][0]
        r, au = 100 * g["reach"]["standing"], 100 * g["auto"]["standing"]
        w(f"| {k[0]} {k[1]} | {m5[k][0]}% | {m5[k][1]}% | {m5[k][0] - m5[k][1]:.1f} | {r:.1f}% | {au:.1f}% | {r - au:.1f} | {100 * gb['auto']['standing']:.1f}% |")
    w("")
    w("### Health\n")
    w("| map | pre-game ended by centres | digest mismatches | game ends (all-AI) |")
    w("|---|---|---|---|")
    for a in pm:
        e = a["end"]
        w(f"| {a['size']} {a['seed']} | {a['health']['pregame_by_centres']} | {a['health']['digest_mismatches']} | {e['over']['why']} at +{e['over']['turn']} |")
    w(f"\nPanics: piece {len(piece['panics'])}, base {len(base['panics'])}.\n")
    w("### Clan motion per map, all-AI over 200 turns past the pick (judge's motion), beside the base's\n")
    w("| map | piece: clans changed | joined | left | claims taken | base: clans changed | joined | left | claims taken |")
    w("|---|---|---|---|---|---|---|---|---|")
    for a, b in zip(pm, bm):
        ma, mb = a["motion"], b["motion"]
        w(f"| {a['size']} {a['seed']} | {ma['clans_changed']} | {ma['clans_joined']} | {ma['clans_left']} | {ma['claim_taken']} | {mb['clans_changed']} | {mb['clans_joined']} | {mb['clans_left']} | {mb['claim_taken']} |")
    w("\nBy civ, won by army / freed / lost (the piece's):\n")
    w("| map | civ 1 | civ 2 | civ 3 |")
    w("|---|---|---|---|")
    for a in pm:
        cs = a["motion"]["clans"]["civs"]
        w(f"| {a['size']} {a['seed']} | " + " | ".join(f"{c['won']} / {c['freed']} / {c['lost']}" for c in cs.values()) + " |")
    text = "\n".join(out)
    if args.out == "-":
        print(text)
    else:
        with open(args.out, "w") as f:
            f.write(text + "\n")


if args.tables:
    tables()
else:
    main()
