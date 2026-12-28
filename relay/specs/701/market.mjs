// A loose clan on Gold's land comes to Gold by gifts. Compare the default gift.
import assert from 'node:assert/strict';
import { lead, open } from '../../../engine/www/play.mjs';

for (const generous of [false, true]) {
  const p = await open('');
  try {
    await lead(p, {seed:2, civ:'Gold'});
    const read = () => p.eval(`(() => {
      const v = game.view(), c = game.inspect('#449'), g = v.civs[v.player];
      return {turn:v.turn, gold:g.id, gift:g.gift, given:g.given, land:c.land, clan:c.civ,
        armyHere:Object.values(v.units).some(u => u.kind === 'camp' && u.tile === c.at.tile),
        leaning:c.state.leaning[g.id] ?? 0, cause:c.events.find(e => e.kind === 'clanJoined')?.by};
    })()`);
    if (generous) {
      for (let n = 0; n < 8; n++) await p.button('Gift +1');
      const keep = await p.eval('game.view().civs[game.view().player].keep');
      for (let n = 0; n < Math.ceil(keep); n++) await p.button('Keep −1');
    }
    const rows = [await read()];
    for (let n = 0; n < 2; n++) {
      await p.button('End turn');
      rows.push(await read());
    }
    console.log(JSON.stringify({generous,rows}));
    assert.equal(rows[0].clan, null);
    if (generous) {
      const last = rows.at(-1);
      assert.equal(last.land, last.gold);
      assert.equal(last.clan, last.gold);
      assert.equal(last.armyHere, false);
      assert.equal(last.cause, 'gift');
    }
  } finally { await p.close(); }
}
