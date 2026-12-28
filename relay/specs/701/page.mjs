// Play the same opening twice. Only the march order differs.
import assert from 'node:assert/strict';
import { lead, open, raiseArmy } from '../../../engine/www/play.mjs';

for (const march of [false, true]) {
  const page = await open('');
  try {
    await lead(page, { seed: 3, civ: 'Gold' });
    assert.equal(await raiseArmy(page, { warriors: 2 }), 2);
    const read = () => page.eval(`(() => {
        const v = game.view(), c = game.inspect('#54'), u = v.units[180];
        const pop = xs => xs.reduce((s, x) => s + x.people, 0);
        const people = [...Object.values(v.clans), ...Object.values(v.units)];
        return {turn:v.turn, civ:c.civ, freed_by:c.freed_by, army:u?.tile, home:c.at.tile,
          standing:v.civs[v.player].standing, counted:pop(people.filter(p=>p.civ===v.player))/pop(people)};
    })()`);
    const me = await page.eval('game.view().player');
    const start = await read();
    if (march) {
      for (let n = 0; n < 8 && (await page.data()).selected !== 'unit:180'; n++) await page.click(start.army);
      assert.equal((await page.data()).selected, 'unit:180');
      await page.button('Move to…');
      await page.click(start.home);
    }
    const rows = [];
    for (let n = 0; n < 5; n++) {
      const row = await read();
      assert.ok(Math.abs(row.counted - row.standing) < 1e-12);
      if (row.freed_by != null) {
        await page.select(row.home, 'clan');
        row.panel = (await page.panel()).numbers.find(r => r.label === 'Civ').value;
        assert.match(row.panel, /one more turn/);
      }
      rows.push(row);
      if (n < 4) await page.button('End turn');
    }
    console.log(JSON.stringify({march, rows}));
    if (march) {
      assert.equal(rows[2].freed_by, me);
      assert.equal(rows[2].civ, null);
      assert.equal(rows[3].civ, me);
      assert.equal(rows[4].freed_by, start.civ);
    } else assert.ok(rows.every(r => r.civ === start.civ));
  } finally { await page.close(); }
}
