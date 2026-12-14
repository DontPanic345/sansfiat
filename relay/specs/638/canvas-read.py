"""Clan motion per civ from `sansfiat replay F --events-json` (or `run --events-json`), after the pick.

won: joined by army (of those, back: a clan freed from that civ, won back); freed: freed by it;
lost: freed from it; answered: of its freed clans, won back by it; taken: of its freed clans, won by the freer.
"""
import json, sys
from collections import defaultdict

ev = json.load(open(sys.argv[1]))["events"]
names = {}
pick = None
for e in ev:
    if e["kind"] == "civFounded":
        pick = e["turn"]
        names[e["civ"]] = e["text"].split(" ")[0]
end = pick + 200
c = defaultdict(lambda: defaultdict(int))
last_free = {}
for e in ev:
    if not (pick < e["turn"] <= end):
        continue
    if e["kind"] == "clanFreed":
        c[e["civ"]]["freed"] += 1
        if e["other"] is not None:
            c[e["other"]]["lost"] += 1
        last_free[e["clan"]] = (e["civ"], e["other"])
    elif e["kind"] == "clanJoined":
        civ = e["civ"]
        c[civ][e.get("by") or "?"] += 1
        f = last_free.pop(e["clan"], None)
        if f and e.get("by") == "army":
            freer, left = f
            if left == civ:
                c[civ]["back"] += 1
            elif left is not None and freer == civ:
                c[left]["taken"] += 1
total = sum(v["army"] + v["freed"] for v in c.values())
print(f"pick {pick}; changes by army {total}")
for civ in sorted(names):
    v = c[civ]
    print(f"  {names[civ]:5} won {v['army']:3} (back {v['back']:2})  freed {v['freed']:3}  lost {v['lost']:3} (answered {v['back']:2}, taken {v['taken']:2})  gift {v['gift']} trade {v['trade']}")
