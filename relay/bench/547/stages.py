"""The #547 benchmark's staged strategy trials: the worlds `stages.rs` plays.

Eight small worlds put one choice to the AI, mirrored so a fixed habit can't pass them. Civ A's
army stands at a fork between its capital and civ B's, and the AI plays A. B is led, so it moves
only as `stages.rs` orders it.

- Take, four trials: one step either side of the fork, a home of 9 people and a home of 3. Both
  are unaligned in two trials and B's in two; each pair swaps which side the 9 live on. A takes
  well when it wins the 9 first, or both on the same turn.
- Defend, four trials: two of A's homes of 9 one step from the fork (two steps in the far pair),
  and an unaligned home of 3 beside it. B's smaller army marches on one of A's homes, the other
  one in the mirrored trial. A defends well when the threatened home is still A's at the deadline
  and an army of A's stood on it or B's army is gone.

The map is a radius-7 plain with sea on its rim. Tiles are given in axial coordinates (q, r),
with A's capital at (-4, 0), B's at (4, 0) and the fork at (-1, 0). The reflection
(q, r) -> (q + r, -r) fixes the capitals and the fork and swaps the two sides.

python3 stages.py DIR writes DIR/<name>.json.
"""

import json
import os
import sys

R = 7
MAP = [" " * abs(r - R) + " ".join("~" if r in (0, 2 * R) or i in (0, 2 * R - abs(r - R)) else "." for i in range(2 * R + 1 - abs(r - R))) for r in range(2 * R + 1)]
A, B, FORK = (-4, 0), (4, 0), (-1, 0)


def mirror(t):
    q, r = t
    return (q + r, -r)


def cell(t):
    """A tile's (row, index in row) in the map's text."""
    q, r = t
    return r + R, q - max(-R, -R - r)


def marks(pos):
    rows = []
    for row in range(2 * R + 1):
        toks = ["."] * (2 * R + 1 - abs(row - R))
        for m, t in pos.items():
            rr, i = cell(t)
            if rr == row:
                toks[i] = m
        rows.append(" " * abs(row - R) + " ".join(toks))
    return rows


def world(pos, armies, clans, turns):
    """Civ A at mark A, civ B at mark B, B led; every clan home gets 40 of each food."""
    homes = [m for m in pos if m not in "AB" and m.isupper()]
    return {
        "map": MAP, "marks": marks(pos), "civs": [{"mark": "A"}, {"mark": "B"}], "people": 12, "lead": 1,
        "food": [{"at": {"mark": m}, "good": g, "amount": 40} for m in homes for g in range(5)],
        "armies": armies, "clans": clans, "scouts": [],
        "stores": [{"civ": 0, "food": 60}, {"civ": 1, "food": 60}],
        "orders": [], "holds": [], "turns": turns,
    }


def clan(m, people, civ=None):
    c = {"home": {"mark": m}, "tiles": [{"mark": m}], "people": people}
    if civ is not None:
        c["civ"] = civ
    return c


def army(civ, m, people):
    return {"civ": civ, "at": {"mark": m}, "people": people}


def trials():
    out = {}
    h, j = (-1, -1), (-2, 1)
    for owner, tag in ((None, "neutral"), (1, "rival")):
        for flip in (0, 1):
            big, small = (h, j) if flip == 0 else (j, h)
            pos = {"A": A, "B": B, "f": FORK, "G": big, "S": small}
            d = world(pos, [army(0, "f", 6)], [clan("G", 9, owner), clan("S", 3, owner)], 16)
            out[f"take-{tag}-{flip}"] = d
    for tag, (home, camp) in (("near", ((-1, -1), (1, -3))), ("far", ((-1, -2), (1, -4)))):
        for flip in (0, 1):
            target, other, b = (home, mirror(home), camp) if flip == 0 else (mirror(home), home, mirror(camp))
            pos = {"A": A, "B": B, "f": FORK, "T": target, "O": other, "N": (0, 0), "b": b}
            d = world(pos, [army(0, "f", 6), army(1, "b", 3)], [clan("T", 9, 0), clan("O", 9, 0), clan("N", 3)], 16)
            out[f"defend-{tag}-{flip}"] = d
    return out


def write(path):
    os.makedirs(path, exist_ok=True)
    for name, d in trials().items():
        with open(os.path.join(path, name + ".json"), "w") as f:
            json.dump({"name": name, "claim": name, **d}, f, indent=1)


if __name__ == "__main__":
    write(sys.argv[1])
