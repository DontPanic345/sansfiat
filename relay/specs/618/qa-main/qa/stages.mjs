// QA #547: plays the two stage tests of the piece through the wasm door (core's verdict) and prints each hold.
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
const pkg = process.argv[2];
const m = await import(pathToFileURL(`${pkg}/web.js`).href);
m.initSync({ module: readFileSync(`${pkg}/web_bg.wasm`) });
for (const t of JSON.parse(m.Sim.tests()).filter((t) => ['army-wins-a-clan', 'nobody-wins-a-shared-home'].includes(t.name))) {
  const s0 = m.Sim.stage_test(t.json);
  let s = JSON.parse(s0.test_state());
  while (!s.done) s = JSON.parse(s0.test_step());
  console.log(t.name, 'passed', s.passed);
  for (const h of s.holds) console.log('  ', h.state, h.turn ?? '', h.words);
}
