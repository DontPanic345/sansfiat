#!/usr/bin/env python3
"""Reads planner-runs.sh's directory and prints the tables of planner.md.   planner-summary.py OUTDIR"""
import collections, glob, json, os, re, sys

d = sys.argv[1]
ARMS = (("", "planner"), ("--yield", "yield the defence"), ("--easel", "easel's planner"))

def load(f):
    rows = [json.loads(l) for l in open(f)]
    return rows[:-1], rows[-1]["check"]

def deeds(rows, *names):
    return [(r["n"], e) for r in rows for k in names for e in r["deeds"][k]]

def notes(r):
    """Every army's notes of the turn that ended: the led civ's, then the others'."""
    for a in r["armies"]:
        yield a["id"], None, a["said"]
    for o in r["others"]:
        yield o["id"], o["civ"], o["said"]

print("### Led runs, 120 turns: aligned people at +120 (all civs' aligned people), clans won by the led civ\n")
print("| map, led civ | planner | yield the defence | easel's planner |")
print("|---|---|---|---|")
for seed in (2, 6):
    for civ in (1, 2, 3):
        cells = []
        for arm, _ in ARMS:
            rows, chk = load(f"{d}/led_s{seed}c{civ}{arm}.jsonl")
            last = rows[-1]
            tot = sum(last["peopleByCiv"].values()) if "peopleByCiv" in last else float("nan")
            fell = f", over at +{chk['turnsPlayed']}" if chk["over"] else ""
            cells.append(f"{chk['finalPeople']['aligned']:.0f} ({chk['finalPeople']['all']:.0f} all), {len(deeds(rows, 'won'))} won{fell}")
        print(f"| small {seed}, civ {civ} | " + " | ".join(cells) + " |")

print("\n### Opportunities, attempts and completions (the planner arm of the six led runs)\n")
kinds = collections.Counter(); reasons = collections.Counter(); target = {}
first = {}  # (run, army) -> (turn, clan, kind, civ)
tries = []
for seed in (2, 6):
    for civ in (1, 2, 3):
        run = f"s{seed}c{civ}"
        rows, _ = load(f"{d}/led_{run}.jsonl")
        joined = collections.defaultdict(list)  # clan -> [(turn, civ)]
        for n, e in deeds(rows, "won", "ownJoinedOther", "otherJoined", "freed", "ownFreed"):
            joined[e["clan"]].append((n, e["civ"]))
        held = {}
        for r in rows:
            for aid, acv, said in notes(r):
                for t in said:
                    m = re.match(r"(goes to|stands on|stays on) clans? ([\d, ]+)'s home", t)
                    if not m:
                        continue
                    kinds[m.group(1)] += 1
                    cl = int(m.group(2).split(",")[0])
                    for why in t.split("; passes over ")[1:]:
                        reasons[re.sub(r"^clan \d+ at \([^)]*\) \([^)]*\): ", "", why)
                                .replace("an army", "an army")] += 1
                    if m.group(1) == "goes to" and held.get(aid) != cl:
                        tries.append((run, aid, r["n"], cl, "free" if "free and win" in t else "win", acv, joined[cl]))
                    held[aid] = cl
done = 0
for run, aid, n, cl, kind, acv, js in tries:
    if any(n <= x <= n + 14 for x, _ in js):
        done += 1
print(f"- {len(tries)} new decisions to walk to a home (an army's first order to that clan after another), {done} followed by that clan joining or being freed within 14 turns")
print("- decision lines in the traces, by kind: " + ", ".join(f"{k} ×{v}" for k, v in kinds.items()))
red = collections.Counter()
for k, v in reasons.items():
    red[re.sub(r"\b[A-Z][a-z]+'s army (is there )?in \d+ turns", "X's army in N turns", re.sub(r"army \d+ has it", "army N has it", k))] += v
print("- homes weighed and passed over (up to two a decision), by reason: " + "; ".join(f"{k} ×{v}" for k, v in red.most_common(8)))

print("\n### Forks: the player presses a home; the others are the planner's, in three arms\n")
print("Each row: every civ's aligned people (all civs, id order) at +10 / +30 / +59, then the watched clans' owner at +10-turn steps (`-` unaligned, a number the civ's index), and the presser's frees and wins of watched clans.\n")
for f in sorted(glob.glob(f"{d}/fork_*.jsonl")):
    b = os.path.basename(f)
    if "--" in b:
        continue
    base = f[:-6]
    print(f"**{b[:-6]}**\n")
    print("| arm | aligned people at +10 / +30 / +59 | watched clans' owners, each 5 turns to +59 | presser frees / wins |")
    print("|---|---|---|---|")
    for arm, name in ARMS:
        rows, chk = load(f"{base}{arm}.jsonl")
        civs = sorted(rows[-1]["peopleByCiv"]) if rows and "peopleByCiv" in rows[-1] else []
        idx = {c: i + 1 for i, c in enumerate(civs)}
        al = " / ".join("+".join(f"{rows[n]['peopleByCiv'][c]:.0f}" for c in civs) for n in (10, 30, 59) if n < len(rows))
        own = []
        watched = sorted(rows[0].get("clans", {}))
        for c in watched:
            s = ""
            for n in range(0, min(60, len(rows)), 5):
                cv = rows[n]["clans"].get(c)
                s += "." if cv is None else ("-" if cv["civ"] is None else str(idx.get(str(cv["civ"]), "?")))
                if cv and cv["freedBy"] is not None:
                    s += "f"
            own.append(f"#{c} {s}")
        pf = [f"+{n} #{e['clan']}" for n, e in deeds(rows, "freed")]
        pw = [f"+{n} #{e['clan']}" for n, e in deeds(rows, "won")]
        print(f"| {name} | {al} | {'; '.join(own)} | {', '.join(pf) or '-'} / {', '.join(pw) or '-'} |")
    print()
