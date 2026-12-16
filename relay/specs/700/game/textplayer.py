# A player that knows only the text view: each turn it keeps four warriors on its capital (the raise
# line the view offers), and sends the order the view names "the clan in reach" for an army off the
# capital, raising a second army when it has none. Then it ends the turn.
import subprocess, sys, re
B="/tmp/sf"
game, seed, size, civ, turns = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4], int(sys.argv[5])
def call(lines, new=False):
    args=[B,"play","--game",game]
    if new: args+=["--seed",seed,"--size",size,"--civ",civ]
    return subprocess.run(args,input="\n".join(lines)+"\n",capture_output=True,text=True).stdout
out=call([],True)
for t in range(turns):
    if "the game is over" in out: break
    lines=[]
    m=re.search(r'capital: held by your army, ([0-9.]+) warriors', out)
    w=float(m.group(1)) if m else 0
    cap=re.search(r'^\s*(\{"type":"raise","n":1,"into":(\d+)\})', out, re.M)
    guard=None
    if m:
        # the army on the capital: the one whose unit line says "at its capital"
        g=re.search(r'^  army (\d+) at .*at its capital', out, re.M)
        guard=g.group(1) if g else None
    if w<4:
        r=re.search(r'^\s*(\{"type":"raise","n":1,"into":%s\})'%guard, out, re.M) if guard else None
        r=r or re.search(r'^\s*(\{"type":"raise","n":1\})', out, re.M)
        if r: lines.append(r.group(1))
    every=re.findall(r'^\s*(\{"type":"move","unit":(\d+),"to":\d+\})\s+the clan in reach', out, re.M)
    reach=[l for l in every if l[1]!=guard]
    armies=re.findall(r'^  army (\d+) at ', out, re.M)
    new=re.search(r'^\s*(\{"type":"raise","n":1\})', out, re.M)
    if reach: lines.append(reach[0][0])
    elif len(armies)<2 and new and w>=4: lines.append(new.group(1))
    elif every: lines.append(every[0][0])
    lines.append("end")
    out=call(lines)
print([l for l in out.split("\n") if " you" in l][:1], out.split("\n")[0])
