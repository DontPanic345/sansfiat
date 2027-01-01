// Herding clans (share >= 0.1) that lose their whole herd, and how long they stay with none. All AI, pick to +200.
// Usage: node relay/specs/550/qa/emptied.mjs   (needs engine/build-web.sh)
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
const here = fileURLToPath(new URL('../../../../engine/www/', import.meta.url));
const { initSync, Sim, sizes } = await import(`file://${here}pkg/web.js`);
initSync({ module: readFileSync(`${here}pkg/web_bg.wasm`) });
console.log('| map | pick | herder clan-turns | with no animals | emptied in one turn (≥1 animal → 0) | longest run with none | example clan, +turn, animals before, its route cost that turn |\n|---|---|---|---|---|---|---|');
for (const [size, seed] of [['small', 2], ['small', 3], ['small', 6], ['small', 9], ['medium', 8], ['medium', 9], ['large', 8]]) {
  const s = new Sim(seed, JSON.parse(sizes()).find((x) => x.name === size).radius);
  while (!s.phase().includes('choose')) s.act('{"type":"endTurn"}');
  s.act('{"type":"chooseCiv","civ":null}');
  let w = JSON.parse(s.state());
  const pick = w.turn;
  let prev = w.clans, turns = 0, none = 0, emptied = 0, ex = null, long = [0];
  const run = {};
  for (let k = 1; k <= 200; k++) {
    s.act('{"type":"endTurn"}');
    w = JSON.parse(s.state());
    for (const c of Object.values(w.clans)) {
      if (c.herds < 0.1 - 1e-9) { run[c.id] = 0; continue; }
      turns++;
      if (c.store[5] >= 0.01) { run[c.id] = 0; continue; }
      none++;
      run[c.id] = (run[c.id] || 0) + 1;
      if (run[c.id] > long[0]) long = [run[c.id], c.id];
      const p = prev[c.id];
      if (p && p.store[5] >= 1) {
        emptied++;
        const cost = c.routes.reduce((a, r) => a + r.cost, 0);
        if (!ex) ex = `${c.id}, +${k}, ${p.store[5].toFixed(2)}, ${cost.toFixed(1)} (before: ${p.routes.reduce((a, r) => a + r.cost, 0).toFixed(1)})`;
      }
    }
    prev = w.clans;
  }
  console.log(`| ${size} ${seed} | ${pick} | ${turns} | ${none} | ${emptied} | ${long[0]} (clan ${long[1] ?? '-'}) | ${ex ?? '-'} |`);
}
