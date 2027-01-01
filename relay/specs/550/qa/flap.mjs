// Herds taken up and given up at once, and what they hand out. All AI, pick to +200.
// Usage: node relay/specs/550/qa/flap.mjs   (needs engine/build-web.sh)
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
const here = fileURLToPath(new URL('../../../../engine/www/', import.meta.url));
const { initSync, Sim, sizes } = await import(`file://${here}pkg/web.js`);
initSync({ module: readFileSync(`${here}pkg/web_bg.wasm`) });
console.log('| map | take-ups | given up the next turn | clans that did that 3+ times | animals conjured by all take-ups | of them by take-ups given up the next turn | animals harvested by all herds |\n|---|---|---|---|---|---|---|');
for (const [size, seed] of [['small', 2], ['small', 3], ['small', 6], ['small', 9], ['medium', 8], ['medium', 9], ['large', 8]]) {
  const s = new Sim(seed, JSON.parse(sizes()).find((x) => x.name === size).radius);
  while (!s.phase().includes('choose')) s.act('{"type":"endTurn"}');
  s.act('{"type":"chooseCiv","civ":null}');
  let w = JSON.parse(s.state()), prev = w.clans, last = {}, ups = 0, flaps = 0, all = 0, fl = 0, harvest = 0;
  const per = {};
  for (let k = 1; k <= 200; k++) {
    s.act('{"type":"endTurn"}');
    w = JSON.parse(s.state());
    for (const c of Object.values(w.clans)) {
      harvest += c.harvest[5];
      const p = prev[c.id];
      if (!p) continue;
      if (p.herds === 0 && c.herds > 0) { ups++; const got = Math.max(0, 0.5 * p.people - p.store[5]); all += got; last[c.id] = [k, got]; }
      if (p.herds > 0 && c.herds === 0 && last[c.id]?.[0] === k - 1) { flaps++; fl += last[c.id][1]; per[c.id] = (per[c.id] || 0) + 1; }
    }
    prev = w.clans;
  }
  console.log(`| ${size} ${seed} | ${ups} | ${flaps} | ${Object.values(per).filter((n) => n >= 3).length} | ${all.toFixed(0)} | ${fl.toFixed(0)} | ${harvest.toFixed(0)} |`);
}
