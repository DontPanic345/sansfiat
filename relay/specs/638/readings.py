"""Run the seven 200-turn all-AI readings.

From the repository root, with the release CLI built:
    python3 -I relay/specs/638/readings.py > /tmp/638-support.md
The markdown is the support portion of readings.md. The reasons go to army-reasons.tsv.
"""
import argparse
from collections import Counter, defaultdict
import csv
import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
ENGINE = HERE.parents[2] / "engine"
ROSTER = ("Red", "Blue", "Gold")
# Pick and baseline readings from base.md, in civ colour order.
MAPS = [
    ("small", 2, 281, (21.5, 21.2, 8.4), (30, 8, 1, 1, 14, 1)),
    ("small", 3, 179, (13.7, 6.4, 5.4), (54, 3, 0, 0, 5, 1)),
    ("small", 6, 250, (11.5, 9.6, 10.0), (28, 4, 0, 6, 3, 2)),
    ("small", 9, 249, (9.9, 6.3, 13.6), (45, 1, 5, 0, 5, 0)),
    ("medium", 8, 280, (5.9, 3.8, 4.2), (19, 0, 0, 0, 0, 0)),
    ("medium", 9, 294, (7.6, 5.1, 5.1), (35, 0, 1, 0, 0, 0)),
    ("large", 8, 309, (2.6, 4.3, 2.6), (41, 2, 0, 2, 6, 1)),
]
RADII = {"small": 16, "medium": 23, "large": 33}


def table(title, headers, rows):
    print(f"## {title}\n")
    print("| " + " | ".join(headers) + " |")
    print("|" + "|".join("---" for _ in headers) + "|")
    for row in rows:
        print("| " + " | ".join(map(str, row)) + " |")
    print()


def capture(*cmd):
    return subprocess.check_output(cmd, text=True)


def build_inspector(tmp):
    messages = capture(
        "cargo", "build", "--release", "--manifest-path", ENGINE / "Cargo.toml",
        "-p", "sansfiat", "--message-format=json",
    )
    libraries = {}
    search = set()
    for line in messages.splitlines():
        msg = json.loads(line)
        if msg["reason"] == "compiler-artifact":
            for path in msg["filenames"]:
                search.add(Path(path).parent)
                if path.endswith(".rlib"):
                    libraries[msg["target"]["name"]] = Path(path)
    binary = tmp / "readings-inspect"
    subprocess.run([
        "rustc", "--edition=2021", "-O",
        *(f"-Ldependency={directory}" for directory in sorted(search)),
        "--extern", f"engine={libraries['engine']}",
        "--extern", f"serde_json={libraries['serde_json']}",
        HERE / "readings-inspect.rs", "-o", binary,
    ], check=True)
    return binary


def snapshot(clans, clan):
    return clans.get(str(clan), [None, None])


def support(cli, inspector, reason_file):
    motion, standings, campaigns, freeings, claims, cutoff, reason_counts = ([] for _ in range(7))
    for size, seed, pick, base_standing, base_motion in MAPS:
        name = f"{size} {seed}"
        print(f"Reading {name}", file=sys.stderr, flush=True)
        opts = ["--size", size, "--seed", str(seed)]
        raw = json.loads(capture(cli, "run", *opts, "--turns", str(pick + 200), "--events-json"))
        window = [e for e in raw["events"] if pick <= e["turn"] < pick + 200]
        sampled = name in {"small 2", "medium 8"}
        turns = {
            row["turn"]: row
            for row in map(json.loads, capture(inspector, str(RADII[size]), str(seed), str(pick),
                                               "reasons" if sampled else "").splitlines())
        }
        first, last = turns[pick], turns[pick + 200]
        names = {int(civ): colour for civ, colour in first["civs"].items()}
        ids = {colour: civ for civ, colour in names.items()}

        def who(civ):
            return names[civ] if civ is not None else "unaligned"

        current = [f"{first['standing'][str(ids[colour])] * 100:.1f}" for colour in ROSTER]
        standings.append((name, pick, " / ".join(f"{n}%" for n in current),
                          " / ".join(f"{n:.1f}%" for n in base_standing),
                          sum(float(a) == b for a, b in zip(current, base_standing)),
                          "limit" if first["pregame"]["by_limit"] else "centres"))

        kinds = Counter(e["kind"] for e in window)
        joined = Counter(e.get("by", "missing") for e in window if e["kind"] == "clanJoined")
        left = Counter(e.get("by", "missing") for e in window if e["kind"] == "clanLeft")
        assert set(joined) <= {"army", "gift", "trade"}, joined
        assert set(left) <= {"gift", "trade"}, left
        show = lambda counts: ", ".join(f"{by} {n}" for by, n in sorted(counts.items())) or "none"
        b_join, b_left, b_gift, b_trade, b_claim, b_fall = base_motion
        motion.append((name, show(joined), show(left), kinds["clanFreed"], b_join, b_left,
                       f"{b_gift} / {b_trade}", f"{kinds['claimTaken']} / {b_claim}",
                       f"{kinds['capitalFell']} / {b_fall}"))

        won = Counter(e["civ"] for e in window if e["kind"] == "clanJoined" and e.get("by") == "army")
        freed, lost, near, answered, answered_near, followed_near = (Counter() for _ in range(6))
        by_turn = defaultdict(list)
        by_clan = defaultdict(list)
        for index, e in enumerate(window):
            by_turn[e["turn"]].append(e)
            if e["clan"] is not None:
                by_clan[e["clan"]].append((index, e))

        for index, e in enumerate(window):
            turn, tile, clan = e["turn"], e["tile"], e["clan"]
            before, after = turns[turn], turns[turn + 1]
            if e["kind"] == "clanFreed":
                by, former = e["civ"], e["other"]
                freed[by] += 1
                lost[former] += 1
                walks = {(k, owner): army for k, owner, army in after["walks"]}
                local = [(u, distance) for u, distance in walks[clan, former]
                         if distance is not None and distance <= 5]
                next_joins = [j for i, j in by_clan[clan] if i > index and j["kind"] == "clanJoined"]
                nxt = next(iter(next_joins), None)
                backs = [j["turn"] - turn for j in next_joins if j["civ"] == former and j["turn"] - turn <= 5]
                visits, followed = [], []
                for offset in range(1, min(5, pick + 199 - turn) + 1):
                    later = turns[turn + 1 + offset]
                    home, _ = snapshot(later["clans"], clan)
                    if any(owner == former and at == tile for _, owner, at in later["armies"]):
                        visits.append(offset)
                    if any(owner == former and at == home for _, owner, at in later["armies"]):
                        followed.append(offset)
                near[former] += bool(local)
                answered[former] += bool(visits or backs)
                answered_near[former] += bool(local and (visits or backs))
                followed_near[former] += bool(local and (followed or backs))
                show_turns = lambda entries: ", ".join(f"+{n}" for n in entries) or "—"
                freeings.append((name, turn, clan, who(by), who(former),
                                 f"{who(nxt['civ'])}, {nxt['by']}, +{nxt['turn'] - turn}" if nxt else "—",
                                 ", ".join(f"{u} in {t}" for u, t in local) or "—",
                                 show_turns(visits), show_turns(followed), show_turns(backs),
                                 min(5, pick + 199 - turn)))

            if e["kind"] != "claimTaken":
                continue
            old, taker = e["civ"], e["other"]
            home_before = {k for k, (t, _) in before["clans"].items() if t == tile}
            home_after = {k for k, (t, _) in after["clans"].items() if t == tile}
            marked = home_before | home_after
            for k in sorted(marked, key=int):
                former = who(snapshot(before["clans"], k)[1]) if k in before["clans"] else "absent"
                current = who(snapshot(after["clans"], k)[1]) if k in after["clans"] else "absent"
                same_turn = [
                    j["kind"] + (" by " + j["by"] if j.get("by") else "")
                    for _, j in by_clan[int(k)]
                    if j["turn"] == turn and j["kind"] in {"clanFreed", "clanJoined", "clanLeft"}
                ]
                claims.append((name, turn, tile, e["unit"], who(old), who(taker), k, former, current,
                               ", ".join(same_turn) or "—"))

            takes = [j for j in by_turn[turn] if j["kind"] == "claimTaken" and j["civ"] == old]
            if e["amount"] < 2 or len(takes) != 1:
                continue
            if any(j["kind"] == "capitalFell" and j["civ"] == old for j in by_turn[turn]):
                continue
            for k, (home, former) in before["clans"].items():
                if home == tile or former is None or after["clans"].get(k) != [home, former]:
                    continue
                if before["claims"].get(str(home)) != old or str(home) in after["claims"]:
                    continue
                if any(at == home and owner != former for _, owner, at in after["armies"]):
                    continue
                cutoff.append((name, turn, tile, int(e["amount"]), k, home, who(old), who(former)))

        for civ, colour in names.items():
            end = f"{last['standing'][str(civ)] * 100:.1f}%" if civ in last["alive"] else "fell"
            campaigns.append((name, f"{colour} {civ}", won[civ], freed[civ], lost[civ], near[civ],
                              answered[civ], answered_near[civ], followed_near[civ], end))
        assert len([e for e in window if e["kind"] == "clanFreed"]) == sum(
            len(row["walks"]) for row in turns.values()
        ), name
        if sampled:
            notes = Counter()
            verified = False
            for t, row in turns.items():
                for army, civ, at, dest, note in row["reasons"]:
                    reason = note["text"] if note else ""
                    reason_file.writerow([name, t - pick, t, who(civ), army, at["q"], at["r"],
                                          dest, note["turn"] if note else "", reason])
                    notes["samples"] += 1
                    notes["named"] += bool(re.search(r"\b(?:clan \d+|capital|post(?:ed)?|rival army)\b", reason))
                    if reason and not verified:
                        cli_note = json.loads(capture(cli, "inspect", *opts, "--turn", str(t), f"#{army}"))
                        assert cli_note["notes"][0] == note
                        verified = True
            assert verified, name
            reason_counts.append((name, notes["named"], notes["samples"]))

    render(motion, standings, campaigns, freeings, claims, cutoff, reason_counts)


def render(motion, standings, campaigns, freeings, claims, cutoff, reason_counts):
    print("## All-AI event audit\n")
    print("Each map uses `sansfiat run --events-json` to pick +200. Event turns run from pick")
    print("through pick +199. A state at turn N+1 includes the events of turn N. The")
    print("base.md event cut starts around the pick at its first join, so the base motion")
    print("is approximate. A cause omitted from a count is zero.\n")
    table("Clan motion", ("Map", "Piece joins", "Piece leaves", "Piece freeings",
                         "Base land joins", "Base land leaves", "Base gift / trade joins",
                         "Claims taken piece / base", "Falls piece / base"), motion)
    table("Standing at the pick", ("Map", "Pick", "Piece Red / Blue / Gold",
                                  "Base Red / Blue / Gold", "Shares that match", "Pre-game ends by"), standings)
    table("Army campaigns by civ", ("Map", "Civ", "Army wins", "Freeings", "Losses",
                                   "Reachable losses", "Answered", "Answered within reach", "Following moving home within reach", "At +200"), campaigns)
    reachable = sum(row[5] for row in campaigns)
    answered = sum(row[7] for row in campaigns)
    followed = sum(row[8] for row in campaigns)
    print(f"Former owners answer {answered} of {reachable} losses with an army within five turns' walk. Following the clan if it moves its home gives {followed} of {reachable}.\n")
    print("Reach uses the army's cheapest land/pass path at the end of the freeing turn, from")
    print("zero banked walking labour. It prices terrain, rivers and trails. It gives an")
    print("army credit for the walk even when supply or a rival might stop it. An answer")
    print("is a former owner's army on the freed tile at the end of a later turn, or a join back")
    print("to that civ. A dash in the next-join column means no join in the 200-turn window.\n")
    table("Every freeing and what follows", ("Map", "Event turn", "Clan", "Freed by", "Lost by",
                                           "Next join", "Army / turns within 5",
                                           "Former army on freed tile", "Former army on current home", "Joined former civ", "Turns observed"), freeings)
    print("Each row below names a clan on the taken tile at the beginning or end of the")
    print("event turn. Same-turn events show where the separate army or leaning rule")
    print("also acts. A claim without a clan on its taken tile has no row here.\n")
    table("ClaimTaken on a clan home", ("Map", "Event turn", "Taken tile", "Army", "Land lost by",
                                      "Taken by", "Clan", "Civ at turn N", "Civ at N+1", "Other event"), claims)
    print("For cutoffs, the owner has exactly one ClaimTaken that turn, loses more than")
    print("one tile and does not fall. These aligned homes lose land without a rival army")
    print("on them and keep their allegiance.\n")
    table("Claim cutoffs with unchanged allegiance", ("Map", "Event turn", "Taken tile", "Tiles lost",
                                                     "Clan", "Its home", "Land lost by", "Civ at N and N+1"), cutoff)
    print("[Every twenty-turn army reading](army-reasons.tsv) uses the latest note from")
    print("the same inspect call as the CLI. One note per sampled map is checked against")
    print("`sansfiat inspect --turn`. The count below looks for a numbered clan, rival")
    print("army, capital or post (including posted at) in that latest note.\n")
    table("Latest reasons", ("Map", "Named objective", "Total army samples"), reason_counts)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cli", type=Path, default=ENGINE / "target/release/sansfiat")
    parser.add_argument("--reasons", type=Path, default=HERE / "army-reasons.tsv")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="sansfiat-readings-") as folder:
        inspector = build_inspector(Path(folder))
        with args.reasons.open("w", newline="") as out:
            rows = csv.writer(out, delimiter="\t", lineterminator="\n")
            rows.writerow(["map", "after pick", "state turn", "civ", "army",
                           "q", "r", "destination tile", "note turn", "latest reason"])
            support(args.cli.resolve(), inspector, rows)


if __name__ == "__main__":
    main()
