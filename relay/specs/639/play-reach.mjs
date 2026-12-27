// The Reach policy's first two orders through the page, from the ordinary small 2 pick.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import { open } from '../../../engine/www/play.mjs';

const page = await open('?size=small&seed=2&run=1');
const read = id => page.eval(`game.inspect('#${id}')`);
const snapshot = async () => {
  const v = await page.eval('game.view()');
  return { turn: v.turn, capital: await read(453), clan: await read(429),
    armies: Object.values(v.units).filter(u => u.civ === 453 && u.kind === 'camp'),
    standing: Object.values(v.civs).map(c => [c.id, c.standing]),
    digest: await page.eval('game.digest()') };
};
try {
  await page.until("document.body.dataset.phase === 'choose'");
  await page.button('Lead Red');
  await page.until("document.body.dataset.phase === 'main'");
  const before = await snapshot();
  await page.eval("document.querySelector('button.chip[data-civ=\"453\"]').click()");
  assert.ok((await page.stepper('Raise…', {n:1, option:'warriors', go:true})).go);
  await page.key('p');
  await page.click(307);
  await page.key('Escape');
  const ordered = await snapshot();
  assert.ok(ordered.capital.state.claim.includes(307));
  assert.equal(ordered.clan.civ, null);
  await page.button('End turn');
  await page.until('game.view().turn === 282');
  const after = await snapshot();
  const save = await page.eval('game.save()');
  writeFileSync(process.argv[2] ?? '/tmp/reach-page.json', JSON.stringify(save));
  console.log(JSON.stringify({ before, ordered, after, orders: save.log.slice(-3) }, null, 2));
} finally {
  await page.close();
}
