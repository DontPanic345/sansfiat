// The market the gift row names (fewest hex steps) against the walk to it: steps and days of the cheapest
// path from the store it names, and whether a nearer-by-walk market with foreign clans exists. At the pick, each civ led.
// Usage: node near.mjs ENGINE_DIR size:seed …
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
const [dir, ...maps] = process.argv.slice(2);
const { initSync, Sim, sizes } = await import(pathToFileURL(`${dir}/www/pkg/web.js`).href);
initSync({ module: readFileSync(`${dir}/www/pkg/web_bg.wasm`) });
for (const map of maps) {
  const [size, seed] = map.split(':');
  const sim = new Sim(Number(seed), JSON.parse(sizes()).find((s) => s.name === size).radius);
  while (!sim.ended()) sim.act('{"type":"endTurn"}');
  sim.act('{"type":"chooseCiv","civ":null}');
  const out = [];
  for (let t = 0; t <= 150; t += 5) {
    const v = JSON.parse(sim.view());
    for (const c of Object.values(v.civs)) {
      const g = c.gift_near;
      if (!g) continue;
      const clans = Object.values(v.clans);
      const mine = new Set(c.gift_places.map((p) => p.market));
      const days = (m) => JSON.parse(sim.path(g.from, m, null))?.cost ?? Infinity;
      const best = Object.values(v.markets).filter((m) => !mine.has(m.id) && clans.some((k) => k.market === m.id && k.civ !== c.id)).map((m) => ({ tile: m.tile, d: days(m.tile) })).sort((a, b) => a.d - b.d)[0];
      const named = days(v.markets[g.market].tile);
      out.push({ t, civ: c.name, steps: g.steps, days: named === Infinity ? 'no path' : +named.toFixed(1), best: best && +best.d.toFixed(1) });
    }
    for (let i = 0; i < 5; i++) sim.act('{"type":"endTurn"}');
  }
  const none = out.filter((o) => o.days === 'no path'), worse = out.filter((o) => o.days !== 'no path' && o.days > o.best * 2);
  console.log(map, 'samples', out.length, 'no path', none.length, 'walk over twice the shortest', worse.length, JSON.stringify([...none.slice(0, 3), ...worse.slice(0, 2)]));
}
