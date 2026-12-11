"""Sample every AI army's reasons in an all-AI game: what each army meant at each sampled turn.
usage: python3 -I notes.py BINARY SAVE PICK [STEP] [SPAN]
Prints one row per army per sampled turn: turn, civ, army, people, tile, and its newest note of intent (turn: text)."""
import json, subprocess, sys, collections
from concurrent.futures import ThreadPoolExecutor
B, F, pick = sys.argv[1], sys.argv[2], int(sys.argv[3])
step = int(sys.argv[4]) if len(sys.argv) > 4 else 15
span = int(sys.argv[5]) if len(sys.argv) > 5 else 200
def j(*a):
    return json.loads(subprocess.run([B, 'inspect', F, *a, '--compact'], capture_output=True, text=True).stdout)
def sample(t):
    rows = []
    for u in j('--turn', str(t), '--list', 'units')['rows']:
        if u['kind'] == 'scout': continue
        d = j('--turn', str(t), '#%d' % u['id'])
        words = ('marches', 'holds', 'stands on', 'defend', 'raid', 'pillag', 'goes home', 'takes', 'attack')
        intent = [f"{n['turn']}: {n['text']}" for n in d['notes'] if any(x in n['text'] for x in words) and 'marching to' not in n['text']][:1]
        rows.append((t, u['civ'], u['id'], round(u['people'], 1), u['at']['tile'], intent))
    return rows
turns = list(range(pick, pick + span + 1, step))
with ThreadPoolExecutor(8) as ex:
    out = [r for rs in ex.map(sample, turns) for r in rs]
tags = collections.Counter()
for t, c, i, p, tile, now in out:
    s = ' | '.join(now)
    tag = ('take' if 'to win the clans' in s or 'holds the clan home' in s else
           'defend' if 'defend' in s or "stands on its clans' home" in s else
           'capital' if 'capital' in s else 'none' if not s else 'other')
    tags[(c, tag)] += 1
    print(f'+{t-pick} civ {c} army {i} {p}p at {tile} [{tag}]: {s[:260]}')
print('by civ and intent:', dict(sorted(tags.items())))
