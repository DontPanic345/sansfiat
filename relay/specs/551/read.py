# Reads packs.rs's lines: a row a setting over its maps, the turns capitals fell, and each civ that kept pack
# animals paired with itself in `off`, its ring averaged over the turns it lived.
import sys,json,collections
R=collections.OrderedDict()
for l in sys.stdin:
    p=l.rstrip('\n').split('\t')
    if len(p)==3: R.setdefault(p[0],{})[p[1]]=json.loads(p[2])
print('%-14s'%'set',*['%7s'%x for x in 'ring held claim taken land wins clans caps ended leads swing align ordrs hung% far far% jfar% out% lost starv% beast army horse herd stoAn store'.split()])
for n,m in R.items():
    S=lambda k:sum(x[k] or 0 for x in m.values()); c=[y for x in m.values() for y in x['civs']]; M=lambda k:sum((y[k] or 0)for y in c)/len(c)
    p=lambda a,b:100*S(a)/max(1,S(b))
    v=[M('ring'),M('held'),S('claimtaken'),S('taken'),S('land'),S('wins'),S('clans'),S('caps'),sum(1 for x in m.values() if x['over'] and x['over']['why']=='conquest'),S('leads'),S('swings'),S('aligned')/len(m),S('orders')/len(m),p('hu','at'),S('far'),p('farh','far'),p('jfarh','jfar'),p('outh','out'),S('lost'),p('starve','ct'),M('beasts'),M('army'),M('horse'),M('herd'),M('store_an'),M('store')]
    print('%-14s'%n,*['%7.2f'%x if x!=int(x) else '%7d'%x for x in v])
print()
for n,m in R.items(): print('%-14s falls'%n, sorted(t for x in m.values() for t in x.get('falls',[])))

for n,m in R.items():
    S=lambda k:sum(x.get(k) or 0 for x in m.values())
    print('%-14s horsemen: %d army-turns, %d off the post, %d claimed tiles taken, %d clans won'%(n,S('hor'),S('haway'),S('hclaim'),S('hwins')))

off=R.get('off')
if off:
    print()
    for n,m in R.items():
        if n=='off': continue
        per=lambda y,k: y[k]*20/max(1,y['n']//10)
        P=[(per(a,k),per(b,k)) for k in ('ring','held') for k2 in [k] for g in m for a,b in zip(off[g]['civs'],m[g]['civs']) if b['beasts']>0.1]
        h=len(P)//2
        if not h: continue
        for k,q in (('ring',P[:h]),('held',P[h:])):
            print('%-14s %s, civs with pack animals: %.1f -> %.1f, %d of %d more'%(n,k,sum(a for a,_ in q)/h,sum(b for _,b in q)/h,sum(b>a for a,b in q),h))
