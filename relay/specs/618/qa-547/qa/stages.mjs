// Runs the piece's two stage tests through the wasm door (Sim.stage_test), core's verdict, and prints each hold's state.
// usage: node relay/specs/547/qa/stages.mjs   (from the repo root)
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
const www = `${process.cwd()}/engine/www/`;
const { initSync, Sim } = await import(pathToFileURL(`${www}pkg/web.js`).href);
initSync({ module: readFileSync(`${www}pkg/web_bg.wasm`) });
for (const t of JSON.parse(Sim.tests()).filter((t) => ['army-wins-a-clan', 'nobody-wins-a-shared-home'].includes(t.name))) {
  const g = Sim.stage_test(t.json);
  let s = JSON.parse(g.test_state());
  while (!s.done) s = JSON.parse(g.test_step());
  console.log(`${t.name}: passed ${s.passed}`);
  for (const h of s.holds) console.log(`  ${h.state} t${h.turn ?? ''}: ${h.words}`);
}
