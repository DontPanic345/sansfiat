#!/usr/bin/env python3
"""Writes the two #547 stage proofs into engine/core/stage/ from their axial coordinates.

Both maps are radius 7: plains inside, sea on the ring, as `probes.md` measured them. Coordinates
are axial (q, r). The ASCII layout is `map::ascii_marked`'s: row r runs q from max(-R, -r-R) to
min(R, -r+R), indented by 2·lo + r + 2R spaces, cells joined by single spaces.

Run from the repository root:  python3 relay/specs/547/gen_stages.py
"""

import json
import pathlib

RADIUS = 7
OUT = pathlib.Path(__file__).resolve().parents[3] / "engine" / "core" / "stage"


def distance(q, r):
    return (abs(q) + abs(r) + abs(q + r)) // 2


def rows(glyph_at):
    out = []
    for r in range(-RADIUS, RADIUS + 1):
        lo, hi = max(-RADIUS, -r - RADIUS), min(RADIUS, -r + RADIUS)
        indent = " " * (2 * lo + r + 2 * RADIUS)
        out.append(indent + " ".join(glyph_at(q, r) for q in range(lo, hi + 1)))
    return out


def map_rows():
    return rows(lambda q, r: "." if distance(q, r) < RADIUS else "~")


def marks_rows(marks):
    by_hex = {hx: c for c, hx in marks.items()}
    return rows(lambda q, r: by_hex.get((q, r), "."))


def food(homes):
    return [{"at": {"mark": m}, "good": g, "amount": 40} for m in homes for g in range(5)]


def move(to):
    return {"type": "move", "unit": {"camp": 0}, "to": {"mark": to}}


def write(name, doc):
    text = json.dumps(doc, indent=2, ensure_ascii=False) + "\n"
    (OUT / f"{name}.json").write_text(text)
    print(f"wrote {OUT / (name + '.json')}")


def army_wins_a_clan():
    marks = {"A": (-4, 0), "B": (4, 0), "x": (-2, 0), "a": (-3, 0), "P": (-2, 1), "N": (-1, 0), "R": (0, 0)}
    doc = {
        "name": "army-wins-a-clan",
        "claim": "An army alone on an unaligned clan's home wins it at the turn's end; a rival's clan on its home "
        "is freed when it stands there alone, and the freed clan is won by the next army alone on it.",
        "map": map_rows(),
        "marks": marks_rows(marks),
        "civs": [{"mark": "A"}, {"mark": "B"}],
        "people": 12,
        "lead": 0,
        "food": food(["A", "B", "N", "P", "R"]),
        "armies": [{"civ": 0, "at": {"mark": "x"}, "people": 8}],
        "clans": [
            {"home": {"mark": "N"}, "tiles": [{"mark": "N"}], "people": 6},
            {"home": {"mark": "P"}, "tiles": [{"mark": "P"}], "people": 6},
            {"home": {"mark": "R"}, "tiles": [{"mark": "R"}], "people": 6, "civ": 1},
        ],
        "stores": [{"civ": 0, "food": 60}, {"civ": 1, "food": 60}],
        "orders": [
            {
                "turn": 0,
                "civ": 0,
                "order": {"type": "claim", "tiles": [{"mark": "a"}, {"mark": "x"}, {"mark": "P"}]},
            },
            {"turn": 0, "civ": 0, "order": move("N")},
            {"turn": 1, "civ": 0, "order": move("R")},
        ],
        "turns": 3,
        "holds": [
            {
                "at": 1,
                "fact": {
                    "all": [
                        {"armyAt": {"civ": 0, "at": {"mark": "N"}}},
                        {"clanCiv": {"at": {"mark": "N"}, "civ": 0}},
                        {"clanCiv": {"at": {"mark": "P"}, "civ": None}},
                        {"landOf": {"at": {"mark": "P"}, "civ": 0}},
                        {"events": {"kind": "clanJoined", "civ": 0, "clan": {"mark": "N"}, "eq": 1, "thisTurn": True}},
                        {"standing": {"civ": 0, "gt": 0.505, "lt": 0.515}},
                    ]
                },
            },
            {
                "at": 2,
                "fact": {
                    "all": [
                        {"armyAt": {"civ": 0, "at": {"mark": "R"}}},
                        {"clanCiv": {"at": {"mark": "N"}, "civ": 0}},
                        {"clanCiv": {"at": {"mark": "R"}, "civ": None}},
                        {"events": {"kind": "clanFreed", "civ": 1, "other": 0, "clan": {"mark": "R"}, "eq": 1, "thisTurn": True}},
                        {"standing": {"civ": 0, "gt": 0.495, "lt": 0.505}},
                    ]
                },
            },
            {
                "end": {
                    "all": [
                        {"armyAt": {"civ": 0, "at": {"mark": "R"}}},
                        {"clanCiv": {"at": {"mark": "R"}, "civ": 0}},
                        {"clanCiv": {"at": {"mark": "N"}, "civ": 0}},
                        {"standing": {"civ": 0, "gt": 0.615, "lt": 0.635}},
                    ]
                }
            },
        ],
    }
    write("army-wins-a-clan", doc)


def nobody_wins_a_shared_home():
    marks = {"A": (-4, 0), "B": (4, 0), "G": (0, 4), "X": (0, 0), "S": (0, 2)}
    doc = {
        "name": "nobody-wins-a-shared-home",
        "claim": "Two rival armies on one unaligned clan's home, with no order given, both stand there and neither "
        "wins the clan; a scout of a third civ on another home wins nothing either.",
        "map": map_rows(),
        "marks": marks_rows(marks),
        "civs": [{"mark": "A"}, {"mark": "B"}, {"mark": "G"}],
        "people": 12,
        "lead": 0,
        "food": food(["A", "B", "G", "X", "S"]),
        "armies": [
            {"civ": 0, "at": {"mark": "X"}, "people": 8},
            {"civ": 1, "at": {"mark": "X"}, "people": 8},
        ],
        "clans": [
            {"home": {"mark": "X"}, "tiles": [{"mark": "X"}], "people": 6},
            {"home": {"mark": "S"}, "tiles": [{"mark": "S"}], "people": 6},
        ],
        "scouts": [{"civ": 2, "at": {"mark": "S"}, "pack": 20}],
        "stores": [{"civ": 0, "food": 60}, {"civ": 1, "food": 60}, {"civ": 2, "food": 60}],
        "orders": [],
        "turns": 2,
        "holds": [
            {
                "at": 1,
                "fact": {
                    "all": [
                        {"armyAt": {"civ": 0, "at": {"mark": "X"}}},
                        {"armyAt": {"civ": 1, "at": {"mark": "X"}}},
                        {"scoutAt": {"civ": 2, "at": {"mark": "S"}}},
                        {"clanCiv": {"at": {"mark": "X"}, "civ": None}},
                        {"clanCiv": {"at": {"mark": "S"}, "civ": None}},
                        {"armyPeople": {"civ": 0, "gt": 6.39, "lt": 6.41}},
                        {"armyPeople": {"civ": 1, "gt": 6.23, "lt": 6.25}},
                    ]
                },
            },
            {
                "end": {
                    "all": [
                        {"armyAt": {"civ": 0, "at": {"mark": "X"}}},
                        {"armyAt": {"civ": 1, "at": {"mark": "X"}}},
                        {"scoutAt": {"civ": 2, "at": {"mark": "S"}}},
                        {"clanCiv": {"at": {"mark": "X"}, "civ": None}},
                        {"clanCiv": {"at": {"mark": "S"}, "civ": None}},
                        {"armyPeople": {"civ": 0, "gt": 5.14, "lt": 5.16}},
                        {"armyPeople": {"civ": 1, "gt": 4.69, "lt": 4.72}},
                    ]
                }
            },
        ],
    }
    write("nobody-wins-a-shared-home", doc)


if __name__ == "__main__":
    army_wins_a_clan()
    nobody_wins_a_shared_home()
