// Food each civ has given (`gifted`, a turn on average) over TURNS turns after the pick, all AI. Usage: node gifted.mjs ENGINE_DIR TURNS size:seed …
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
const [dir, turns, ...maps] = process.argv.slice(2);
const { initSync, Sim, sizes } = await import(pathToFileURL(`${dir}/www/pkg/web.js`).href);
initSync({ module: readFileSync(`${dir}/www/pkg/web_bg.wasm`) });
for (const map of maps) {
  const [size, seed] = map.split(':');
  const sim = new Sim(Number(seed), JSON.parse(sizes()).find((s) => s.name === size).radius);
  while (!sim.ended()) sim.act('{"type":"endTurn"}');
  sim.act('{"type":"chooseCiv","civ":null}');
  for (let t = 0; t < Number(turns); t++) sim.act('{"type":"endTurn"}');
  const c = Object.values(JSON.parse(sim.view()).civs);
  console.log(map, c.map((x) => `${x.name} ${(x.gifted / turns).toFixed(2)}`).join(' | '), '· clans', c.map((x) => x.clans).join('/'));
}
