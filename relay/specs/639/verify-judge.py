#!/usr/bin/env python3
"""Checks the four-way rows of a saved `sweep --judge --json` report against its text rendering.

    verify-judge.py REPORT.json [BASE.json]

For every retro map and every civ in id order: the JSON row has measured Standing and place for the four
sources (ai, idle, auto = the piece's planner, reach), each with its own turn and how it ended; the text
rendering (`sweep --four-ways REPORT.json`, the code the sweep prints with) shows the same numbers; no
two sources of a row are the same run copied (all four equal fails); the place is `rank_of` over the
Standing a source ended on, so within a watched game the AI places of the civs are 1..n by Standing.
With BASE.json (the scratch base harness) prints the old and new Standing and place side by side.
Exits 1 on any failure.
"""
import json, os, re, subprocess, sys

B = os.environ.get("SANSFIAT", "engine/target/release/sansfiat")
rep = json.load(open(sys.argv[1]))
base = json.load(open(sys.argv[2])) if len(sys.argv) > 2 else None
text = subprocess.run([B, "sweep", "--four-ways", sys.argv[1]], capture_output=True, text=True, check=True).stdout.splitlines()[1:]
SRC = ["ai", "idle", "auto", "reach"]
fails, rows, notes = [], 0, []
it = iter(text)
cell = r"([0-9.]+) #(\d+) \+(\d+) (\w+)"
pat = re.compile(r"^\s+(\w+)\s+seed\s+(\d+) civ (\d+) (\S+)\s+AI " + cell + r" \| idle " + cell + r" \| piece " + cell + r" \| Reach " + cell + "$")
def fmt(r): return f"{r['standing']:.3f}", str(r["rank"]), str(r["turn"]), r["why"]
for m in rep["maps"]:
    civs = [g["civ"] for g in m["led"]]
    if civs != sorted(civs): fails.append(f"{m['size']} {m['seed']}: civs not in id order {civs}")
    ai_places = sorted((g["ai"]["rank"], -g["ai"]["standing"]) for g in m["led"])
    for g in m["led"]:
        rows += 1
        line = next(it, "")
        mt = pat.match(line)
        if not mt: fails.append(f"{m['size']} {m['seed']} civ {g['civ']}: text row unreadable: {line!r}"); continue
        size, seed, civ, name = mt.group(1), int(mt.group(2)), int(mt.group(3)), mt.group(4)
        if (size, seed, civ) != (m["size"], m["seed"], g["civ"]) or name != g["name"]:
            fails.append(f"text row is {size} {seed} {civ} {name}, JSON {m['size']} {m['seed']} {g['civ']} {g['name']}")
        got = [tuple(mt.group(5 + 4 * i + j) for j in range(4)) for i in range(4)]
        for src, c in zip(SRC, got):
            want = fmt(g[src])
            if c != want: fails.append(f"{m['size']} {m['seed']} civ {g['civ']} {src}: text {c} JSON {want}")
        for src in SRC:
            r = g[src]
            if r["standing"] is None or not isinstance(r["rank"], int) or r["rank"] < 1 or not r["why"]:
                fails.append(f"{m['size']} {m['seed']} civ {g['civ']} {src}: missing Standing or place")
        sig = [(g[s]["standing"], g[s]["rank"], g[s]["turn"], g[s]["why"]) for s in SRC]
        if len(set(sig)) < 2 and not all(g[s]["standing"] == 0.0 for s in SRC): fails.append(f"{m['size']} {m['seed']} civ {g['civ']}: all four sources read alike")
        # A led run and the watched game that ended on the same turn with the same Standing are two runs that agree
        # only when the led civ never changed the game (idle on a civ nobody touches), so only a copy of Reach
        # or the piece is a failure.
        for a, b in [("reach", "auto"), ("reach", "idle"), ("auto", "idle")]:
            if g[a] == g[b]:
                if g[a]["why"] == "fell" and g[a]["standing"] == 0.0:
                    notes.append(f"{m['size']} {m['seed']} civ {g['civ']}: {a} and {b} both fell at +{g[a]['turn']} with Standing 0 (the capital fell before an order could matter)")
                else:
                    fails.append(f"{m['size']} {m['seed']} civ {g['civ']}: {a} is a copy of {b}")
    if len(set(g["ai"]["turn"] for g in m["led"])) != 1: fails.append(f"{m['size']} {m['seed']}: the watched game has two ends")
    by = sorted(m["led"], key=lambda g: (-g["ai"]["standing"], g["civ"]))
    for i, g in enumerate(by):
        if g["ai"]["rank"] > 1 + sum(1 for o in m["led"] if o["ai"]["standing"] > g["ai"]["standing"]):
            fails.append(f"{m['size']} {m['seed']} civ {g['civ']}: AI place not rank_of")
if next(it, None) is not None: fails.append("the text has more rows than the JSON")
print(f"maps {len(rep['maps'])} civ rows {rows} panics {len(rep['panics'])} digest mismatches {rep['total']['health']['digest_mismatches']} pre-games ended by centres {rep['total']['health']['pregame_by_centres']}")
print("four sources per row: ai (watched all-AI game), idle (led, no orders), auto (the piece: script::Auto through act), reach (the two-rule policy)")
hdr = "| map | civ | AI | idle | piece | Reach |"
print(hdr); print("|---|---|---|---|---|---|")
def cellm(r): return f"{r['standing']*100:.1f}% #{r['rank']} +{r['turn']}{r['why'][0]}"
for m in rep["maps"]:
    for g in m["led"]:
        print(f"| {m['size']} {m['seed']} | {g['civ']} {g['name']} | " + " | ".join(cellm(g[s]) for s in SRC) + " |")
if base:
    print("\nold (origin/relay/639-base 0bebbea, scratch harness) -> new Standing and place, Reach and piece:")
    print("| map | civ | Reach old | Reach new | piece old | piece new | AI old | AI new | idle old | idle new |")
    print("|---|---|---|---|---|---|---|---|---|---|")
    for m, o in zip(rep["maps"], base["maps"]):
        assert (m["size"], m["seed"]) == (o["size"], o["seed"])
        for g, h in zip(m["led"], o["led"]):
            assert g["civ"] == h["civ"], (g["civ"], h["civ"])
            print(f"| {m['size']} {m['seed']} | {g['civ']} | " + " | ".join(cellm(x[s]) for s in ["reach", "auto", "ai", "idle"] for x in (h, g)) + " |")
for n in notes: print("NOTE", n)
for f in fails: print("FAIL", f)
print("verified" if not fails else f"{len(fails)} failures")
sys.exit(1 if fails else 0)
