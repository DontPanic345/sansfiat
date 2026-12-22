import subprocess, sys, re, json
B="/home/user/blind/b547/engine/target/release/sansfiat"
G=sys.argv[1]; turns=int(sys.argv[2]); step=int(sys.argv[3]) if len(sys.argv)>3 else 3
home_tile=sys.argv[4] if len(sys.argv)>4 else None
guard=sys.argv[5] if len(sys.argv)>5 else None
def run(lines):
    p=subprocess.run([B,"play","--game",G],input="\n".join(lines)+"\n",capture_output=True,text=True)
    return p.stdout+p.stderr
def lastview(out):
    i=out.rfind("\nturn ")
    return out[i+1:] if i>=0 else out
done=0
while done<turns:
    v=lastview(run(["view"]))
    m=re.search(r"turn (\d+), (\d+) of",v); since=int(m.group(2))
    if since>=turns: break
    stand=re.search(r"civ \d+ \w+ ([\d.]+)%, rank (\d)[^\n]*you",v)
    lines=[]
    store=float(re.search(r"store ([\d.]+) food",v).group(1))
    marches=re.findall(r'(\{"type":"move","unit":(\d+),"to":(\d+)\})  march army \d+ to (clan \d+ at \d+ \([^)]*\)[^\n]*)',v)
    armies={a:(t,int(h),dest) for a,t,h,dest in re.findall(r"army (\d+) at (\d+) [^\n]*?dest ([^,]+),[^\n]*?hungry (\d+) turns",v) and [(x[0],x[1],x[3],x[2]) for x in re.findall(r"army (\d+) at (\d+) [^\n]*?dest ([^,]+),[^\n]*?hungry (\d+) turns",v)]}
    used=set()
    for o,u,to,desc in marches:
        if u in used or u==guard: continue
        t,h,dest=armies.get(u,(None,0,'none'))
        if h>=2 and home_tile:
            continue
        if dest.strip()!='none': continue
        used.add(u)
        lines.append(f"note meant: win the next clan home the view offers did: {o} - {desc[:80]} surprised: nothing")
        lines.append(o)
    for u,(t,h,dest) in armies.items():
        if h>=2 and home_tile and u not in used and not dest.startswith(home_tile):
            lines.append(f"note meant: save hungry army {u} (hungry {h} turns) did: send it home to {home_tile} to refill surprised: armies go hungry within a few turns off my land")
            lines.append(json.dumps({"type":"move","unit":int(u),"to":int(home_tile)}).replace(" ",""))
    if store>=15 and '{"type":"raise","n":1}' in v and len(armies)<5:
        lines.append(f"note meant: another army to win clans did: raise 2 warriors from the {store:.0f}-food store surprised: nothing")
        lines.append('{"type":"raise","n":2}')
    if since and since//25 != (since-step)//25 and since%25<step:
        lines.append(f"note checkpoint: standing {stand.group(1) if stand else '?'} raising: armies standing on unaligned clan homes blocking: hunger off my land, rivals' armies next: keep short marches from land")
    n=min(step,turns-since)
    lines.append(f"note meant: let marches land did: end {n} because each army is marching to or standing on a clan home and the store refills for the next raise surprised: nothing")
    lines.append(f"end {n}")
    out=run(lines)
    lv=lastview(out)
    ref=[l for l in out.splitlines() if l.startswith("refused")]
    s=re.search(r"civ \d+ \w+ ([\d.]+)%, rank (\d)[^\n]*you",lv)
    print(since, s.group(0) if s else '', len(armies), ref[:2], flush=True)
