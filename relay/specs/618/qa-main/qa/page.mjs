// QA #547: the page's engine under Node (Chrome is not installed here, so the screen went unchecked).
// Loads a save, builds the panel's context as the page does and prints the clan panel's shape, the civ
// panel's Reach line and game.inspect for a clan. Usage: node page.mjs PKG SAVE CLAN
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
const [pkg, save, clan] = process.argv.slice(2);
const m = await import(pathToFileURL(`${pkg}/web.js`).href);
m.initSync({ module: readFileSync(`${pkg}/web_bg.wasm`) });
const P = await import(pathToFileURL(`${pkg}/../panels.js`).href);
const sim = m.Sim.load(readFileSync(save, 'utf8'));
const ctx = { sim, v: JSON.parse(sim.view()), layout: JSON.parse(sim.layout()), rules: JSON.parse(m.rules()), goods: JSON.parse(m.goods()), terrain: JSON.parse(m.terrain()) };
const shape = P.describe(ctx, { kind: 'clan', id: Number(clan) });
console.log('turn', ctx.v.turn, 'player', ctx.v.player);
console.log('clan panel:', JSON.stringify({ title: shape?.title, now: shape?.now, numbers: shape?.numbers?.slice(0, 2) }, null, 1));
const civ = ctx.v.civs[ctx.v.player];
console.log('reach line:', civ?.reach_line);
const ins = JSON.parse(sim.inspect(`#${clan}`));
console.log('inspect:', JSON.stringify({ civ: ins.civ, civName: ins.civName, freed: ins.freed ?? ins.state?.freed, freshRelease: ins.freshRelease, landCiv: ins.landCiv, landMatches: ins.landMatches }));
console.log('standing:', JSON.stringify(Object.fromEntries(Object.values(ctx.v.civs).map((c) => [c.name, +c.standing.toFixed(4)]))));
