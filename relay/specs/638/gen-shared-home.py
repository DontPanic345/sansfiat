import json, sys
sys.path.insert(0, __file__.rsplit('/', 2)[0] + '/546')
from stagegen import rows
R = 7
land = lambda q, r: -1 <= r <= 1 and -6 <= q <= 6
M = {(-5, 0): 'A', (5, 0): 'B', (-2, 0): 'r', (2, 0): 'b', (0, 0): 'U', (0, -1): 'V', (-1, 1): 'S'}
m, k = rows(R, land, M)
mk = lambda c: {"mark": c}
def feed(mark):
    return [{"at": mk(mark), "good": g, "amount": 40} for g in range(5)]
t = {
  "name": "nobody-wins-a-shared-home",
  "claim": "Two civs' armies on one clan's home, and a scout, win nobody.",
  "map": m, "marks": k,
  "civs": [mk('A'), mk('B')], "people": 12, "lead": 0,
  "food": feed('A') + feed('B') + feed('U') + feed('V'),
  "armies": [{"civ": 0, "at": mk('r'), "people": 6}, {"civ": 1, "at": mk('b'), "people": 6}],
  "clans": [
    {"home": mk('U'), "tiles": [mk('U')], "people": 6},
    {"home": mk('V'), "tiles": [mk('V')], "people": 6},
  ],
  "scouts": [{"civ": 0, "at": mk('V'), "pack": 20}],
  "stores": [{"civ": 0, "food": 60}, {"civ": 1, "food": 60}],
}
mv = lambda turn, civ, to: {"turn": turn, "civ": civ, "order": {"type": "move", "unit": {"camp": civ}, "to": mk(to)}}
t["orders"] = [mv(0, 0, 'U'), mv(0, 1, 'U')]
t["turns"] = 5
civ = lambda m, c: {"clanCiv": {"at": mk(m), "civ": c}}
on = lambda c, m: {"armyAt": {"civ": c, "at": mk(m)}}
both = {"all": [on(0, 'U'), on(1, 'U'), civ('U', None), {"fought": {"at": mk('U')}}]}
scout = {"all": [{"scoutAt": {"civ": 0, "at": mk('V')}}, civ('V', None)]}
t["holds"] = [
  {"every": civ('V', None)},
  {"at": 1, "fact": {"all": [both, scout]}},
  {"at": 2, "fact": {"all": [both, scout]}},
  {"at": 3, "fact": {"all": [both, scout]}},
  {"at": 4, "fact": {"all": [both, scout]}},
  {"at": 5, "fact": {"all": [on(0, 'U'), {"not": on(1, 'U')}, civ('U', 0), scout,
     {"events": {"kind": "retreated", "civ": 1, "eq": 1}},
     {"events": {"kind": "clanJoined", "civ": 0, "clan": mk('U'), "eq": 1}}]}},
  {"end": {"all": [{"events": {"kind": "clanJoined", "eq": 1}}, {"events": {"kind": "clanFreed", "eq": 0}}]}},
]
json.dump(t, open(sys.argv[1], 'w'), indent=2)
