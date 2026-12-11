#!/bin/bash
# stuck.sh BIN SAVE TURN : each army alive at TURN with the turn of its newest reason and its pack
BIN=$1; S=$2; T=$3
for u in $($BIN inspect $S --turn $T --list units | python3 -c "
import json,sys; d=json.load(sys.stdin); print(' '.join(str(r['id']) for r in d['rows'] if r['kind']=='camp'))"); do
 $BIN inspect $S "#$u" --turn $T | python3 -c "
import json,sys; d=json.load(sys.stdin); s=d['state']; st=s.get('store') or []
n=d['notes'][0] if d['notes'] else {'turn':-1,'text':''}
print('  unit',d['id'],'civ',d['civ'],'people',round(s.get('people',0),1),'tile',d['at']['tile'],'pack',round(sum(st),1),'newest reason at',n['turn'],'(',$T-n['turn'],'turns ago):',n['text'][:70])"
done
