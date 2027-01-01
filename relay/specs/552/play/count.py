#!/usr/bin/env python3
"""Counts a played game from its files, a table row each, for decisions.md, alerts.md and levers.md.

  relay/specs/552/play/count.py NAME...      (NAME.json the save, NAME.live.jsonl the page's commands)

Orders are `sansfiat judge`'s own `player orders` line, so build it first (cargo build --release in engine/).
"""
import json, re, subprocess, sys
from collections import Counter
from pathlib import Path

HERE = Path(__file__).resolve().parent
JUDGE = HERE.parents[3] / "engine/target/release/sansfiat"
KINDS = [  # an alert's words, and its kind
    (r"more than hold it|enough to overcome its guard", "CapitalThreatened"), (r"goes hungry", "CampHungry / ScoutHungry"),
    (r"disband from hunger|last warriors", "WarriorsStarved"), (r"cut off from its capital", "CampCutOff"),
    (r"line is cut by", "LineCut"), (r"people leave", "PeopleLeft"), (r"is freed from", "ClanFreed"),
    (r"retreats from", "Retreated"), (r"surrenders to", "ArmySurrendered"), (r"leaves .* for ", "ClanLeft"),
    (r" fight at ", "Skirmish"), (r"is taken by", "ClaimTaken / SettlementTaken"), (r" joins ", "ClanJoined"),
    (r"scout.*(kill|catch|caught)", "ScoutKilled"),
]

def orders(name):
    text = subprocess.run([JUDGE, "judge", HERE / f"{name}.json"], capture_output=True, text=True, check=True).stdout
    turns = int(re.search(r"longest run|turns with none \d+ of (\d+)", text).group(1))
    kinds = re.search(r"player orders: \d+ \((.*?)\), ", text).group(1)
    return turns, {k: int(v) for k, v in (p.rsplit(" ", 1) for p in kinds.split(", "))}

def live(name):
    lines = [json.loads(l) for l in (HERE / f"{name}.live.jsonl").read_text().splitlines()]
    alerts = {}
    for l in lines:
        for turn, text in re.findall(r"(?:^|\||: )\s*(\d+) ·\S*! ([^|\n]+)", l["out"], re.M):
            if " " in text:
                alerts[(int(turn), text.strip())] = True
        # A loud alert's sign is its own mark (`!!`), an ordinary line's a single one.
    return Counter(l["cmd"] for l in lines), sorted(alerts)

def kind(text):
    return next((k for pat, k in KINDS if re.search(pat, text)), "other")

for name in sys.argv[1:]:
    turns, by = orders(name)
    n, claims = sum(by.values()), by.get("claim", 0)
    twice = [k for k, v in by.items() if v > 1]
    print(f"| {name} | {turns} | {n} | {100*n/turns:.1f} | {100*(n-claims)/turns:.1f} | {len(twice)} ({', '.join(twice)}) |")
    print("  orders:", ", ".join(f"{k} {v}" for k, v in by.items()))
    commands, alerts = live(name)
    print("  commands:", ", ".join(f"{k} {v}" for k, v in commands.most_common()))
    print("  alerts:", ", ".join(f"{k} {v}" for k, v in Counter(kind(t) for _, t in alerts).most_common()))
    for t, a in alerts:
        if kind(a) in ("other", "ClanJoined"):
            print("   ", t, a)
