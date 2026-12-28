// Red projects a zone over clan 20 on small 2, then steps onto its home.
import assert from 'node:assert/strict';
import { lead, open, raiseArmy } from '../../../engine/www/play.mjs';

const p = await open('');
try {
  await lead(p, {seed:2, civ:'Red'});
  assert.equal(await raiseArmy(p, {warriors:2}), 2);
  const read = () => p.eval(`(() => {
    const v = game.view(), c = game.inspect('#20');
    const u = Object.values(v.units).find(u => u.civ === v.player && u.kind === 'camp');
    return {turn:v.turn, army:u.id, tile:u.tile, held:u.held, zone:u.territory, people:u.people, clan:c.civ, home:c.at.tile, me:v.player};
  })()`);
  const start = await read();
  const selectArmy = async () => {
    const u = await read();
    for (let i = 0; i < 8 && (await p.data()).selected !== 'unit:' + u.army; i++) await p.click(u.tile);
    assert.equal((await p.data()).selected, 'unit:' + u.army);
  };
  await selectArmy();
  await p.button('Move to…');
  await p.click(97);
  for (let i = 0; i < 5 && (await read()).tile !== 97; i++) await p.button('End turn');
  await selectArmy();
  await p.button('Paint (P)');
  await p.click(start.home);
  const painted = await read();
  assert.ok(painted.zone.includes(painted.home), JSON.stringify(painted));
  await p.key('Escape');
  await p.button('End turn');
  const zoned = await read();
  assert.equal(zoned.tile, 97);
  assert.ok(zoned.held.includes(zoned.home), JSON.stringify(zoned));
  assert.equal(zoned.clan, null);
  await selectArmy();
  await p.button('Move to…');
  await p.click(start.home);
  await p.button('End turn');
  const occupied = await read();
  assert.equal(occupied.tile, occupied.home);
  assert.equal(occupied.clan, occupied.me);
  console.log(JSON.stringify([start,painted,zoned,occupied]));
} finally { await p.close(); }
