const fs=require('fs');const [f,from,to]=process.argv.slice(2);
const ev=JSON.parse(fs.readFileSync(f,'utf8')).events.filter(e=>e.turn>=+from&&e.turn<+to);
const k={};for(const e of ev){if(/clan|Clan/.test(e.kind)&&/join|free|left|lost|Joined|Freed/i.test(e.kind)){const key=e.kind+(e.by?':'+e.by:'');k[key]=(k[key]||0)+1}}
console.log(k);
const t={};for(const e of ev){if(/joins|freed/.test(e.text)){const m=e.text.match(/won by (\w+)'s (army|gifts|trade)|won by ([\w ]+?)$|freed from (\w+) by (\w+)'s army/);const key=e.text.replace(/Clan \d+/,'Clan N').replace(/\(.*?\)/g,'');t[key]=(t[key]||0)+1}}
console.log(Object.entries(t).sort((a,b)=>b[1]-a[1]).slice(0,30).map(([a,b])=>b+'  '+a).join('\n'));
