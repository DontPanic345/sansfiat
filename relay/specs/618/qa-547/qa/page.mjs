// The page without Chrome: loads a save into the wasm Sim under Node, builds the panel's shape for a clan with the page's own
// panels.js, and sets game.inspect (Sim.inspect) beside the CLI's inspect of the same save. The screen itself goes unchecked.
// usage: node relay/specs/547/qa/page.mjs SAVE CLAN [end N]   (run from the repo root)
import { readFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { pathToFileURL } from 'node:url';
const www = `${process.cwd()}/engine/www/`;
const { initSync, Sim, rules, goods } = await import(pathToFileURL(`${www}pkg/web.js`).href);
initSync({ module: readFileSync(`${www}pkg/web_bg.wasm`) });
const { describe } = await import(pathToFileURL(`${www}panels.js`).href);
const [save, clanArg, cmd, n] = process.argv.slice(2);
const clan = Number(clanArg);
const sim = Sim.load(readFileSync(save, 'utf8'));
const show = (label) => {
  const v = JSON.parse(sim.view());
  const ctx = { v, rules: JSON.parse(rules()), goods: JSON.parse(goods()), sim, layout: JSON.parse(sim.layout()) };
  const k = v.clans[clan];
  console.log(`== ${label}: turn ${v.turn}, player ${v.player}`);
  if (!k) { console.log(`clan ${clan} not in the view`); return; }
  console.log('view clan: civ', k.civ, 'freed', JSON.stringify(k.freed), 'home', k.home ?? k.tile);
  const shape = describe(ctx, { kind: 'clan', id: clan });
  for (const x of shape.numbers.slice(0, 1)) console.log(`panel ${x.label}: ${x.value} | tip: ${x.tip}`);
  console.log('panel why:', shape.reasons.slice(0, 3).map((r) => `${r.turn} ${r.text}`).join(' / '));
  const pi = JSON.parse(sim.inspect(`#${clan}`));
  console.log('game.inspect: civ', pi.civ, 'landCiv', pi.landCiv, 'freed', JSON.stringify(pi.freed), 'freshRelease', pi.freshRelease);
  return pi;
};
const pi = show('loaded');
const cli = JSON.parse(execFileSync('engine/target/release/sansfiat', ['inspect', save, `#${clan}`, '--compact'], { encoding: 'utf8' }));
console.log('CLI inspect:  civ', cli.civ, 'landCiv', cli.landCiv, 'freed', JSON.stringify(cli.freed), 'freshRelease', cli.freshRelease);
for (const key of ['civ', 'landCiv', 'freshRelease']) if (pi && JSON.stringify(pi[key]) !== JSON.stringify(cli[key])) console.log(`DISAGREE ${key}: page ${JSON.stringify(pi[key])} cli ${JSON.stringify(cli[key])}`);
if (pi && JSON.stringify(pi.freed) !== JSON.stringify(cli.freed)) console.log('DISAGREE freed');
if (cmd === 'end') for (let i = 0; i < Number(n || 1); i++) { sim.act('{"type":"endTurn"}'); show(`after end ${i + 1}`); }
