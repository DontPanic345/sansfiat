# Reads the play view on stdin; prints lines for idle armies: note + move to the nearest unaligned (or rival, if RIVAL=1) clan home not targeted.
import re, sys, os
v = sys.stdin.read()
v = v[v.rfind('\nturn '):]
def hd(a, b):
    (q1, r1), (q2, r2) = a, b
    return max(abs(q1-q2), abs(r1-r2), abs((q1+r1)-(q2+r2)))
armies = re.findall(r'^  army (\d+) at (\d+) \((-?\d+), (-?\d+)\): ([\d.]+) warriors.*?pack ([\d.]+) of.*?dest (none|\d+)', v, re.M)
targets = []
m = re.search(r'^  unaligned \(\d+\): (.*)$', v, re.M)
if m:
    for t in re.findall(r'clan (\d+) at (\d+) \((-?\d+), (-?\d+)\) ([\d.]+)', m.group(1)):
        targets.append((int(t[1]), (int(t[2]), int(t[3])), float(t[4]), 'unaligned clan ' + t[0]))
rival = os.environ.get('RIVAL')
if rival:
    m = re.search(r'^  %s \(\d+\): (.*)$' % rival, v, re.M)
    if m:
        for t in re.findall(r'clan (\d+) at (\d+) \((-?\d+), (-?\d+)\) ([\d.]+)', m.group(1)):
            targets.append((int(t[1]), (int(t[2]), int(t[3])), float(t[4]) * 1.5, rival + ' clan ' + t[0]))
skip = set(int(x) for x in os.environ.get('SKIP', '').split(',') if x)
taken = set(int(a[6]) for a in armies if a[6] != 'none')
maxd = int(os.environ.get('MAXD', '9'))
for a in armies:
    uid, tile, q, r, n, pack, dest = a
    if dest != 'none' or int(uid) in skip:
        continue
    here = (int(q), int(r))
    best = None
    for (t, pos, ppl, name) in targets:
        if t in taken or t == int(tile):
            continue
        d = hd(here, pos)
        if d > maxd: continue
        score = ppl / (d + 1)
        if best is None or score > best[0]:
            best = (score, t, d, ppl, name)
    if best:
        taken.add(best[1])
        print(f'note meant: win {best[4]} ({best[3]:.1f} people) did: march army {uid} from {tile} to its home {best[1]}, {best[2]} steps, the best people per step in reach surprised: nothing')
        print('{"type":"move","unit":%s,"to":%d}' % (uid, best[1]))
