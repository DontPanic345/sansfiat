"""Writes the two stage tests of #638 build-1 into engine/core/stage/. Run from anywhere."""
import json, sys
sys.path.insert(0, '/home/runner/work/sansfiat/sansfiat/relay/specs/546')
from stagegen import rows

M = lambda c: {"mark": c}
OUT = '/home/runner/work/sansfiat/sansfiat/engine/core/stage/'
R = 7


def land(q, r):
    return -6 <= q <= 6 and -3 <= r <= 3


def food(*marks):
    return [{"at": M(m), "good": g, "amount": 40} for m in marks for g in range(5)]


def write(t):
    open(OUT + t['name'] + '.json', 'w').write(json.dumps(t, indent=2) + "\n")


# --- army-wins-a-clan
# Red's capital A (-5,0), Blue's B (5,0). Clans: U unaligned (-2,0); K Blue's (1,0); C unaligned at (-5,2)
# under c (-5,1), which Red claims with C's home. Red's army walks A -> U -> K, steps off to o, comes back,
# then leaves for U. An army marches three tiles a turn on open plains.
marks = {(-5, 0): 'A', (5, 0): 'B', (-2, 0): 'U', (1, 0): 'K', (-5, 2): 'C', (-5, 1): 'c', (0, 0): 'o'}
m, k = rows(R, land, marks)
move = lambda turn, to: {"turn": turn, "civ": 0, "order": {"type": "move", "unit": {"camp": 0}, "to": M(to)}}
civ = lambda at, c: {"clanCiv": {"at": M(at), "civ": c}}
freed = lambda at, c: {"clanFreed": {"at": M(at), "civ": c}}
t1 = {
    "name": "army-wins-a-clan",
    "claim": "An army alone on a clan's home wins it: an unaligned clan at the end of the turn, a rival's in two turns, and it stays won after the army leaves; a claim over a clan's home wins nobody.",
    "map": m, "marks": k, "civs": [M('A'), M('B')], "people": 12, "lead": 0,
    "food": food('A', 'B', 'U', 'K', 'C'),
    "clans": [
        {"home": M('U'), "tiles": [M('U')], "people": 6, "market": 0},
        {"home": M('K'), "tiles": [M('K')], "people": 6, "civ": 1, "market": 1},
        {"home": M('C'), "tiles": [M('C')], "people": 6, "market": 0},
    ],
    "armies": [{"civ": 0, "at": M('A'), "people": 8}],
    "stores": [{"civ": 0, "food": 60}, {"civ": 1, "food": 60}],
    "orders": [
        {"turn": 0, "civ": 0, "order": {"type": "claim", "tiles": [M('c'), M('C')]}},
        move(0, 'U'), move(1, 'K'), move(2, 'o'), move(3, 'K'), move(4, 'U'),
    ],
    "turns": 8,
    "holds": [
        # The claim covers C's home and wins nobody, all the way.
        {"at": 1, "fact": {"landOf": {"at": M('C'), "civ": 0}}},
        {"every": civ('C', None)},
        # Turn 1: the army alone on U's home wins the unaligned clan; Blue's K is untouched.
        {"at": 1, "fact": {"all": [civ('U', 0), civ('K', 1), {"armyAt": {"civ": 0, "at": M('U')}}]}},
        # Turn 2: on Blue's clan, one turn frees it, marked with Red; U stays Red's with the army gone.
        {"at": 2, "fact": {"all": [civ('K', None), freed('K', 0), civ('U', 0), {"armyAt": {"civ": 0, "at": M('K')}}]}},
        # Turn 3: off the home, the freed clan stays unaligned.
        {"at": 3, "fact": {"all": [civ('K', None), freed('K', 0), {"armyAt": {"civ": 0, "at": M('o')}}]}},
        # Turn 4: back on it, it is Red's, and no longer marked freed.
        {"at": 4, "fact": {"all": [civ('K', 0), freed('K', None), {"armyAt": {"civ": 0, "at": M('K')}}]}},
        # The army leaves; the clans stay Red's for three turns on.
        {"at": 5, "fact": {"all": [civ('K', 0), civ('U', 0), {"not": {"armyAt": {"civ": 0, "at": M('K')}}}]}},
        {"end": {"all": [civ('K', 0), civ('B', 1), civ('C', None), {"not": {"armyAt": {"civ": 0, "at": M('K')}}}]}},
        {"end": {"all": [
            {"events": {"kind": "clanJoined", "civ": 0, "eq": 2}},
            {"events": {"kind": "clanFreed", "civ": 0, "other": 1, "eq": 1}},
            {"events": {"kind": "clanLeft", "eq": 0}},
        ]}},
    ],
}
write(t1)

# --- nobody-wins-a-shared-home
# Two civs' armies on V's home, and Red's scout on S's: unaligned both. Then a clan W where Red's bigger army
# beats Blue's smaller one off the tile and the one left wins it.
marks = {(-5, 0): 'A', (5, 0): 'B', (0, 0): 'V', (0, 2): 'S', (-1, 2): 'm'}
m, k = rows(R, land, marks)
both = {"all": [{"armyAt": {"civ": 0, "at": M('V')}}, {"armyAt": {"civ": 1, "at": M('V')}}]}
t2 = {
    "name": "nobody-wins-a-shared-home",
    "claim": "Two civs' armies on one clan's home, and a scout, win nobody.",
    "map": m, "marks": k, "civs": [M('A'), M('B')], "people": 12, "lead": 0,
    "food": food('A', 'B', 'V', 'S'),
    "clans": [
        {"home": M('V'), "tiles": [M('V')], "people": 6, "market": 0},
        {"home": M('S'), "tiles": [M('S')], "people": 6, "market": 0},
    ],
    "armies": [{"civ": 0, "at": M('A'), "people": 8}, {"civ": 1, "at": M('B'), "people": 8}],
    "scouts": [{"civ": 0, "at": M('S'), "pack": 25}],
    "stores": [{"civ": 0, "food": 60}, {"civ": 1, "food": 60}],
    "orders": [
        {"turn": 0, "civ": 0, "order": {"type": "move", "unit": {"camp": 0}, "to": M('V')}},
        {"turn": 0, "civ": 1, "order": {"type": "move", "unit": {"camp": 1}, "to": M('V')}},
    ],
    "turns": 6,
    "holds": [
        # Both armies on V's home from turn 2: it is nobody's while they are both there.
        {"at": 2, "fact": {"all": [both, civ('V', None)]}},
        {"every": {"any": [{"not": both}, civ('V', None)]}},
        {"at": 5, "fact": {"all": [both, civ('V', None), {"events": {"kind": "clanJoined", "eq": 0}}]}},
        # Red's scout stands on S's home the whole game and wins nobody.
        {"every": {"all": [{"scoutAt": {"civ": 0, "at": M('S')}}, civ('S', None)]}},
        # Turn 6: the fight beats Blue's smaller army off the tile; Red's, alone, wins the clan that turn.
        {"at": 6, "fact": {"all": [{"armyAt": {"civ": 0, "at": M('V')}}, {"not": {"armyAt": {"civ": 1, "at": M('V')}}}, civ('V', 0)]}},
        {"end": {"all": [{"events": {"kind": "clanJoined", "civ": 0, "eq": 1}}, {"events": {"kind": "retreated", "civ": 1, "eq": 1}}]}},
    ],
}
write(t2)
