import json, sys
sys.path.insert(0, '/home/runner/work/sansfiat/sansfiat/relay/specs/546')
from stagegen import rows
land = lambda q, r: (-3 <= q <= 0 and -3 <= r <= 3) or (q, r) in [(1, 0), (2, 0)]
marks = {(-3,0):'A',(-2,2):'B',(0,-3):'C',(0,0):'K',(0,1):'b',(2,0):'g',(1,0):'m',(-1,1):'d'}
m, k = rows(7, land, marks)
M = lambda c: {"mark": c}
t = {
 "name": "scout-slips-a-fresh-zone",
 "claim": "A scout on a tile a rival's zone took this turn walks out if a turn's walk over that turn's tiles clears it; one whose way out crosses older tiles is held until the zone lifts.",
 "map": m, "marks": k, "civs": [M('A'), M('B'), M('C')], "people": 12, "lead": 0,
 "armies": [{"civ": 0, "at": M('K'), "people": 15}],
 "scouts": [{"civ": 1, "at": M('b'), "pack": 25}, {"civ": 2, "at": M('g'), "pack": 25}],
 "stores": [{"civ": c, "food": 60} for c in range(3)],
 "orders": [
  {"turn": 0, "civ": 0, "order": {"type": "zone", "unit": {"camp": 0}, "tiles": [M('m')]}},
  {"turn": 1, "civ": 0, "order": {"type": "zone", "unit": {"camp": 0}, "tiles": [M('m'), M('g'), M('b')]}},
  {"turn": 1, "civ": 2, "order": {"type": "move", "unit": {"scout": 2}, "to": M('d')}},
  {"turn": 3, "civ": 0, "order": {"type": "zone", "unit": {"camp": 0}, "tiles": []}},
 ],
 "turns": 5,
 "holds": [
  {"at": 2, "fact": {"all": [{"shut": {"civ": 1, "at": M('b')}}, {"shut": {"civ": 2, "at": M('g')}}]}},
  {"at": 2, "fact": {"all": [{"scoutAlive": {"civ": 1}}, {"not": {"scoutShut": {"civ": 1}}}, {"not": {"scoutAt": {"civ": 1, "at": M('b')}}}]}},
  {"at": 2, "fact": {"all": [{"scoutAt": {"civ": 2, "at": M('g')}}, {"scoutDoing": {"civ": 2, "doing": "trapped"}}]}},
  {"at": 3, "fact": {"all": [{"scoutAt": {"civ": 2, "at": M('g')}}, {"scoutDoingText": {"civ": 2, "starts": "trapped"}}]}},
  {"every": {"all": [{"scoutAlive": {"civ": 1}}, {"scoutAlive": {"civ": 2}}]}},
  {"every": {"not": {"fought": {}}}},
  {"by": 5, "fact": {"scoutAt": {"civ": 2, "at": M('d')}}},
 ],
}
open('/home/runner/work/sansfiat/sansfiat/engine/core/stage/scout-slips-a-fresh-zone.json', 'w').write(json.dumps(t, indent=2) + "\n")
