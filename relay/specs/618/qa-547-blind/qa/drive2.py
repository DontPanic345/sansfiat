import subprocess, sys, re, json
B="/home/user/blind/b547/engine/target/release/sansfiat"
G=sys.argv[1]; turns=int(sys.argv[2]); step=int(sys.argv[3]); home_tile=sys.argv[4]; guard=sys.argv[5]; me=sys.argv[6]
maxd=int(sys.argv[7]) if len(sys.argv)>7 else 8
def run(lines):
    p=subprocess.run([B,"play","--game",G],input="\n".join(lines)+"\n",capture_output=True,text=True)
    return p.stdout+p.stderr
def lastview(out):
    i=out.rfind("\nturn "); return out[i+1:] if i>=0 else out
def d(a,b): return (abs(a[0]-b[0])+abs(a[1]-b[1])+abs(a[0]+a[1]-b[0]-b[1]))//2
while True:
    v=lastview(run(["view"]))
    m=re.search(r"turn (\d+), (\d+) of",v)
    if not m: print(v[:300]); break
    since=int(m.group(2))
    if since>=turns: break
    stand=re.search(r"civ \d+ \w+ ([\d.]+)%, rank (\d)[^\n]*you",v)
    store=float(re.search(r"store ([\d.]+) food",v).group(1))
    armies=re.findall(r"army (\d+) at (\d+) \((-?\d+), (-?\d+)\): ([\d.]+) warriors[^\n]*?dest ([^,]+),[^\n]*?hungry (\d+) turns",v)
    targets=[]
    for grp in re.findall(r"^  (\w+) \(\d+\): (.*)$",v,re.M):
        name,body=grp
        if name==me: continue
        for cid,t,q,r,p in re.findall(r"clan (\d+) at (\d+) \((-?\d+), (-?\d+)\) ([\d.]+)",body):
            targets.append((name,cid,int(t),(int(q),int(r)),float(p)))
    lines=[]; taken=set(int(a[5]) for a in armies if a[5].strip()!='none')
    for u,t,q,r,ppl,dest,h in armies:
        h=int(h); pos=(int(q),int(r))
        if u==guard:
            if t!=home_tile and dest.strip()=='none':
                lines+= [f"note meant: keep the guard on my capital did: move {u} back home surprised: nothing", json.dumps({"type":"move","unit":int(u),"to":int(home_tile)}).replace(" ","")]
            continue
        if dest.strip()!='none': continue
        if h>=2 or float(ppl)<1.0:
            if t!=home_tile:
                lines+= [f"note meant: refill hungry army {u} (hungry {h}) did: send it home surprised: packs empty within 3-4 turns off my land", json.dumps({"type":"move","unit":int(u),"to":int(home_tile)}).replace(" ","")]
            continue
        best=None
        for name,cid,tt,tp,p in targets:
            if tt in taken or tt==int(t): continue
            dist=d(pos,tp); lim = maxd if name=='unaligned' else maxd-2
            if dist>lim: continue
            score=p*(2 if name!='unaligned' else 1)/(dist/4+ (1 if name=='unaligned' else 2))
            if best is None or score>best[0]: best=(score,name,cid,tt,dist,p)
        if best:
            _,name,cid,tt,dist,p=best; taken.add(tt)
            lines+= [f"note meant: win {name} clan {cid} ({p} people, {dist} hexes) did: march army {u} onto its home at {tt} surprised: the view offers a march for only one army, so I pick homes from the clan roster",
                     json.dumps({"type":"move","unit":int(u),"to":tt}).replace(" ","")]
    if store>=12 and '{"type":"raise","n":1}' in v and len(armies)<5:
        lines+= [f"note meant: another army to win clans did: raise 2 warriors from the {store:.0f}-food store surprised: nothing",'{"type":"raise","n":2}']
    if since and since//25 != (since-step)//25:
        lines.append(f"note checkpoint: standing {stand.group(1) if stand else '?'} raising: armies on clan homes blocking: hunger off my land and rival armies next: shorter marches")
    n=min(step,turns-since)
    lines+= [f"note meant: let marches land did: end {n}: each army is marching, standing on a home or refilling, and the store refills for the next raise surprised: nothing", f"end {n}"]
    out=run(lines); lv=lastview(out)
    ref=[l for l in out.splitlines() if l.startswith("refused")]
    s=re.search(r"civ \d+ \w+ ([\d.]+)%, rank (\d)[^\n]*you",lv)
    print(since, s.group(0) if s else lv[:120], len(armies), ref[:2], flush=True)
