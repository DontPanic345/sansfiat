// Red projects a zone over clan 49 on small 2, then steps onto its home.
import assert from 'node:assert/strict';
import { lead, open, raiseArmy } from '../../../engine/www/play.mjs';

const p = await open('');
try {
  await lead(p, {seed:2, civ:'Red'});
  assert.equal(await raiseArmy(p, {warriors:2}), 2);
  const read = () => p.eval(`(() => {
    const v = game.view(), c = game.inspect('#49');
    const u = Object.values(v.units).find(u => u.civ === v.player && u.kind === 'camp');
    return {turn:v.turn, army:u.id, tile:u.tile, held:u.held, clan:c.civ, home:c.at.tile, me:v.player};
  })()`);
  const start = await read();
  const selectArmy = async () => {
    const u = await read();
    for (let i = 0; i < 8 && (await p.data()).selected !== 'unit:' + u.army; i++) await p.click(u.tile);
    assert.equal((await p.data()).selected, 'unit:' + u.army);
  };
  await selectArmy();
  await p.button('Move to…');
  await p.click(98);
  for (let i = 0; i < 5 && (await read()).tile !== 98; i++) await p.button('End turn');
  await selectArmy();
  await p.key('p');
  await p.click(start.home);
  await p.key('Escape');
  await p.button('End turn');
  const zoned = await read();
  assert.equal(zoned.tile, 98);
  assert.ok(zoned.held.includes(zoned.home));
  assert.equal(zoned.clan, null);
  await selectArmy();
  await p.button('Move to…');
  await p.click(start.home);
  await p.button('End turn');
  const occupied = await read();
  assert.equal(occupied.tile, occupied.home);
  assert.equal(occupied.clan, occupied.me);
  console.log(JSON.stringify([start,zoned,occupied]));
} finally { await p.close(); }
