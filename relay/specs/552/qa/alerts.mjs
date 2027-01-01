// The alerts of saved games on this build, by kind and whose they are. Usage: node alerts.mjs ENGINE_DIR save.json…
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
const [dir, ...saves] = process.argv.slice(2);
const { initSync, Sim } = await import(pathToFileURL(`${dir}/www/pkg/web.js`).href);
initSync({ module: readFileSync(`${dir}/www/pkg/web_bg.wasm`) });
for (const f of saves) {
  const sim = Sim.load(readFileSync(f, 'utf8'));
  const v = JSON.parse(sim.view());
  const by = {};
  for (const e of JSON.parse(sim.events(0)).filter((e) => e.alert)) {
    const mine = e.civ === v.player ? 'mine' : e.other === v.player ? 'other-is-mine' : `civ ${e.civ}`;
    by[`${e.kind} (${mine})`] = (by[`${e.kind} (${mine})`] ?? 0) + 1;
  }
  console.log(f.split('/').pop(), v.turn, JSON.stringify(by));
}
