// QA #547: the two stage tests through the page's stage door (wasm, core's verdict), as the Tests screen plays them.
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
const pkg = '/home/user/blind/b547/engine/www/pkg';
const { initSync, Sim } = await import(pathToFileURL(`${pkg}/web.js`).href);
initSync({ module: readFileSync(`${pkg}/web_bg.wasm`) });
const tests = JSON.parse(Sim.tests());
for (const t of tests.filter((t) => /army-wins-a-clan|nobody-wins/.test(t.name))) {
  const sim = Sim.stage_test(t.json);
  let s = JSON.parse(sim.test_state());
  for (let k = 0; k < 50 && !s.done; k++) s = JSON.parse(sim.test_step());
  console.log(t.name, '|', t.claim);
  console.log('  done', s.done, 'passed', s.passed, 'turn', s.turn, '/', s.turns);
  for (const h of s.holds) console.log('   ', h.state, '-', h.words, h.why ? '(' + h.why + ')' : '');
}
