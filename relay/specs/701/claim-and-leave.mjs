// Red on small 2 paints a home, raises one warrior, wins another home and marches away.
import assert from 'node:assert/strict';
import { lead, open, raiseArmy } from '../../../engine/www/play.mjs';

const p = await open('');
try {
  await lead(p, {seed:2, civ:'Red'});
  const read = () => p.eval(`(() => {
    const v = game.view(), me = v.civs[v.player], a = game.inspect('#429'), b = game.inspect('#49');
    return { turn:v.turn, me:me.id, standing:me.standing, claimed:me.claim.includes(a.at.tile),
      paintedClan:a.civ, target:b.civ, army:v.units[459]?.tile ?? null };
  })()`);
  const rows = [await read()];
  await p.key('p');
  await p.click(307);
  await p.key('Escape');
  rows.push(await read());
  assert.equal(rows[0].claimed, false);
  assert.equal(rows[1].claimed, true);
  assert.equal(rows[1].paintedClan, null);
  assert.equal(rows[1].standing, rows[0].standing);
  await raiseArmy(p, {warriors:1});
  rows.push(await read());
  assert.ok(Math.abs(rows[2].standing - rows[1].standing) < 1e-12);
  const march = async tile => {
    const here = (await read()).army;
    for (let n = 0; n < 8 && (await p.data()).selected !== 'unit:459'; n++) await p.click(here);
    assert.equal((await p.data()).selected, 'unit:459');
    await p.button('Move to…');
    await p.click(tile);
  };
  await march(97);
  for (let n = 0; n < 3; n++) {
    await p.button('End turn');
    rows.push(await read());
  }
  assert.equal(rows.at(-1).army, 97);
  assert.equal(rows.at(-1).target, rows[0].me);
  await march(98);
  await p.button('End turn');
  rows.push(await read());
  assert.equal(rows.at(-1).army, 98);
  assert.equal(rows.at(-1).target, rows[0].me);
  console.log(JSON.stringify(rows));
} finally { await p.close(); }
