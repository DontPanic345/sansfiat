// Win a clan on arrival, free a rival's clan for one turn, and check who can win a home.
//   node www/play/won.mjs
import assert from 'node:assert/strict';
import { open } from '../play.mjs';
import { grid, stage, WON } from '../play-stage.mjs';

const page = await open('');
const view = () => page.eval('game.view()');
const at = (q, r) => page.eval(`game.map.at(${q}, ${r})`);
const inspect = (id) => page.eval(`game.inspect('#${id}')`);
const end = () => page.button('End turn');
const feedHas = (kind, words, selector = '#feed') => page.eval(
  `[...document.querySelectorAll('${selector} li[data-kind="${kind}"] .text')].some((e) => e.textContent.includes(${JSON.stringify(words)}))`,
);
const clanAt = async (home) => Object.values((await view()).clans).find((k) => k.home === home);
const allegiance = async (k) => {
  assert.equal(await page.select(k.home, 'clan'), `clan:${k.id}`);
  const row = (await page.panel()).numbers.find((n) => n.label === 'Civ');
  assert.match(row.tip, /An army alone on a clan’s home at the end of a turn/);
  return row.value;
};
const move = async (army, home) => {
  assert.equal(await page.select((await inspect(army)).state.home, 'unit'), `unit:${army}`);
  await page.button('Move to…');
  assert.equal((await page.data()).armed, 'move');
  await page.click(home);
};
const march = async (army, home) => {
  await move(army, home);
  for (let left = 4; left > 0; left--) {
    await end();
    if ((await inspect(army)).state.home === home) return (await view()).turn - 1;
  }
  assert.fail(`army ${army} did not reach tile ${home}`);
};
const pale = async (k) => {
  const cloth = await page.eval(`(() => {
    const m = game.map;
    m.centreOn(${k.home}, { minK: 30, smooth: false });
    m.drawNow();
    return m.clanProbe().find((p) => p.clan === ${k.id});
  })()`);
  assert.ok(cloth?.tinted > 0, 'the clan has cloth on screen');
  assert.equal(cloth.nearest, 'none', 'a freed clan draws pale cloth');
};

try {
  await stage(page, WON);
  const first = await view();
  const red = first.player;
  const army = Object.values(first.units).find((u) => u.civ === red && u.kind === 'camp').id;
  const u = await clanAt(await at(-2, 0));
  const v = await clanAt(await at(-1, 0));
  assert.equal(await allegiance(u), 'Unaligned');
  assert.equal(await allegiance(v), "Blue's since founding");
  assert.match(first.civs[red].reach_line, new RegExp(`army ${army} to \\(-2, 0\\): wins clan ${u.id}, 6.0 people`));

  const won = await march(army, u.home);
  assert.equal((await inspect(u.id)).civ, red);
  assert.equal(await allegiance(u), `Yours: won by your army on turn ${won}`);
  assert.ok(await feedHas('clanJoined', `Clan ${u.id} joins Red: won by Red's army standing on its home`));
  console.log(`ok      clan ${u.id} joins Red on arrival, turn ${won}, in inspect, panel and feed`);

  const freed = await march(army, v.home);
  const reading = await inspect(v.id);
  assert.equal(reading.civ, null);
  assert.equal(reading.freed, red);
  assert.equal((await view()).clans[v.id].freed_turn, freed);
  assert.equal(await allegiance(v), 'Freed by you: one more turn with an army on its home makes it yours');
  assert.ok(await feedHas('clanFreed', `Clan ${v.id} is freed from Blue by Red's army: one more turn makes it Red's`));
  await pale(v);
  console.log(`ok      clan ${v.id} is freed by Red on turn ${freed} in inspect, panel and feed, with pale cloth`);

  await end();
  assert.equal((await inspect(v.id)).civ, red);
  assert.equal((await inspect(v.id)).freed, null);
  assert.equal(await allegiance(v), `Yours: won by your army on turn ${freed + 1}`);
  assert.equal((await inspect(u.id)).civ, red);
  console.log(`ok      clan ${v.id} joins Red on turn ${freed + 1}; clan ${u.id} stays Red's`);

  const lost = structuredClone(WON);
  const sea = new Set(['0,0', '0,-1', '-1,-1', '-2,0', '-2,1', '-1,1']);
  lost.map = grid(8, (q, r) => Math.max(Math.abs(q), Math.abs(r), Math.abs(q + r)) === 8 || sea.has(`${q},${r}`) ? '~' : '.');
  lost.clans = lost.clans.filter((k) => !['U', 'W', 'X'].includes(k.home.mark));
  lost.food = lost.food.filter((f) => !['U', 'W', 'X'].includes(f.at.mark));
  lost.armies[1].at.mark = 'V';
  lost.clans[0].civ = 0;
  lost.clans[0].market = 0;
  await stage(page, lost);
  const victim = await clanAt(v.home);
  await end();
  assert.ok(await feedHas('clanFreed', `Clan ${victim.id} is freed from Red by Blue's army`, '#alerts'));
  assert.equal(await allegiance(victim), "Freed by Blue: one more turn with an army on its home makes it Blue's");
  console.log(`ok      clan ${victim.id} freed from Red raises an alert and the panel names Blue`);

  const shared = structuredClone(WON);
  const aroundX = new Set(['1,0', '1,-1', '0,-1', '-1,0', '-1,1', '0,1']);
  shared.map = grid(8, (q, r) => Math.max(Math.abs(q), Math.abs(r), Math.abs(q + r)) === 8 || aroundX.has(`${q},${r}`) ? '~' : '.');
  shared.clans = shared.clans.filter((k) => ['S', 'X'].includes(k.home.mark));
  shared.food = shared.food.filter((f) => ['A', 'B', 'S', 'X'].includes(f.at.mark));
  shared.armies[0].at.mark = 'X';
  shared.armies[1].at.mark = 'X';
  await stage(page, shared);
  const x = await clanAt(await at(0, 0));
  const s = await clanAt(await at(-4, 3));
  const sharedRed = (await view()).player;
  const sharedBlue = Object.keys((await view()).civs).map(Number).find((c) => c !== sharedRed);
  await end();
  const units = Object.values((await view()).units);
  assert.deepEqual(units.filter((u) => u.kind === 'camp' && u.tile === x.home).map((u) => u.civ).sort(), [sharedRed, sharedBlue].sort());
  assert.ok(units.some((u) => u.kind === 'scout' && u.civ === sharedRed && u.tile === s.home));
  assert.equal((await inspect(x.id)).civ, null);
  assert.equal((await inspect(s.id)).civ, null);
  console.log(`ok      clans ${x.id} and ${s.id} stay unaligned under two armies and a scout, respectively`);

  const stack = structuredClone(WON);
  stack.armies[0].at.mark = 'V';
  stack.clans.push({ home: { mark: 'V' }, tiles: [], people: 4 });
  await stage(page, stack);
  const before = await view();
  const onV = Object.values(before.clans).filter((k) => k.home === v.home);
  const w = await clanAt(await at(-1, 1));
  const holder = Object.values(before.units).find((u) => u.kind === 'camp' && u.civ === before.player);
  assert.equal(await page.select(v.home, 'unit'), `unit:${holder.id}`);
  await page.key('p');
  assert.equal((await page.data()).painting, 'paint');
  await page.click(w.home);
  await page.key('Escape');
  await end();
  assert.ok(Object.values((await view()).units).some((u) => u.kind === 'camp' && u.id === holder.id && u.held.includes(w.home)));
  for (const k of onV) {
    const after = await inspect(k.id);
    assert.equal(after.civ, k.civ == null ? red : null);
    assert.equal(after.freed, k.civ == null ? null : red);
  }
  assert.equal((await inspect(w.id)).civ, null);
  console.log(`ok      both clans on the army's tile change; clan ${w.id} under its zone stays unaligned`);

  assert.deepEqual(page.errors(), []);
} finally {
  await page.close();
}
