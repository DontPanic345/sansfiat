"""Writes build-3's four stage tests in core/stage/ (review-maps.md: the pass, the claim, the settlement, the other store)."""
import json, sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from stagegen import rows

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "../../../engine/core/stage")
M = lambda c: {"mark": c}
rich = lambda c, n: [{"at": M(c), "good": g, "amount": n} for g in range(5)]
armyAt = lambda k, c: {"armyAt": {"civ": k, "at": M(c)}}
NOT = lambda f: {"not": f}
ALL = lambda *f: {"all": list(f)}
ANY = lambda *f: {"any": list(f)}
zone = lambda k, tiles: {"type": "zone", "unit": {"camp": k}, "tiles": [M(c) for c in tiles]}
move = lambda k, c: {"type": "move", "unit": {"camp": k}, "to": M(c)}
order = lambda turn, civ, o: {"turn": turn, "civ": civ, "order": o}
army = lambda civ, at, n, **kw: dict({"civ": civ, "at": M(at), "people": n}, **kw)


def write(name, claim, land, marks, food, turns, holds, civs, orders=(), terrain=None, **extra):
    m, k = rows(7, land, marks, terrain)
    t = {"name": name, "claim": claim, "map": m, "marks": k, "civs": [M(c) for c in civs],
         "people": extra.pop("people", 12), "lead": 0, "food": food}
    t.update(extra)
    t["orders"] = list(orders)
    t["turns"] = turns
    t["holds"] = holds
    open(os.path.join(OUT, name + ".json"), "w").write(json.dumps(t, indent=2) + "\n")


# 1. scout-crosses-a-pass: land -4..4, -1..1; the q=0 tiles are mountains, (0,1) the pass.
pass_land = lambda q, r: -4 <= q <= 4 and -1 <= r <= 1
pm = {(-3, 0): 'A', (4, -1): 'B', (-1, 0): 'r', (2, 0): 'F', (0, -1): 'n', (0, 0): 'm', (0, 1): 'p'}
write("scout-crosses-a-pass",
      "A scout bridges a mountain pass a range's gap leaves, and the army, which could not reach the far side before, crosses by it and the pass keeps its trail after.",
      pass_land, pm, rich('A', 40), 8,
      [{"at": 4, "fact": NOT({"armyCanReach": {"civ": 0, "at": M('F')}})},
       {"every": NOT(ANY(armyAt(0, 'n'), armyAt(0, 'm')))},
       {"by": 6, "fact": {"trail": M('p')}},
       {"end": ALL(armyAt(0, 'F'), {"trail": M('p')}, NOT({"armyHungry": {"civ": 0}}))}],
      ['A', 'B'], terrain={(0, -1): '^', (0, 0): '^', (0, 1): '^'},
      hidden=[{"at": M("n"), "trailCost": 4.0, "span": 2}, {"at": M("m"), "trailCost": 4.0, "span": 2}, {"at": M("p"), "trailCost": 4.0, "span": 1}],
      armies=[army(0, 'r', 20)],
      stores=[{"civ": 0, "food": 60, "everyTurn": True}, {"civ": 1, "food": 60}],
      orders=[order(0, 0, {"type": "route", "unit": {"scout": 0}, "from": M('A'), "to": M('F')}),
              order(5, 0, {"type": "clearRoute", "unit": {"scout": 0}}),
              order(5, 0, {"type": "switches", "unit": {"camp": 0}, "forage": False, "supply": False}),
              order(5, 0, move(0, 'F'))])

# 2. army-takes-and-cuts-a-claim
claim_land = lambda q, r: -4 <= q <= 4 and -2 <= r <= 2
cm = {(-3, 0): 'A', (3, 0): 'B', (-1, -1): 'r', (2, 0): 'a', (1, 0): 'b', (0, 0): 'N', (-1, 1): 's', (-1, 2): 'S', (-2, 0): 'x', (-1, 0): 'y'}
write("army-takes-and-cuts-a-claim",
      "An army that ends its turn on a rival's land takes the tile with no fight; where that cuts the rival's claim the cut-off part is nobody's, and the tile joins the taker's claim only where it touches it.",
      claim_land, cm, rich('A', 40) + rich('B', 40), 3,
      [{"at": 1, "fact": ALL(*[{"landOf": {"at": M(c), "civ": 1}} for c in 'NsS'])},
       {"at": 2, "fact": ALL({"landOf": {"at": M('N'), "civ": 0}},
                             *[{"landOf": {"at": M(c), "civ": None}} for c in 'sS'],
                             *[{"landOf": {"at": M(c), "civ": 1}} for c in 'ab'])},
       {"end": ALL({"events": {"kind": "claimTaken", "eq": 1, "amount": {"eq": 3}}}, NOT({"fought": {}}))}],
      ['A', 'B'], armies=[army(0, 'r', 6)],
      stores=[{"civ": 0, "food": 60}, {"civ": 1, "food": 60}],
      orders=[order(0, 1, {"type": "claim", "tiles": [M(c) for c in 'abNsS']}),
              order(0, 0, {"type": "claim", "tiles": [M('x'), M('y')]}),
              order(1, 0, move(0, 'N'))])

# 3. settlement-founded-and-fed
set_land = lambda q, r: r == 0 and -5 <= q <= 2
sm = {(-5, 0): 'A', (0, 0): 'c', (1, 0): 's'}
write("settlement-founded-and-fed",
      "A daughter clan settles a signpost and founds a settlement, and the levy at its market fills its store, which spoils and holds at its cap.",
      set_land, sm, rich('A', 40) + rich('s', 150), 6,
      [{"at": 1, "fact": ALL({"settlementAt": {"civ": 0, "at": M('s')}}, NOT({"signpostAt": {"civ": 0, "at": M('s')}}))},
       *[{"at": t, "fact": {"storeRose": {"civ": 0, "at": M('s')}}} for t in range(2, 7)],
       {"at": 6, "fact": ALL({"levyPaid": {"civ": 0, "at": M('s'), "gt": 8, "lt": 9}},
                             {"storeFood": {"civ": 0, "at": M('s'), "gt": 26.9, "lt": 27.1}})},
       {"every": {"storeWithinCap": {"civ": 0, "at": M('s')}}}],
      ['A'], people=8,
      clans=[{"home": M('c'), "tiles": [M('c')], "people": 24, "civ": 0, "market": 0}],
      signposts=[{"civ": 0, "at": M('s')}],
      stores=[{"civ": 0, "food": 60}])

# 4. line-finds-another-store
line_land = lambda q, r: (r == 0 and -4 <= q <= 4) or (q, r) in ((1, 1), (1, 2), (2, 2), (3, 2))
lm = {(-3, 0): 'A', (3, 2): 'B', (0, 0): 'r', (1, 1): 'b', (2, 0): 's', (1, 0): 'z'}
write("line-finds-another-store",
      "A line ends at the nearest store that holds a turn of food; when a rival's zone cuts the way to it, the line ends at another store, is never cut, and nobody fights.",
      line_land, lm, rich('A', 40) + rich('B', 40) + rich('s', 40), 3,
      [{"at": 1, "fact": ALL({"lineEndsAt": {"civ": 0, "at": M('s')}}, NOT({"lineCut": {"civ": 0}}))},
       {"at": 2, "fact": {"lineEndsAt": {"civ": 0, "at": M('A')}}},
       {"at": 3, "fact": {"lineEndsAt": {"civ": 0, "at": M('A')}}},
       {"every": ALL(NOT({"lineCut": {"civ": 0}}), NOT({"fought": {}}), {"armyAlive": {"civ": 0}}, {"armyAlive": {"civ": 1}})},
       {"end": ALL({"heldBy": {"at": M('z'), "civ": 1}}, NOT({"heldBy": {"at": M('s'), "civ": 1}}), NOT({"heldBy": {"at": M('A'), "civ": 1}}))}],
      ['A', 'B'], armies=[army(0, 'r', 5), army(1, 'b', 5)],
      settlements=[{"civ": 0, "at": M('s'), "people": 4, "food": 30}],
      stores=[{"civ": 0, "food": 60}, {"civ": 1, "food": 60}],
      orders=[order(1, 1, zone(1, ['z']))])
