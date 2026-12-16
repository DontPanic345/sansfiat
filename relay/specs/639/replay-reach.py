#!/usr/bin/env python3
"""Independent replay of one Reach game through `play --game` (the text front end).

    replay-reach.py SIZE SEED CIV [REPORT.json]   # CIV is 1-based, in id order; REPORT.json adds the sweep's own Reach row

Runs `sweep --trace-reach` for the whole game, then plays the very orders it sent through `play --game`
(each accepted order as its JSON line, then `end`), and prints the played game's judge JSON beside the
trace's last Standing and place. The two agree when the sweep's led Reach run is the game a player would
have played with those lines.
"""
import json, subprocess, sys, tempfile, os

B = os.environ.get("SANSFIAT", "engine/target/release/sansfiat")
size, seed, civ = sys.argv[1], sys.argv[2], sys.argv[3]
d = tempfile.mkdtemp(prefix="reach-replay-")
trace = os.path.join(d, "trace.jsonl")
subprocess.run([B, "sweep", "--trace-reach", "--size", size, "--seed", seed, "--civ", civ,
                "--turns", "1000", "--sample", "1000", "--out", trace], check=True)
rows = [json.loads(l) for l in open(trace)]
check, turns = rows[-1], rows[:-1]
lines = []
for t in turns:
    for o in t["orders"]:
        if o["accepted"]:
            lines.append(json.dumps(o["action"]["order"], separators=(",", ":")))
    lines.append("end")
game = os.path.join(d, "game.json")
p = subprocess.run([B, "play", "--game", game, "--seed", seed, "--size", size, "--civ", civ],
                   input="\n".join(lines) + "\n", capture_output=True, text=True, check=True)
refused = [l for l in p.stdout.splitlines() if l.startswith("refused") or "refused:" in l[:12]]
j = json.loads(subprocess.run([B, "judge", game, "--json"], capture_output=True, text=True, check=True).stdout)
d2 = subprocess.run([B, "digest", "--game", game], capture_output=True, text=True, check=True).stdout.split()
rep = json.load(open(sys.argv[4])) if len(sys.argv) > 4 else None
row = None
if rep:
    for m in rep["maps"]:
        if m["size"] == size and str(m["seed"]) == seed:
            row = m["led"][int(civ) - 1]["reach"]
c = check["check"]
print(json.dumps({"dir": d, "size": size, "seed": seed, "civ": civ, "turnsPlayed": check["check"]["turnsPlayed"],
                  "traceDigest": c["digest"], "replayedGameDigest": d2[-1],
                  "traceFinalStanding": c["finalStanding"], "traceFinalRank": c["finalRank"], "finalPeople": c["finalPeople"], "over": c["over"],
                  "sweepReachRow": row, "ordersSent": len(lines) - len(turns),
                  "refusedLines": len(refused),
                  "judgeStanding": j.get("standing")}, indent=1))
