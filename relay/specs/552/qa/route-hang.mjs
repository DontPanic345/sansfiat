// The medium 8 route order that never returns in the text view: does the engine take it, and what hangs?
// Usage: node route-hang.mjs ENGINE_DIR save.json   (run under `timeout`)
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
const [dir, save] = process.argv.slice(2);
const { initSync, Sim } = await import(pathToFileURL(`${dir}/www/pkg/web.js`).href);
initSync({ module: readFileSync(`${dir}/www/pkg/web_bg.wasm`) });
const log = (s) => process.stdout.write(`${s} ${Math.round(performance.now())}ms\n`);
const sim = Sim.load(readFileSync(save, 'utf8')); log('loaded');
sim.act(JSON.stringify({ type: 'order', civ: 744, order: { type: 'route', unit: 747, from: 1184, to: 212 } })); log('ordered');
const v = JSON.parse(sim.view()); log('view ' + JSON.stringify(v.units[747].plan?.known && { cost: v.units[747].plan.known.cost, turns: v.units[747].plan.known.turns, tiles: v.units[747].plan.known.path.length }) + ' possible ' + JSON.stringify(v.units[747].plan?.possible?.turns));
sim.act('{"type":"endTurn"}'); log('turn 1');
JSON.parse(sim.view()); log('view 2');
