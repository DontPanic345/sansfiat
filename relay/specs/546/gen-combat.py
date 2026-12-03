"""Writes build-2's five stage tests in core/stage/ (review-maps.md, "Armies and combat")."""
import json, sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from stagegen import rows

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "../../../engine/core/stage")
M = lambda c: {"mark": c}
rich = lambda c, n: [{"at": M(c), "good": g, "amount": n} for g in range(5)]
armyAt = lambda k, c: {"armyAt": {"civ": k, "at": M(c)}}
heldBy = lambda c, k: {"heldBy": {"at": M(c), "civ": k}}
fought = lambda c=None: {"fought": ({"at": M(c)} if c else {})}
NOT = lambda f: {"not": f}
ALL = lambda *f: {"all": list(f)}
ANY = lambda *f: {"any": list(f)}
zone = lambda k, tiles: {"type": "zone", "unit": {"camp": k}, "tiles": [M(c) for c in tiles]}
move = lambda k, c: {"type": "move", "unit": {"camp": k}, "to": M(c)}
order = lambda turn, civ, o: {"turn": turn, "civ": civ, "order": o}


def write(name, claim, R, land, marks, food, armies, turns, holds, orders=(), clans=(), stores=None,
          people=12, terrain=None):
    m, k = rows(R, land, {v: c for c, v in marks.items()} if False else marks, terrain)
    t = {"name": name, "claim": claim, "map": m, "marks": k, "civs": [M('A'), M('B')], "people": people,
         "lead": 0, "food": food, "armies": armies}
    if clans:
        t["clans"] = list(clans)
    t["stores"] = stores if stores is not None else [{"civ": 0, "food": 60}, {"civ": 1, "food": 60}]
    t["orders"] = list(orders)
    t["turns"] = turns
    t["holds"] = holds
    open(os.path.join(OUT, name + ".json"), "w").write(json.dumps(t, indent=2) + "\n")


def dist(q, r):
    return max(abs(q), abs(r), abs(q + r))


flat7 = lambda q, r: dist(q, r) < 7
army = lambda civ, at, n, **kw: dict({"civ": civ, "at": M(at), "people": n}, **kw)

# 1. zones-meet-and-skirmish
marks = {(-3, 0): 'A', (5, 0): 'B', (0, 0): 'r', (3, 0): 'b', (1, 0): '1', (2, 0): '2', (0, 1): '3', (3, -1): '4'}
sk = ["1", "2"]
write("zones-meet-and-skirmish",
      "Two equal armies whose zones overlap fight on the tiles they both hold, every turn, and on no other tile; neither breaks.",
      7, flat7, marks, rich('A', 40) + rich('B', 40),
      [army(0, 'r', 12), army(1, 'b', 12)], 5,
      [{"at": 1, "fact": NOT(fought())}]
      + [{"at": t, "fact": ALL(fought('1'), fought('2'))} for t in (2, 3, 4, 5)]
      + [{"every": NOT(ANY(fought('r'), fought('b'), fought('3'), fought('4')))},
         {"end": ALL({"armyAlive": {"civ": 0}}, {"armyAlive": {"civ": 1}},
                     {"armyPeople": {"civ": 0, "lt": 12}}, {"armyPeople": {"civ": 1, "lt": 12}},
                     heldBy('1', 0), heldBy('2', 1))}],
      orders=[order(0, 0, zone(0, ['1', '2', '3'])), order(0, 1, zone(1, ['2', '1', '4']))])

# the one-tile corridor, r = 0
corr = lambda q, r: r == 0 and -6 <= q <= 6
cm = {(-5, 0): 'A', (5, 0): 'B', (-2, 0): 'r', (0, 0): 'b', (-1, 0): 'w'}

# 3. entrenched-camp-holds
write("entrenched-camp-holds",
      "An army that stays on its tile gets dug in: an equal army sent onto it loses more, retreats, and the defender still holds the tile.",
      7, corr, cm, rich('A', 40) + rich('B', 40), [army(0, 'r', 12), army(1, 'b', 12)], 7,
      [{"at": 5, "fact": ALL(fought('b'), {"armyPeople": {"civ": 0, "lt": 12}})},
       {"at": 6, "fact": ALL(armyAt(0, 'w'), armyAt(1, 'b'))},
       {"every": ANY(NOT(armyAt(0, 'w')), {"morePeople": {"civ": 1, "than": 0}})},
       {"end": ALL(armyAt(1, 'b'), heldBy('b', 1), {"morePeople": {"civ": 1, "than": 0}},
                   {"armyAlive": {"civ": 0}}, NOT(fought()))}],
      orders=[order(4, 0, move(0, 'b'))])

# 2. zone-blocks-a-march
def corridor(q, r):
    return (r == -1 and -5 <= q <= 4) or (q == 0 and -2 <= r <= 2) or (q == 4 and r in (0, 1))
zm = {(-5, -1): 'A', (4, 1): 'B', (-3, -1): 'r', (0, 0): 'b', (3, -1): 'd', (1, -1): 'e', (2, -1): 'g',
      (0, -2): 'n', (0, -1): 'f', (0, 1): 's', (0, 2): 'S'}
east = ['e', 'g', 'd']
write("zone-blocks-a-march",
      "A march that meets a rival's zone across the only way stops on the first tile the rival holds, fights there, and marches on only once it has won it.",
      7, corridor, zm, rich('A', 40) + rich('B', 40), [army(0, 'r', 12), army(1, 'b', 12)], 4,
      [{"every": ANY(NOT(armyAt(0, 'f')), fought('f'))},
       {"at": 2, "fact": ALL(*[NOT(heldBy(c, 0)) for c in ['f'] + east])},
       {"at": 3, "fact": ALL(armyAt(0, 'f'), fought('f'), heldBy('f', 0), *[NOT(armyAt(0, c)) for c in east])},
       {"end": ALL(armyAt(0, 'd'), {"armyAlive": {"civ": 0}}, {"armyAlive": {"civ": 1}})}],
      orders=[order(0, 1, zone(1, ['n', 'f', 'b', 's', 'S'])), order(2, 0, move(0, 'd'))])

# 4. ringed-army-breaks-out
ring = [(1, 0), (1, -1), (0, -1), (-1, 0), (-1, 1), (0, 1)]
names = "123456"
rm = {(-3, 0): 'A', (4, 0): 'B', (0, 0): 'R'}
for i, t in enumerate(ring):
    rm[t] = names[i]
held6 = [heldBy(c, 1) for c in names]
write("ringed-army-breaks-out",
      "An army ringed by a rival's zone on every side, ordered onto the ring tile on its way home, fights the guard there, wins the tile, gets its line open again and doesn't surrender.",
      7, flat7, rm, rich('A', 40) + rich('B', 40) + rich('R', 0), [army(0, 'R', 8), army(1, '1', 8)], 6,
      [{"at": 4, "fact": ALL(*held6, {"lineCut": {"civ": 0}})},
       {"at": 5, "fact": ALL(fought('4'), armyAt(0, '4'), heldBy('4', 0))},
       {"every": NOT({"events": {"kind": "armySurrendered", "gt": 0}})},
       {"end": ALL({"armyAlive": {"civ": 0}}, NOT({"lineCut": {"civ": 0}}), armyAt(0, '4'))}],
      orders=[order(1, 1, zone(1, list(names))), order(4, 0, move(0, '4'))])
for f in ("ringed-army-breaks-out",):
    p = os.path.join(OUT, f + ".json")
    t = json.load(open(p))
    t["trails"] = [{"at": M(c), "walks": 250} for c in names]
    open(p, "w").write(json.dumps(t, indent=2) + "\n")

# 5. siege-and-fall
def coast(q, r):
    return (r == 0 and -5 <= q <= 1) or (q, r) in ((0, 1), (3, -2), (3, -1))
sm = {(-5, 0): 'A', (1, 0): 'B', (0, 1): 'r', (0, 0): 'z', (3, -2): 'c'}
B = {"civ": 1, "at": M('B')}
write("siege-and-fall",
      "An army round a capital's every way in besieges it: the capital's own clans stop harvesting and its store stops being levied, and when the army walks in the capital falls, its clans are unaligned and the army eats from its store.",
      7, coast, sm, rich('A', 40) + rich('B', 100) + rich('c', 100), [army(0, 'r', 8, pack=30)], 4,
      [{"at": 1, "fact": ALL(NOT({"besieged": {"civ": 1}}), {"levyPaid": dict(B, gt=0)}, {"clanHarvested": {"at": M('B')}})},
       {"at": 2, "fact": {"besieged": {"civ": 1}}},
       {"at": 3, "fact": ALL({"besieged": {"civ": 1}}, {"levyPaid": dict(B, eq=0)}, NOT({"clanHarvested": {"at": M('B')}}),
                             {"armyPack": {"civ": 0, "lt": 5}})},
       {"at": 4, "fact": ALL(NOT({"capitalStands": {"civ": 1}}), {"levyPaid": dict(B, eq=0)}, NOT({"clanHarvested": {"at": M('B')}}),
                             {"clanCiv": {"at": M('B'), "civ": None}}, {"clanCiv": {"at": M('c'), "civ": None}},
                             {"armyPack": {"civ": 0, "gt": 5}})},
       {"end": {"events": {"kind": "capitalFell", "eq": 1}}}],
      orders=[order(0, 0, {"type": "switches", "unit": {"camp": 0}, "forage": False, "supply": False}),
              order(1, 0, zone(0, ['z'])), order(3, 0, move(0, 'B'))],
      clans=[{"home": M('c'), "tiles": [M('c')], "people": 8, "civ": 1, "market": 1}],
      stores=[{"civ": 0, "food": 60}, {"civ": 1, "food": 40}])
