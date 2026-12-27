"""Check the text/JSON coverage and write the four-way tables for judge.md."""
import gzip
import json
import pathlib
import re

root = pathlib.Path(__file__).resolve().parent
maps = [("small", 2), ("small", 3), ("small", 6), ("small", 9),
        ("medium", 8), ("medium", 9), ("large", 8)]
report = json.loads((root / "judge.json").read_text())
reference = json.loads((root / "judge-base-reference.json").read_text())
with gzip.open(root.parent / "546" / "judge-wear.json.gz", "rt") as f:
    cached = json.load(f)
text = (root / "judge.txt").read_text()
keys = ("ai", "idle", "auto", "reach")
assert [(m["size"], m["seed"]) for m in report["maps"]] == maps
assert [(m["size"], m["seed"]) for m in reference] == maps
assert [(m["size"], m["seed"]) for m in cached["maps"]] == maps
assert not report["panics"] and not cached["panics"]
lines = [line for line in text.splitlines() if " | AI " in line]
assert len(lines) == 21

def cell(r):
    return f'{r["standing"]:.6f} / {r["rank"]} / +{r["turn"]} {r["why"]}'

def heading(revision):
    print(f"### {revision}\n")
    print("| Map · pick · civ ID | AI | idle | piece | Reach |")
    print("|---|---|---|---|---|")

heading("Easel, 907c000")
for m in report["maps"]:
    ids = [g["civ"] for g in m["led"]]
    assert len(ids) == 3 and ids == sorted(set(ids))
    assert ids == [c["id"] for c in m["standing"]["civs"]]
    end = m["end"]["over"]
    for g in m["led"]:
        assert all(k in g for k in keys)
        assert g["ai"]["turn"] == end["turn"]
        assert g["ai"]["rank"] == m["end"]["ranks"][str(g["civ"])]
        line = lines.pop(0)
        assert re.match(rf'\s*{m["size"]}\s+seed\s+{m["seed"]}\s+\w+ #{g["civ"]} \|', line)
        for k, label in zip(keys, ("AI", "idle", "piece", "Reach")):
            r = g[k]
            assert 0 <= r["standing"] <= 1 and 1 <= r["rank"] <= 3
            assert f'{label} {r["standing"]:.3f} #{r["rank"]} moves {r["rank_changes"]} {r["why"]} +{r["turn"]}' in line
        print(f'| {m["size"]} {m["seed"]} · {m["pick"]} · {g["civ"]} | '
              + " | ".join(cell(g[k]) for k in keys) + " |")
assert not lines
red = report["maps"][0]["led"][0]
replay = json.loads((root / "reach-replay.json").read_text())
page = json.loads((root / "reach-page-reading.json").read_text())
assert red["reach_opening"] == replay["opening"]
assert red["reach_first_digest"] == replay["first_digest"]
assert page["after"]["digest"] == replay["page_digest"]
assert page["orders"][0] == replay["opening"][0]
assert set(page["orders"][1]["order"]["tiles"]) | {166} == set(replay["opening"][1]["order"]["tiles"])
assert abs(replay["shares"]["453"] - red["reach"]["standing"]) < 1e-12
assert replay["rank"] == replay["engine_rank"] == red["reach"]["rank"]
assert replay["turn"] == report["maps"][0]["pick"] + red["reach"]["turn"]
print()
heading("Reference, origin/relay/639-base at 0bebbea")
for m, fresh in zip(cached["maps"], reference):
    assert m["pick"] == fresh["pick"]
    assert [g["civ"] for g in m["led"]] == [g["civ"] for g in fresh["rows"]]
    for g, f in zip(m["led"], fresh["rows"]):
        rows = dict(g)
        for k in ("ai", "reach"):
            r = f[k]
            end = r["end"]
            why = end["why"] if isinstance(end["why"], str) else "fell"
            rows[k] = dict(standing=r["standing"], rank=r["rank"], turn=end["turn"], why=why)
        assert rows["ai"]["rank"] == m["end"]["ranks"][str(g["civ"])]
        assert f["ai"]["end"] == m["end"]["over"]
        if f["ai"]["end"]["turn"] == 200:
            old = next(c for c in m["standing"]["civs"] if c["id"] == g["civ"])
            assert abs(old["at_200"] - f["ai"]["standing"]) < 1e-12
        print(f'| {m["size"]} {m["seed"]} · {m["pick"]} · {g["civ"]} | '
              + " | ".join(cell(rows[k]) for k in keys) + " |")
print()
print("Both runs cover all seven retro maps and all 21 civs in ID order. "
      "Easel text has exactly 21 rows and each of its 84 Standing/place/end triples "
      "matches JSON at text precision. Reference watched end ranks match the cache.")
print()
print("| Score | Reference 0bebbea | Easel 907c000 |")
print("|---|---:|---:|")
scores = [
    ("Standing top at +200","standing","top_200"), ("Standing aligned at +200","standing","aligned_200"),
    ("Lead changes","doubt","lead_changes"), ("Swings","doubt","swings"),
    ("Spread at +200","doubt","spread_200"), ("Orders per 100","decisions","ai_orders_per_100"),
    ("People changed","motion","people_changed"), ("Claims taken","motion","claim_taken"),
    ("Land changed","motion","land_changed"), ("Camps kept","armies","camps_kept"),
    ("Camps lost","armies","camps_lost"), ("Warriors starved","armies","warriors_starved"),
    ("People vs no-army control","armies","people_vs_control"),
    ("Pre-games by centres","health","pregame_by_centres"), ("Panics","health","panics"),
    ("Digest mismatches","health","digest_mismatches"),
]
for label, group, key in scores:
    print(f'| {label} | {cached["total"][group][key]:.6g} | {report["total"][group][key]:.6g} |')
