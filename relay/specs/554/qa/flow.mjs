// #554 QA: small 9, all AI, +35: clan 417's route, its marks at two clock samples, with Flow of trade on and off.
// Build the page (engine/build-web.sh), then: node relay/specs/554/qa/flow.mjs
import { fileURLToPath } from 'node:url';
import { open } from '../../../../engine/www/play.mjs';

const out = (n) => fileURLToPath(new URL(n, import.meta.url));
const page = await open('?size=small&seed=9&run=1');
await page.until("document.body.dataset.phase === 'choose'");
await page.button('Watch');
await page.until("document.body.dataset.phase === 'main'");
await page.until('!game.map.anim');
for (let n = 0; n < 35; n++) {
  const t = await page.eval('game.view().turn');
  await page.key('Space');
  await page.until(`game.view().turn > ${t}`);
}
const v = await page.eval("game.inspect('#417')");
const t = v.state.trading;
const ends = [await page.eval(`game.inspect('#${t.home}')`), await page.eval(`game.inspect('#${t.market}')`)];
console.log('turn', await page.eval('game.view().turn'), 'path', JSON.stringify(t.path), 'markets on tiles', ends.map((m) => m.at.tile));
await page.eval(`game.map.centreOn(${t.path[4]}, { minK: 30, smooth: false })`);
for (let n = 0; n < 16 && (await page.data()).selected !== 'clan:417'; n++) await page.click(v.at.tile);
console.log('selected', (await page.data()).selected);
for (const clock of [1000, 1400]) {
  const d = await page.eval(`(() => { game.map.flowClock = ${clock}; game.map.drawNow(); return JSON.parse(JSON.stringify(game.map.flowDrawn)); })()`);
  console.log('clock', clock, JSON.stringify(d).slice(0, 900));
  await page.shot(out(`flow-${clock}.png`), 1);
}
await page.close?.();
process.exit(0);
