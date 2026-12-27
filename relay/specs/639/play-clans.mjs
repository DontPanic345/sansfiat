// Build-2 proof on the normal page and the two listed Tests cases.
// node relay/specs/639/play-clans.mjs [directory for saves and shots]
import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, readdirSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { tmpdir } from 'node:os';
import { open } from '../../../engine/www/play.mjs';
import { marks, plains, stage } from '../../../engine/www/play-stage.mjs';

const out = resolve(process.argv[2] ?? mkdtempSync(join(tmpdir(), 'relay-699-clans-')));
mkdirSync(out, { recursive: true });
const page = await open('');
const frames = () => page.eval('new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)))');
const read = (id) => page.eval(`game.inspect('#${id}')`);
const current = () => page.eval('game.screen() === "tests" ? game.testView() : game.view()');
const row = (panel, label) => panel.numbers.find((n) => n.label === label)?.value;
const log = (label, x) => console.log(label, JSON.stringify(x));
const snapshot = async (label) => {
  const v = await current();
  const save = await page.eval('game.save()');
  writeFileSync(join(out, label + '.json'), JSON.stringify(save));
  log(label, { turn: v.turn, digest: await page.eval('game.digest()') });
};
async function select(id, kind = 'clan') {
  const target = await read(id);
  for (let n = 0; n < 14; n++) {
    if ((await page.data()).selected === `${kind}:${id}`) return;
    await page.click(target.at.tile);
    await frames();
  }
  throw Error(`cannot select ${kind} ${id}`);
}
async function reading(label, id, civ, freedBy, hint = null) {
  await select(id);
  const k = await read(id);
  const p = await page.panel();
  const v = await current();
  const owner = civ == null ? 'Unaligned' : v.civs[civ].name;
  assert.equal(k.civ, civ, label);
  assert.equal(k.freedBy, freedBy, label);
  assert.equal(row(p, 'Civ'), owner, label);
  assert.ok(k.state.people > 0, label);
  if (hint) assert.match(p.doing, hint);
  else assert.doesNotMatch(p.doing, /another turn makes it/);
  await page.eval(`game.map.centreOn(${k.at.tile}, {minK: 38, smooth:false})`);
  await frames();
  const probe = await page.eval(`game.map.clanProbe().find(p => p.clan === ${id})`);
  assert.equal(String(probe.nearest), String(civ ?? 'none'), label);
  assert.ok(probe.tinted > 0, label);
  log(label, { turn: v.turn, id, tile: k.at.tile, civ, freedBy,
    people: k.state.people, tileCiv: Object.values(v.civs).find(c => c.claim.includes(k.at.tile))?.id ?? null,
    cloth: probe.nearest, home: row(p, 'Home'), panel: p.doing, reasons: p.reasons, causes: k.events.filter(e => ['clanFreed', 'clanJoined', 'clanLeft'].includes(e.kind)).slice(0,2).map(e=>[e.kind,e.by,e.text]) });
  return k;
}
async function lead(color) {
  await page.goto('?size=small&seed=2&run=1');
  await page.until("document.body.dataset.phase === 'choose'");
  await page.button('Lead ' + color);
  await page.until("document.body.dataset.phase === 'main'");
}
async function chip(id) {
  await page.eval(`document.querySelector('button.chip[data-civ="${id}"]').click()`);
  await frames();
}
async function step() {
  await page.button((await page.data()).screen === 'tests' ? 'Step' : 'End turn');
  await frames();
}
function sums(v) {
  const people = Object.values(v.clans).concat(Object.values(v.units));
  const all = people.reduce((a, k) => a + k.people, 0);
  const shares = Object.values(v.civs).map(c => {
    const own = people.filter(k => k.civ === c.id).reduce((a, k) => a + k.people, 0);
    assert.ok(Math.abs(c.standing - own / all) < 1e-12);
    return [c.id, own, c.standing];
  });
  return { all, shares };
}
try {
  // Start -> Tests, and select each case from the list.
  await page.button('Tests');
  const names = ['armies-win-clans', 'only-armies-at-homes'];
  assert.equal((await page.eval('game.tests().length')), 13);
  for (const name of names) {
    await page.eval(`document.querySelector('[data-test="${name}"]').click()`);
    await frames();
    const first = name === names[0];
    let v = await current();
    const red = v.player;
    const blue = Object.values(v.civs).find(c => c.name === 'Blue').id;
    const gold = Object.values(v.civs).find(c => c.name === 'Gold').id;
    log(name + ' start', { standing: sums(v), residents: Object.values(v.clans).map(k => [k.id,k.home,k.civ,k.people]), armies: Object.values(v.units).filter(u => u.kind === 'camp').map(u => [u.id,u.civ,u.tile,u.people]) });
    await reading(name + ' before', 16, blue, null);
    await reading(name + ' co-resident', 17, null, null);
    if (!first) {
      const before = await reading('claim before painting', 18, null, null);
      assert.equal((await page.eval(`game.inspect(${before.at.tile})`)).civ, null);
    }
    const turns = first ? 4 : 1;
    for (let turn = 1; turn <= turns; turn++) {
      await step();
      v = await current();
      const state = await page.eval('game.testState()');
      assert.equal(state.turn, turn);
      log('border counts', await page.eval('Object.values(game.testView().civs).map(c=>[c.id,game.border(c.id).held])'));
      log(name + ' step', { turn, standing: sums(v), residents: Object.values(v.clans).filter(k => k.id >= 16).map(k => [k.id,k.home,k.civ,k.freedBy,k.people,k.fed_ratio]), armies: Object.values(v.units).filter(u => u.kind === 'camp').map(u => [u.id,u.civ,u.tile,u.people,u.hungry]), holds: state.holds.map(h => h.state) });
      if (first) {
        await reading(name + ' rival resident', 16, turn >= 3 ? red : null, turn === 1 ? red : null, turn === 1 ? /Red’s army.*another turn makes it yours/ : null);
        await reading(name + ' free resident', 17, red, null);
        await select(Object.values(v.units).find(u => u.kind === 'camp' && u.civ === red).id, 'unit');
        assert.match((await page.panel()).name, /army/i);
        await select(16);
      } else {
        await reading(name + ' contested rival', 16, blue, null);
        await reading(name + ' contested neutral', 17, null, null);
        await reading(name + ' claimed neutral', 18, null, null);
        await reading(name + ' zone neutral', 19, null, null);
        await reading(name + ' scout neutral', 20, null, null);
        await reading(name + ' sole army resident', 21, gold, null);
        await select(16);
      }
      await page.shot(join(out, name + '-' + turn + '.png'), 1);
      if (!first) {
        await page.eval('game.map.fit()');
        await frames();
        await page.shot(join(out, name + '-overview.png'), 1);
      }
    }
    const state = await page.eval('game.testState()');
    assert.equal(state.passed, true);
    assert.equal(await page.eval("document.getElementById('tests-result').textContent"), 'Passed');
    assert.ok(state.holds.every(h => h.state === 'held'));
    log(name + ' verdict', state);
    await page.eval("document.getElementById('tests-up').click()");
    await frames();
  }
  // Perturb the first march in a local copy; core must reject the occupation hold.
  await page.eval(`(() => {
    const t = JSON.parse(game.tests().find(t => t.name === 'armies-win-clans').json);
    t.orders[0].order.to = {mark:'S'};
    game.test(t);
  })()`);
  await step();
  const failure = await page.eval('game.testState()');
  assert.ok(failure.holds.some(h => h.state === 'failed' && h.turn === 1));
  log('perturbed occupation', failure);
  await page.eval("game.test('armies-win-clans')");
  await step();
  assert.ok((await page.eval('game.testState()')).holds.every(h => h.state !== 'failed'));
  // Remove the second occupier locally; the collision hold must fail.
  await page.eval(`(() => {
    const t = JSON.parse(game.tests().find(t => t.name === 'only-armies-at-homes').json);
    t.armies[1].at = {mark:'B'};
    game.test(t);
  })()`);
  await step();
  const collision = await page.eval('game.testState()');
  assert.equal(collision.passed, false);
  assert.equal(collision.holds[0].state, 'failed');
  log('perturbed collision', collision);
  await page.eval("game.test('only-armies-at-homes')");
  await step();
  assert.equal((await page.eval('game.testState()')).passed, true);
  // Lead the other civ in the first case: the freeing army is Red's, even for Blue.
  await page.eval(`(() => {
    const t = JSON.parse(game.tests().find(t => t.name === 'armies-win-clans').json);
    t.lead = 1;
    game.test(t);
  })()`);
  await step();
  await reading('rival army release', 16, null, 10, /Red’s army.*another turn makes it Red’s/);
  // Real front, with no claim order.
  await lead('Gold');
  await reading('Gold pick rival', 300, 454, null);
  await snapshot('gold-281');
  await chip(455);
  assert.ok((await page.stepper('Raise…', {n:2, option:'warriors', go:true})).go);
  await select(459, 'unit');
  await page.command(410);
  for (let n = 0; n < 3; n++) await step();
  await reading('Gold approach', 300, 454, null);
  await snapshot('gold-284');
  await step();
  await reading('Gold release', 300, null, 455, /Gold’s army.*another turn makes it yours/);
  await snapshot('gold-285');
  await page.shot(join(out, 'gold-release.png'), 1);
  log('release feed', await page.eval("game.feed.items.filter(e=>e.kind==='clanFreed' && e.clan===300)"));
  await select(459, 'unit');
  log('occupier', await read(459));
  await chip(455);
  assert.match(row(await page.panel(), 'Reach'), /hold army 459 alone .*win clan 300/);
  // The file is the normal Save to file from the Game menu.
  await page.download(out);
  await page.eval("document.querySelector('#gamemenu > summary').click()");
  await page.button('Save to file');
  const digest = await page.eval('game.digest()');
  let file;
  for (let n = 0; n < 50 && !file; n++) {
    file = readdirSync(out).find(f => /^sansfiat-seed.*\.json$/.test(f));
    if (!file) await new Promise(r => setTimeout(r, 100));
  }
  assert.ok(file, 'Save to file');
  await step();
  await reading('Gold joins', 300, 455, null);
  await snapshot('gold-286');
  await page.file('#load', join(out, file));
  await page.until('game.view().turn === 285');
  assert.equal(await page.eval('game.digest()'), digest);
  await reading('Gold reload', 300, null, 455, /Gold’s army.*another turn makes it yours/);
  await select(459, 'unit');
  await page.command(443);
  await step();
  await reading('Gold gap', 300, null, null);
  await snapshot('gold-gap-286');
  await select(459, 'unit');
  await page.command(410);
  await step();
  await reading('Gold return', 300, 455, null);
  await snapshot('gold-return-287');

  // Red: a real positive neutral resident on newly owned ground, and Raise preserves Standing.
  await lead('Red');
  const start = sums(await current());
  await chip(453);
  await page.key('p');
  await page.click(307);
  await page.key('Escape');
  await reading('Red painted neutral', 429, null, null);
  const painted = await current();
  assert.ok(painted.civs[453].claim.includes(307));
  assert.deepEqual(sums(painted), start);
  await chip(453);
  assert.ok((await page.stepper('Raise…', {n:1, option:'warriors', go:true})).go);
  const raised = sums(await current());
  assert.ok(Math.abs(raised.all - start.all) < 1e-9);
  for (let i = 0; i < start.shares.length; i++) assert.ok(Math.abs(raised.shares[i][2] - start.shares[i][2]) < 1e-12);
  log('Red Standing pick/paint/raise', { start, painted: sums(painted), raised });
  await snapshot('red-281-painted-raised');
  const redReach = (await current()).civs[453].reach_line;
  const route = redReach.match(/march army (\d+) to clan (\d+)'s home/);
  assert.ok(route, redReach);
  const objective = await read(Number(route[2]));
  await select(Number(route[1]), 'unit');
  await page.command(objective.at.tile);
  assert.equal((await current()).units[route[1]].dest, objective.at.tile);
  log('Red Reach accepted march', { reach: redReach, home: objective.at.tile, clan: objective.id });

  // An actual market can join a released clan while the freeing army is away.
  const marketSpec = {
    map: plains(8), marks: marks(8, {A:[-4,0], B:[4,0], K:[-3,0]}),
    civs: [{mark:'A'}, {mark:'B'}], people:10, lead:0,
    clans: [{home:{mark:'K'}, tiles:[{mark:'K'}], people:4, civ:1, market:0}],
    armies: [{civ:0, at:{mark:'K'}, people:1, pack:5}],
    stores: [{civ:0,food:50}, {civ:1,food:0}],
    food: [{at:{mark:'A'},good:1,amount:30},{at:{mark:'K'},good:0,amount:8}],
  };
  await stage(page, marketSpec);
  let marketView = await current();
  const marketRed = marketView.player;
  const marketBlue = Object.values(marketView.civs).find(c=>c.id!==marketRed).id;
  const marketClan = Object.values(marketView.clans).find(k=>k.civ===marketBlue && k.market===marketView.civs[marketRed].market).id;
  const marketArmy = Object.values(marketView.units).find(u=>u.civ===marketRed && u.kind==='camp').id;
  await step();
  await reading('market release', marketClan, null, marketRed, /Red’s army.*another turn makes it yours/);
  await chip(marketRed);
  for (let n=0;n<18;n++) await page.button('Gift +1');
  await select(marketArmy, 'unit');
  await page.command(marketView.civs[marketRed].capital);
  await step();
  const marketJoined = await reading('market joins after release', marketClan, marketRed, null);
  assert.ok(marketJoined.events.some(e=>e.kind==='clanJoined' && e.by==='gift'), 'joined by gift without occupation');
  // The trade-only control uses the same neutral household and no army.
  const tradeSpec = {...marketSpec, armies:[], clans:marketSpec.clans.map(k=>({...k,civ:null}))};
  await stage(page, tradeSpec);
  marketView = await current();
  await chip(marketView.player);
  await page.button('Gift −1');
  await page.button('Gift −1');
  for (let n=0;n<5;n++) await step();
  const tradeClan = Object.values(marketView.clans).find(k=>k.civ==null).id;
  const traded = await reading('trade-only join', tradeClan, marketView.player, null);
  assert.ok(traded.events.some(e=>e.kind==='clanJoined' && e.by==='trade'));
  assert.deepEqual(page.errors(), []);
} finally {
  await page.close();
}
console.log('Readings and saves in', out);
