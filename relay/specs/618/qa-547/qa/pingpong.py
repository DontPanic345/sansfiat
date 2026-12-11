"""Find armies that go back and forth: every AI army's tile and newest intent for a window of turns.
usage: python3 -I pingpong.py BINARY SAVE FROM TO"""
import json, subprocess, sys, collections
from concurrent.futures import ThreadPoolExecutor
B, F, a, b = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4])
def j(*x): return json.loads(subprocess.run([B, 'inspect', F, *x, '--compact'], capture_output=True, text=True).stdout)
def at(t):
    out = {}
    for u in j('--turn', str(t), '--list', 'units')['rows']:
        if u['kind'] == 'scout': continue
        d = j('--turn', str(t), '#%d' % u['id'])
        why = [n['text'] for n in d['notes'] if n['turn'] == t - 1 and ('marches' in n['text'] or 'fills its pack' in n['text'])]
        out[u['id']] = (u['civ'], u['at']['tile'], why[:1])
    return t, out
with ThreadPoolExecutor(8) as ex: rows = dict(ex.map(at, range(a, b + 1)))
track = collections.defaultdict(list)
for t in sorted(rows):
    for i, (c, tile, why) in rows[t].items(): track[(c, i)].append((t, tile, why))
for (c, i), seq in track.items():
    tiles = [s[1] for s in seq]
    flips = sum(1 for k in range(2, len(tiles)) if tiles[k] == tiles[k - 2] and tiles[k] != tiles[k - 1])
    print(f'civ {c} army {i}: tiles {tiles} flips {flips}' + ('  <- back and forth' if flips >= 4 else ''))
    if flips >= 4: print('   ', seq[0][2], seq[1][2])
