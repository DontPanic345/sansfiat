// A march wins an unaligned clan and frees a rival's clan for one turn.
// The panel, feed, map cloth and inspect all show the same alignment.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { open } from '../play.mjs';
import { grid, marks, stage } from '../play-stage.mjs';

function fixture(name) {
  const { orders, holds, ...spec } = JSON.parse(readFileSync(new URL(`../../core/stage/${name}.json`, import.meta.url)));
  return spec;
}

const page = await open('');
try {
  const view = () => page.eval('game.view()');
  const at = (q, r) => page.eval(`game.map.at(${q}, ${r})`);
  const inspect = (id) => page.eval(`game.inspect('#${id}')`);
  const panel = () => page.eval("document.querySelector('#detail').textContent");
  const feed = (kind, list = 'feed') => page.eval(
    `[...document.querySelectorAll('#${list} [data-kind="${kind}"] .text')].map((e) => e.textContent).join('\\n')`,
  );
  const end = () => page.press('#end');
  const select = async (tile, key) => {
    for (let click = 0; click < 10; click++) {
      if ((await page.data()).selected === key) return;
      await page.click(tile);
    }
    assert.equal((await page.data()).selected, key);
  };
  const move = async (army, home) => {
    await select((await view()).units[army].tile, `unit:${army}`);
    await page.press('#detail [data-action="move-to"]');
    await page.click(home);
    assert.equal((await view()).units[army].dest, home, 'Move to… sets the destination');
  };
  const cloth = async (id, nearest) => {
    const probe = await page.eval(`(() => { game.map.drawNow(); return game.map.clanProbe().find((p) => p.clan === ${id}); })()`);
    assert.ok(probe?.tinted > 0, 'the clan has coloured cloth pixels');
    assert.equal(probe.nearest, nearest, 'the cloth colour matches the alignment');
  };

  const march = fixture('army-wins-a-clan');
  march.clans.push({ home: { mark: 'x' }, tiles: [], people: 4, civ: 1 });
  march.marks = marks(6, { A: [-4, 0], B: [4, 0], r: [-3, -1], x: [-2, 0], y: [-1, 0], b: [-4, 1], z: [-4, 2] });
  march.scouts = [{ civ: 0, at: { mark: 'z' }, pack: 20 }];
  await stage(page, march);
  const start = await view();
  const red = start.player;
  const blue = Object.values(start.civs).find((c) => c.name === 'Blue').id;
  const army = Object.values(start.units).find((u) => u.kind === 'camp' && u.civ === red).id;
  const x = await at(-2, 0);
  const y = await at(-1, 0);
  const loose = Object.values(start.clans).find((k) => k.home === x && k.civ == null).id;
  const shared = Object.values(start.clans).find((k) => k.home === x && k.civ === blue).id;
  const rival = Object.values(start.clans).find((k) => k.home === y && k.civ === blue).id;

  assert.match(start.civs[red].reach_line, new RegExp(`army ${army} to .*wins clan ${loose}`));
  await move(army, x);
  for (let n = 0; n < 4 && (await view()).units[army].tile !== x; n++) await end();
  assert.equal((await view()).units[army].tile, x, 'the army reaches the first home');
  assert.equal((await inspect(loose)).civ, red);
  assert.equal((await inspect(shared)).civ, null);
  assert.equal((await inspect(shared)).freed, red);
  assert.equal((await inspect(rival)).civ, blue, 'a clan off the army’s tile keeps its civ');
  await select(x, `clan:${loose}`);
  assert.match(await panel(), /Yours: won by your army on turn \d+/);
  assert.match(await feed('clanJoined'), new RegExp(`Clan ${loose} joins Red: won by Red's army standing on its home`));
  await cloth(loose, red);
  console.log('won: Red wins the unaligned clan and frees Blue’s clan on the shared home');

  await move(army, y);
  await end();
  assert.equal((await view()).units[army].tile, y);
  const freed = await inspect(rival);
  assert.equal(freed.civ, null);
  assert.equal(freed.freed, red);
  const row = (await view()).clans[rival];
  assert.equal(row.freed_turn, (await view()).turn - 1);
  assert.equal(row.joined_by, null);
  await select(y, `clan:${rival}`);
  assert.match(await panel(), /Freed by you: one more turn with an army on its home makes it yours/);
  assert.match(await feed('clanFreed'), new RegExp(`Clan ${rival} is freed from Blue by Red's army: one more turn makes it Red's`));
  await cloth(rival, 'none');
  await end();
  assert.equal((await inspect(rival)).civ, red);
  assert.equal((await inspect(rival)).freed, null);
  assert.equal((await view()).clans[rival].joined_by, 'army');
  assert.match(await panel(), /Yours: won by your army on turn \d+/);
  console.log('won: the Blue clan draws pale for one turn, then joins Red');

  await stage(page, { ...march, armies: [{ ...march.armies[0], at: { mark: 'x' } }] });
  await select(x, `unit:${army}`);
  await page.press('#detail [data-action="paint-p"]');
  await page.click(y);
  await page.key('Escape');
  assert.ok((await view()).units[army].territory.includes(y), 'the zone covers the rival home');
  await end();
  assert.equal((await view()).units[army].tile, x);
  assert.equal((await inspect(rival)).civ, blue, 'the zone does not free the clan');
  console.log('won: a clan covered only by the army’s zone keeps Blue');

  // Blue watches the loss from across a channel its army cannot cross in time.
  const lossHome = y;
  await stage(page, {
    ...march,
    lead: 1,
    map: grid(6, (q, r) => Math.max(Math.abs(q), Math.abs(r), Math.abs(q + r)) === 6 || q === 2 ? '~' : '.'),
    clans: [march.clans[1]],
    armies: [{ ...march.armies[0], at: { mark: 'y' } }, { civ: 1, at: { mark: 'B' }, people: 12 }],
  });
  await end();
  const loss = Object.values((await view()).clans).find((k) => k.home === lossHome && k.freed === red);
  assert.ok(loss, 'Red frees a Blue clan while Blue is led');
  assert.match(await feed('clanFreed', 'alerts'), new RegExp(`Clan ${loss.id} is freed from Blue by Red's army`));
  await select(lossHome, `clan:${loss.id}`);
  assert.match(await panel(), /Freed by Red: one more turn with an army on its home makes it Red's/);
  console.log('won: Blue sees the loss in its alerts');

  const sharedHome = fixture('nobody-wins-a-shared-home');
  sharedHome.armies[1].pack = 0;
  await stage(page, sharedHome);
  const contested = await at(0, 0);
  const scoutHome = await at(-4, 1);
  const neutral = Object.values((await view()).clans).filter((k) => [contested, scoutHome].includes(k.home));
  assert.equal(neutral.length, 2);
  await end();
  const units = Object.values((await view()).units);
  assert.equal(new Set(units.filter((u) => u.tile === contested && u.kind === 'camp').map((u) => u.civ)).size, 2);
  assert.ok(units.some((u) => u.tile === scoutHome && u.kind === 'scout' && u.civ === red));
  for (const k of neutral) {
    const state = await inspect(k.id);
    assert.equal(state.civ, null);
    assert.equal(state.freed, null);
  }
  console.log('won: the contested home and the scout’s home stay unaligned');
  assert.deepEqual(page.errors(), []);
} finally {
  await page.close();
}
