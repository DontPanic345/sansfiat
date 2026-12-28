// Read every existing clan's home at the end of each watched turn on two small retro maps.
import assert from 'node:assert/strict';
import { open } from '../../../engine/www/play.mjs';

async function sample(seed, turns) {
  const p = await open(`?size=small&seed=${seed}&run=1`);
  try {
    await p.until("document.body.dataset.phase === 'choose'");
    await p.button('Watch');
    const examples = {};
    const counts = {};
    for (let i = 0; i < turns; i++) {
      const before = await p.eval('Object.fromEntries(Object.values(game.view().clans).map(k => [k.id,k.civ ?? null]))');
      await p.button('End turn');
      const readings = await p.eval(`(() => {
        const v = game.view(), out = [], before = ${JSON.stringify(before)};
        const units = Object.values(v.units), clans = Object.values(v.clans);
        const feed = game.feed.items.filter(e => e.turn + 1 === v.turn);
        for (const k of clans) {
          const here = units.filter(u => u.tile === k.home);
          const armies = here.filter(u => u.kind === 'camp'), sides = new Set(armies.map(a => a.civ));
          const old = before[k.id];
          if (old === undefined) continue;
          const events = feed.filter(e => e.clan === k.id);
          const occupation = events.filter(e => e.by === 'army' || e.kind === 'clanFreed');
          let kind;
          if (sides.size > 1) kind = 'contested';
          else if (sides.size === 0 && here.some(u => u.kind === 'scout')) kind = 'scoutOnly';
          else if (sides.size === 0 && units.some(u => u.kind === 'camp' && u.held.includes(k.home))) kind = 'zoneOnly';
          else if (sides.size === 1 && clans.filter(c => c.home === k.home).length > 1) kind = 'sharedHome';
          if (!kind) continue;
          out.push({kind, turn:v.turn, clan:k.id, home:k.home, old, civ:k.civ ?? null,
            armies:armies.map(a => a.civ), occupation:occupation.map(e => e.text)});
        }
        return out;
      })()`);
      for (const row of readings) {
        counts[row.kind] = (counts[row.kind] ?? 0) + 1;
        examples[row.kind] ??= row;
        if (row.kind !== 'sharedHome') assert.deepEqual(row.occupation, []);
        else if (row.occupation.length) examples.sharedHome = row;
      }
    }
    console.log(JSON.stringify({seed, turns, counts, examples}));
    return counts;
  } finally { await p.close(); }
}

const two = await sample(2, 20);
const three = await sample(3, 10);
assert.ok(two.scoutOnly && two.sharedHome && three.contested);
