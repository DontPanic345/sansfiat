// D5 check: recompute each civ's Standing from the view (aligned clans' people + its units' people, over all clans' and units'
// people) and set it beside the engine's; also lists unaligned clans whose home is on a civ's land, which must not count.
// usage: node relay/specs/547/qa/standing.mjs SAVE [SAVE...]
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
const www = `${process.cwd()}/engine/www/`;
const { initSync, Sim } = await import(pathToFileURL(`${www}pkg/web.js`).href);
initSync({ module: readFileSync(`${www}pkg/web_bg.wasm`) });
for (const save of process.argv.slice(2)) {
  const sim = Sim.load(readFileSync(save, 'utf8'));
  const v = JSON.parse(sim.view());
  const clans = Object.values(v.clans), units = Object.values(v.units);
  const all = clans.reduce((a, k) => a + k.people, 0) + units.reduce((a, u) => a + u.people, 0);
  const tileCiv = (i) => sim.tile_civ(i);
  for (const c of Object.values(v.civs)) {
    const kc = clans.filter((k) => k.civ === c.id), uc = units.filter((u) => u.civ === c.id);
    const mine = kc.reduce((a, k) => a + k.people, 0) + uc.reduce((a, u) => a + u.people, 0);
    const onLand = clans.filter((k) => k.civ == null && tileCiv(k.home) === c.id);
    const landPeople = onLand.reduce((a, k) => a + k.people, 0);
    console.log(`${save} t${v.turn} ${c.name}: engine ${(100 * c.standing).toFixed(3)}%, recomputed ${(100 * mine / all).toFixed(3)}%, ` +
      `with land ${(100 * (mine + landPeople) / all).toFixed(3)}%; unaligned clans on its land ${onLand.length} (${landPeople.toFixed(1)} people)`);
  }
}
