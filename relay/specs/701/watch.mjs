// Watch the armies' orders and the events that follow on small 3.
import assert from 'node:assert/strict';
import { open } from '../../../engine/www/play.mjs';

const page = await open('?size=small&seed=3&run=1');
try {
  await page.until("document.body.dataset.phase === 'choose'");
  await page.button('Watch');
  await page.until("document.body.dataset.phase === 'main'");
  const samples = new Map();
  const counts = new Map();
  for (let n = 0; n < 60; n++) {
    await page.button('End turn');
    const rows = await page.eval(`(() => {
      const v = game.view(), rows = [];
      for (const u of Object.values(v.units)) {
        for (const note of JSON.parse(game.notes(u.id))) {
          const what = note.text.match(/to (win|defend) the clans there/);
          if (what && note.turn + 1 === v.turn) rows.push({kind:what[1], turn:v.turn,
            army:u.id, civ:u.civ, tile:u.tile, reason:note.text});
        }
      }
      for (const e of game.feed.items.filter(e => e.turn + 1 === v.turn && (e.kind === 'clanJoined' || e.kind === 'clanFreed'))) {
        const c = game.inspect({id:e.clan});
        rows.push({kind:e.by ?? e.kind, turn:v.turn, clan:e.clan, tile:e.tile,
          civ:c.civ, land:c.land, freed_by:c.freed_by, text:e.text});
      }
      return rows;
    })()`);
    for (const row of rows) {
      counts.set(row.kind, (counts.get(row.kind) ?? 0) + 1);
      if (!samples.has(row.kind)) samples.set(row.kind, row);
    }
  }
  console.log(JSON.stringify({counts:Object.fromEntries(counts), first:[...samples.values()]}, null, 2));
  assert.ok(counts.get('win') && counts.get('army'));
} finally { await page.close(); }
