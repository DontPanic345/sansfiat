// QA #547: the page's engine (wasm Sim under Node; Chrome is not available, so the screen is unchecked).
// Loads a CLI save into the page's Sim and prints its turn, digest, and the inspect door for given ids.
// Usage: node page.mjs SAVE '#ID' ...
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
const pkg = '/home/user/blind/b547/engine/www/pkg';
const { initSync, Sim } = await import(pathToFileURL(`${pkg}/web.js`).href);
initSync({ module: readFileSync(`${pkg}/web_bg.wasm`) });
const sim = Sim.load(readFileSync(process.argv[2], 'utf8'));
const v = JSON.parse(sim.view());
console.log(JSON.stringify({ turn: v.turn, digest: sim.digest(), player: v.player, over: v.over }));
for (const id of process.argv.slice(3)) {
  const i = JSON.parse(sim.inspect(id));
  const row = v.clans[id.replace('#', '')];
  console.log(id, JSON.stringify({ inspect: { civ: i.civ, freed: i.freed, freshRelease: i.freshRelease, landCiv: i.landCiv, landMatches: i.landMatches, stateCiv: i.state?.civ }, viewRow: row ? { civ: row.civ ?? null, freed: row.freed ?? null, land: row.land, home: row.home } : null }));
}
