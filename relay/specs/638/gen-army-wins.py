import json, sys
sys.path.insert(0, __file__.rsplit('/', 2)[0] + '/546')
from stagegen import rows
R = 7
land = lambda q, r: -1 <= r <= 1 and -6 <= q + (r > 0) * 0 <= 6
M = {(-5, 0): 'A', (5, 0): 'B', (-3, 0): 'r', (-1, 0): 'U', (2, 0): 'L', (0, 0): 'S', (-2, 1): 'K', (-4, 1): 'x', (-3, 1): 'y'}
m, k = rows(R, land, M)
def feed(mark):
    return [{"at": {"mark": mark}, "good": g, "amount": 40} for g in range(5)]
mk = lambda c: {"mark": c}
t = {
  "name": "army-wins-a-clan",
  "claim": "An army alone on a clan's home wins it: an unaligned clan at the end of the turn, a rival's in two turns, and it stays won after the army leaves; a claim over a clan's home wins nobody.",
  "map": m, "marks": k,
  "civs": [mk('A'), mk('B')], "people": 12, "lead": 0,
  "food": feed('A') + feed('B') + feed('U') + feed('L') + feed('K'),
  "armies": [{"civ": 0, "at": mk('r'), "people": 6}],
  "clans": [
    {"home": mk('U'), "tiles": [mk('U')], "people": 6},
    {"home": mk('L'), "tiles": [mk('L')], "people": 6, "civ": 1, "market": 1},
    {"home": mk('K'), "tiles": [mk('K')], "people": 6},
  ],
  "stores": [{"civ": 0, "food": 60}, {"civ": 1, "food": 60}],
  "orders": [],
  "turns": 1,
  "holds": [],
}
mv = lambda turn, to: {"turn": turn, "civ": 0, "order": {"type": "move", "unit": {"camp": 0}, "to": mk(to)}}
held = [{"tile": i} for i in [9, 10, 18, 19, 20, 29, 30]]
t["orders"] = [{"turn": 0, "civ": 0, "order": {"type": "claim", "tiles": held + [mk('x'), mk('y'), mk('K')]}},
               mv(0, 'U'), mv(1, 'L'), mv(2, 'S'), mv(3, 'L'), mv(4, 'S')]
t["turns"] = 8
civ = lambda m, c: {"clanCiv": {"at": mk(m), "civ": c}}
freed = lambda m, c: {"clanFreed": {"at": mk(m), "civ": c}}
on = lambda m: {"armyAt": {"civ": 0, "at": mk(m)}}
t["holds"] = [
  {"every": civ('K', None)},
  {"every": freed('K', None)},
  {"at": 1, "fact": {"all": [on('U'), civ('U', 0), civ('L', 1)]}},
  {"at": 2, "fact": {"all": [on('L'), civ('U', 0), civ('L', None), freed('L', 0),
     {"events": {"kind": "clanFreed", "civ": 0, "other": 1, "clan": mk('L'), "eq": 1}}]}},
  {"at": 3, "fact": {"all": [on('S'), civ('L', None), freed('L', 0)]}},
  {"at": 4, "fact": {"all": [on('L'), civ('L', 0), freed('L', None)]}},
  {"at": 5, "fact": {"all": [on('S'), civ('L', 0), civ('U', 0)]}},
  {"end": {"all": [on('S'), civ('L', 0), civ('U', 0), civ('K', None),
     {"events": {"kind": "clanJoined", "civ": 0, "eq": 2}},
     {"events": {"kind": "clanFreed", "eq": 1}},
     {"not": {"fought": {}}}]}},
]
json.dump(t, open(sys.argv[1], 'w'), indent=2)
