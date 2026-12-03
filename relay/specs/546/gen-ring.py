"""Writes core/stage/ring-starves-an-army.json (review-maps.md, "Ring and breakout")."""
import json, sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from stagegen import rows

def dist(q, r):
    return max(abs(q), abs(r), abs(q + r))

ring = [(1, 0), (1, -1), (0, -1), (-1, 0), (-1, 1), (0, 1)]
marks = {(-3, 0): 'A', (4, 0): 'B', (0, 0): 'R', (3, -2): 'c'}
names = "123456"
for i, t in enumerate(ring):
    marks[t] = names[i]
m, k = rows(7, lambda q, r: dist(q, r) < 7, marks)
M = lambda c: {"mark": c}
rich = lambda c, n: [{"at": M(c), "good": g, "amount": n} for g in range(5)]
held = [{"heldBy": {"at": M(c), "civ": 1}} for c in names]
surrender = {"events": {"kind": "armySurrendered", "civ": 0, "other": 1, "clan": M('c'),
                        "amount": {"eq": 8}, "eq": 1}}
t = {
    "name": "ring-starves-an-army",
    "claim": "An army ringed by a rival's zone on every side, off its land on ground that feeds nothing, "
             "has its line cut, goes hungry and surrenders to the ringing civ, its people joining that "
             "civ's nearest clan, with no fight.",
    "map": m, "marks": k, "civs": [M('A'), M('B')], "people": 12, "lead": 0,
    "food": rich('A', 40) + rich('B', 40) + rich('c', 40) + rich('R', 0),
    "trails": [{"at": M(c), "walks": 250} for c in names],
    "armies": [{"civ": 0, "at": M('R'), "people": 8}, {"civ": 1, "at": M('1'), "people": 8}],
    "clans": [{"home": M('c'), "tiles": [M('c')], "people": 8, "civ": 1, "market": 1}],
    "stores": [{"civ": 0, "food": 60}, {"civ": 1, "food": 60}],
    "orders": [{"turn": 1, "civ": 1, "order": {"type": "zone", "unit": {"camp": 1},
                                             "tiles": [M(c) for c in names]}}],
    "turns": 9,
    "holds": [
        {"at": 4, "fact": {"all": held}},
        {"every": {"any": [{"not": {"all": held}}, {"lineCut": {"civ": 0}}, {"not": {"armyAlive": {"civ": 0}}}]}},
        {"every": {"not": {"fought": {}}}},
        {"by": 7, "fact": {"armyHungry": {"civ": 0}}},
        {"by": 9, "fact": {"all": [surrender, {"clanPeople": {"at": M('c'), "gt": 42}},
                                   {"not": {"armyAlive": {"civ": 0}}}]}},
        {"end": {"events": {"kind": "armySurrendered", "eq": 1}}},
    ],
}
out = os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../engine/core/stage/ring-starves-an-army.json")
open(out, "w").write(json.dumps(t, indent=2) + "\n")
