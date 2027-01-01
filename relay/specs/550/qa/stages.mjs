// The two herd stage tests as the page's wasm runs them. Usage: node relay/specs/550/qa/stages.mjs
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
const root = fileURLToPath(new URL('../../../../engine/', import.meta.url));
const { initSync, Sim } = await import(`file://${root}www/pkg/web.js`);
initSync({ module: readFileSync(`${root}www/pkg/web_bg.wasm`) });
for (const name of ['herd-grows-to-its-grass', 'herder-holds-wide-land']) {
  const s = Sim.stage_test(readFileSync(`${root}core/stage/${name}.json`, 'utf8'));
  let state;
  for (let i = 0; i < 100; i++) {
    state = JSON.parse(s.test_step());
    if (state.done) break;
  }
  console.log(name, JSON.stringify(state).slice(0, 900));
}
