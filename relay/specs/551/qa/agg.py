# Averages ai-watch*.txt's rows per map and civ: python3 agg.py ai-watch.txt ai-watch-off.txt
import sys,collections
def read(f):
    R=collections.defaultdict(list); m=None
    for l in open(f):
        p=l.split()
        if l.startswith('=='): m=p[1]
        elif l.startswith('+') and not l.startswith('+t') and len(p)>5: R[(m,p[1])].append([float(x) for x in p[2:]])
    return R
on,off=read(sys.argv[1]),read(sys.argv[2])
print('| map | civ | armies | animals | riders | turns-sampled with riders off a store | bare ring | ring at best army | control ring at best army |')
print('|---|---|---|---|---|---|---|---|---|')
for k,v in on.items():
    n=len(v); a=lambda i,v=v: sum(r[i] for r in v)/len(v)
    o=off.get(k,[])
    print('| %s | %s | %.1f | %.1f | %.1f | %d/%d | %.0f | %.0f | %.0f |'%(k[0],k[1],a(0),a(3),a(2),sum(r[8]>0 for r in v),n,a(5),a(6),a(6,o) if o else 0))
