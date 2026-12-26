// Reproduce the historical Reach opening through the page.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { open, lead } from '../../../engine/www/play.mjs';

const page = await open('');
const inspect = (id) => page.eval(`game.inspect('#${id}')`);
const read = async (label) => {
  const view = await page.eval('game.view()');
  console.log(JSON.stringify({label, turn:view.turn, standing:Object.values(view.civs).map(c=>[c.id,c.standing]),
    capital:await page.eval('game.inspect(166)'), clan:await inspect(429),
    armies:Object.values(view.units).filter(u=>u.civ===453 && u.kind==='camp')}));
};
try {
  await lead(page, {seed:2, civ:'Red'});
  await read('pick');
  await page.button('Red');
  await page.stepper('Raise…', {n:1, option:'warriors', go:true});
  await page.button('Red');
  await page.key('p');
  await page.click(307);
  await page.key('Escape');
  await read('orders');
  await page.button('End turn');
  await read('end');
  const save = await page.eval('game.save()');
  console.log('opening',JSON.stringify(save.log.slice(-4)));
  assert.equal(save.log.at(-3).order.type,'raise');
  assert.equal(save.log.at(-2).order.type,'claim');
  assert.equal(save.log.at(-1).type,'endTurn');
  writeFileSync(fileURLToPath(new URL('field/reach-opening.json',import.meta.url)),JSON.stringify(save)+'\n');
  console.log('digest',await page.eval('game.digest()'));
  assert.deepEqual(page.errors(),[]);
} finally {
  await page.close();
}
