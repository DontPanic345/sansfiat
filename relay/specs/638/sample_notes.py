import json,subprocess,sys
S='./target/release/sansfiat'; f=sys.argv[1]
def j(*a):
    return json.loads(subprocess.run([S,'inspect',f,*a,'--compact'],capture_output=True,text=True).stdout)
for t in range(300,481,20):
    rows=j('--turn',str(t),'--list','units')['rows']
    print('== turn',t)
    for r in rows:
        if r.get('kind')!='camp' or r.get('people',0)<=0: continue
        d=j('--turn',str(t),'--id',str(r['id']))
        n=[x for x in (d.get('notes') or []) if x['turn']>=t-1 and not x['text'].startswith(('its line','marching','arrived','forages','went hungry','raised at','its pack','its line'))]
        print(' #%s civ %s %.1f: %s'%(r['id'],d.get('civName'),r['people'],(n[0]['text'][:100] if n else '-')))
