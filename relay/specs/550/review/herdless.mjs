// One map, all AI, pick to +200: herders with no animals, and take-ups given up the next turn.
// Usage: node relay/specs/550/review/herdless.mjs small 2   (needs engine/build-web.sh)
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
const here = fileURLToPath(new URL('../../../../engine/www/', import.meta.url));
const { initSync, Sim, sizes } = await import(`file://${here}pkg/web.js`);
initSync({ module: readFileSync(`${here}pkg/web_bg.wasm`) });
const [size, seed] = [process.argv[2], Number(process.argv[3])];
const s = new Sim(seed, JSON.parse(sizes()).find((x) => x.name === size).radius);
while (!s.phase().includes('choose')) s.act('{"type":"endTurn"}');
s.act('{"type":"chooseCiv","civ":null}');
let prev = JSON.parse(s.state()).clans;
let turns = 0, exact = 0, tiny = 0, long = 0, emptied = 0, ups = 0, flaps = 0, given = 0, flapGiven = 0, eaten = 0;
const run = {}, last = {};
for (let k = 1; k <= 200; k++) {
  s.act('{"type":"endTurn"}');
  const { clans } = JSON.parse(s.state());
  for (const c of Object.values(clans)) {
    eaten += c.harvest[5];
    const p = prev[c.id];
    if (c.herds > 0) {
      turns++;
      if (c.store[5] <= 0) exact++;
      if (c.store[5] < 0.01) { tiny++; run[c.id] = (run[c.id] || 0) + 1; long = Math.max(long, run[c.id]); } else run[c.id] = 0;
    } else run[c.id] = 0;
    if (!p) continue;
    if (p.herds > 0 && p.store[5] >= 1 && c.store[5] < 0.01) emptied++;
    if (p.herds === 0 && c.herds > 0) { ups++; const got = Math.max(0, 0.5 * p.people - p.store[5]); given += got; last[c.id] = [k, got]; }
    if (p.herds > 0 && c.herds === 0 && last[c.id]?.[0] === k - 1) { flaps++; flapGiven += last[c.id][1]; }
  }
  prev = clans;
}
console.log(`| ${size} ${seed} | ${turns} | ${exact} | ${tiny} | ${long} | ${emptied} | ${ups} | ${flaps} | ${given.toFixed(0)} | ${flapGiven.toFixed(0)} | ${eaten.toFixed(0)} |`);
