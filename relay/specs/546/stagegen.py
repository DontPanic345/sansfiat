"""Writes a stage test's map and marks rows for a hex map of radius R.

    from stagegen import rows
    m, k = rows(7, land=lambda q, r: ..., marks={(0, 0): 'K'}, terrain={(0, 1): '^'})

`land(q, r)` says which tiles are plains ('.'); the rest is sea ('~'). `terrain` overrides a
tile's glyph. Row r runs q from max(-R, -R-r) to min(R, R-r), indented |r|, as Stage::ascii.
"""


def rows(R, land, marks=None, terrain=None):
    marks, terrain = marks or {}, terrain or {}
    m, k = [], []
    for r in range(-R, R + 1):
        qs = range(max(-R, -R - r), min(R, R - r) + 1)
        pad = " " * abs(r)
        m.append(pad + " ".join(terrain.get((q, r), "." if land(q, r) else "~") for q in qs))
        k.append(pad + " ".join(marks.get((q, r), ".") for q in qs))
    return m, k
