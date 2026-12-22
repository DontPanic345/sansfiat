// One clan, turn by turn, all AI. Usage: node relay/specs/550/qa/clan.mjs SIZE SEED ID FROM TO [STEP]  (turns after the pick)
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
const here = fileURLToPath(new URL('../../../../engine/www/', import.meta.url));
const { initSync, Sim, sizes } = await import(`file://${here}pkg/web.js`);
initSync({ module: readFileSync(`${here}pkg/web_bg.wasm`) });
const [size, seed, id, from, to, step] = process.argv.slice(2).map((x, i) => (i ? Number(x) : x));
const s = new Sim(seed, JSON.parse(sizes()).find((x) => x.name === size).radius);
while (!s.phase().includes('choose')) s.act('{"type":"endTurn"}');
s.act('{"type":"chooseCiv","civ":null}');
console.log('| +turn | people | herd share | animals | animals harvested | all food | fed | route cost | civ | grazing tiles |\n|---|---|---|---|---|---|---|---|---|---|');
for (let k = 1; k <= to; k++) {
  s.act('{"type":"endTurn"}');
  if (k < from || (k - from) % (step || 1)) continue;
  const w = JSON.parse(s.state()), c = w.clans[id];
  if (!c) { console.log(`| ${k} | gone |`); continue; }
  const graze = c.territory.filter((t) => w.tiles[t].claim === c.id).map((t) => w.tiles[t].terrain).join(' ');
  console.log(`| ${k} | ${c.people.toFixed(1)} | ${c.herds} | ${c.store[5].toFixed(2)} | ${c.harvest[5].toFixed(2)} | ${c.harvest.slice(0, 6).reduce((a, b) => a + b, 0).toFixed(2)} | ${c.fed_ratio.toFixed(2)} | ${c.routes.reduce((a, r) => a + r.cost, 0).toFixed(1)} | ${c.civ} | ${graze} |`);
}
