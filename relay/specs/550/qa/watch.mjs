// All-AI game on a retro map, sampled every turn from the pick to +200, herds on and off.
// Usage: node relay/specs/550/qa/watch.mjs SIZE SEED   (needs engine/build-web.sh)
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
const here = fileURLToPath(new URL('../../../../engine/www/', import.meta.url));
const { initSync, Sim, sizes } = await import(`file://${here}pkg/web.js`);
initSync({ module: readFileSync(`${here}pkg/web_bg.wasm`) });
const [size, seed] = [process.argv[2], Number(process.argv[3])];
const radius = JSON.parse(sizes()).find((s) => s.name === size).radius;
const dist = (a, b) => (Math.abs(a.q - b.q) + Math.abs(a.r - b.r) + Math.abs(a.q + a.r - b.q - b.r)) / 2;
const out = [];
for (const herds of [true, false]) {
  const save = JSON.parse(new Sim(seed, radius).save());
  save.config.herds = herds;
  const s = Sim.load(JSON.stringify(save));
  while (!s.phase().includes('choose')) s.act('{"type":"endTurn"}');
  s.act('{"type":"chooseCiv","civ":null}');
  let w = JSON.parse(s.state());
  const pick = w.turn;
  const civIds = Object.keys(w.civs).map(Number);
  const series = [];
  const t = { both: 0, clanTurns: 0, herdTurns: 0, herdTiny: 0, farmerWide: 0, farmerTurns: 0, moves: 0, movesLost: 0,
    daughters: 0, daughtersBare: 0, takeups: 0, retakes: 0, conjured: 0, conjuredRe: 0, animalHarvest: 0, herderStarve: 0,
    otherStarve: 0, reach: { h: 0, f: 0 }, n: { h: 0, f: 0 }, tiles: { h: 0, f: 0 }, ppl: { h: 0, f: 0 }, marketTurns: 0, marketTraded: 0,
    civStoreAnimalsMax: 0, unalignedHerders: 0 };
  const took = {};
  let prev = w.clans;
  const standing = {};
  for (let k = 1; k <= 200; k++) {
    s.act('{"type":"endTurn"}');
    w = JSON.parse(s.state());
    const clans = Object.values(w.clans);
    for (const c of clans) {
      t.clanTurns++;
      const a = c.store[5];
      const home = w.tiles[c.home];
      const reach = Math.max(0, ...c.territory.map((i) => dist(home, w.tiles[i])));
      if (c.fields > 0 && c.herds > 0) t.both++;
      t.animalHarvest += c.harvest[5];
      const h = c.herds >= 0.1 - 1e-9, f = c.fields >= 0.1 - 1e-9;
      if (h) { t.herdTurns++; if (a < 0.1) t.herdTiny++; if (c.civ == null) t.unalignedHerders++; if (c.starving) t.herderStarve++; } else if (c.starving) t.otherStarve++;
      if (f) { t.farmerTurns++; if (reach > 2) t.farmerWide++; }
      if (k === 200 && (h || f)) { const g = h ? 'h' : 'f'; t.reach[g] += reach; t.n[g]++; t.tiles[g] += c.territory.length; t.ppl[g] += c.people; }
      const p = prev[c.id];
      if (p && p.herds > 0 && c.herds > 0 && p.home !== c.home) { t.moves++; if (a < 0.5 * p.store[5]) t.movesLost++; }
      if (!p && c.parent != null && prev[c.parent]?.herds > 0 && c.herds > 0) { t.daughters++; if (a <= 0) t.daughtersBare++; }
      if (c.herds > 0 && (!p || p.herds === 0) && p) {
        t.takeups++;
        const want = Math.max(0, 0.5 * p.people - p.store[5]);
        t.conjured += want;
        if (took[c.id]) { t.retakes++; t.conjuredRe += want; }
        took[c.id] = (took[c.id] || 0) + 1;
      }
    }
    for (const m of Object.values(w.markets)) { t.marketTurns++; if ((m.ware?.[5] ?? 0) > 0) t.marketTraded++; }
    for (const id of civIds) t.civStoreAnimalsMax = Math.max(t.civStoreAnimalsMax, w.civs[id]?.store[5] ?? 0);
    const all = clans.reduce((x, c) => x + c.people, 0) + Object.values(w.units).reduce((x, u) => x + (u.people ?? 0), 0);
    const row = { turn: w.turn - pick };
    for (const id of civIds) {
      const mine = clans.filter((c) => c.civ === id);
      const ppl = mine.reduce((x, c) => x + c.people, 0) + Object.values(w.units).filter((u) => u.civ === id).reduce((x, u) => x + (u.people ?? 0), 0);
      const food = mine.reduce((x, c) => x + c.harvest.slice(0, 6).reduce((p, q) => p + q, 0), 0);
      const an = mine.reduce((x, c) => x + c.harvest[5], 0);
      const hc = mine.filter((c) => c.herds >= 0.1 - 1e-9);
      row[id] = { standing: ppl / all, clans: mine.length, herding: hc.length, stock: hc.reduce((x, c) => x + c.store[5], 0), animalShare: food ? an / food : 0,
        farming: mine.filter((c) => c.fields >= 0.1 - 1e-9).length };
      (standing[id] ||= []).push(ppl / all);
    }
    series.push(row);
    prev = w.clans;
  }
  const civs = {};
  for (const id of civIds) {
    const x = standing[id];
    civs[id] = { window: x.slice(100).reduce((p, q) => p + q, 0) / 100, end: x[199], animalShare: series.reduce((p, r) => p + r[id].animalShare, 0) / 200 };
  }
  out.push({ herds, civIds, t, civs, series, digest: s.digest() });
}
writeFileSync(new URL(`watch-${size}-${seed}.json`, import.meta.url), JSON.stringify(out));
const [on, off] = out;
console.log(`## ${size} ${seed}`);
for (const o of out) console.log(o.herds ? 'on ' : 'off', JSON.stringify(o.t));
console.log('| civ | +200 on | +200 off | window on | window off | animal share of food |\n|---|---|---|---|---|---|');
for (const id of on.civIds) console.log(`| ${id} | ${on.civs[id].end.toFixed(3)} | ${off.civs[id].end.toFixed(3)} | ${on.civs[id].window.toFixed(3)} | ${off.civs[id].window.toFixed(3)} | ${on.civs[id].animalShare.toFixed(3)} |`);
console.log('\n| +turn | ' + on.civIds.map((i) => `${i} herding/clans, stock, standing on/off`).join(' | ') + ' |\n|' + '---|'.repeat(4));
for (const k of [1, 5, 10, 20, 30, 50, 100, 150, 200]) console.log(`| ${k} | ` + on.civIds.map((i) => { const r = on.series[k - 1][i]; return `${r.herding}/${r.clans}, ${r.stock.toFixed(1)}, ${r.standing.toFixed(3)}/${off.series[k - 1][i].standing.toFixed(3)}`; }).join(' | ') + ' |');
