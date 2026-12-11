"""Count the piece's events in an all-AI game: `replay FILE --events-json` into this.
usage: python3 -I events.py EVENTS.json PICK [STEP]"""
import json, sys, collections, re
d = json.load(open(sys.argv[1])); pick = int(sys.argv[2]); step = int(sys.argv[3]) if len(sys.argv) > 3 else 25
ev = d['events']
kinds = ['clanJoined', 'clanFreed', 'clanLeft', 'tileTaken', 'capitalFell', 'armySurrendered', 'fight']
rows = collections.defaultdict(collections.Counter)
how = collections.Counter()
for e in ev:
    t = e['turn']
    if t < pick: continue
    b = (t - pick) // step
    k = e['kind']
    rows[b][k] += 1
    if k == 'clanJoined':
        m = re.search(r': (won by [^ ]+ ?\w*|[a-z ]+)', e['text'])
        txt = e['text']
        tag = 'army' if 'army on its home' in txt else ('trade' if 'trade' in txt else ('gift' if 'gift' in txt else 'other'))
        how[tag] += 1
        rows[b]['join_' + tag] += 1
allk = sorted({k for r in rows.values() for k in r})
show = [k for k in allk if k.startswith('join_') or k in ('clanFreed', 'clanLeft', 'capitalFell', 'landTaken', 'claimTaken', 'unitSurrendered', 'fought')]
print('turns from pick |', ' | '.join(show))
for b in sorted(rows):
    print(f'+{b*step}-{b*step+step-1} |', ' | '.join(str(rows[b][k]) for k in show))
print('joins by how:', dict(how))
print('all kinds after pick:', dict(sum(rows.values(), collections.Counter()).most_common()))
