// Run after engine/build-web.sh from any directory: node relay/specs/639/play-clans.mjs
import assert from 'node:assert/strict';
import { readFileSync, writeFileSync, mkdtempSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { open } from '../../../engine/www/play.mjs';

const dir = mkdtempSync(join(tmpdir(), 'sansfiat-clans-'));
const saved = (name) => fileURLToPath(new URL(`field/${name}.json`, import.meta.url));
const page = await open('');
const frames = 'new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)))';
const inspect = (id) => page.eval(`game.inspect('#${id}')`);
const load = async (file) => {
  await page.goto('');
  await page.until("game.screen() === 'start'");
  await page.file('#start-load', file);
  await page.until("game.screen() === 'play'");
};
const select = async (id) => {
  const k = await inspect(id);
  for (let i = 0; i < 12; i++) {
    if ((await page.data()).selected === `${k.kind === "camp" || k.kind === "scout" || k.kind === "army" ? "unit" : k.kind}:${id}`) return;
    await page.click(k.at.tile);
    await page.eval(frames);
  }
  throw Error(`could not select #${id}`);
};
const read = async (id, civ, freed) => {
  await select(id);
  const k = await inspect(id);
  const p = await page.panel();
  assert.equal(k.civ, civ);
  assert.equal(k.freedBy, freed);
  assert.equal(p.numbers.find(n => n.label === 'Civ').value, civ == null ? 'Unaligned' : await page.eval(`game.view().civs[${civ}].name`));
  assert.equal(p.doing.includes('another turn'), freed != null);
  console.log(JSON.stringify({turn:await page.eval('game.view().turn'), id, civ:k.civ, freedBy:k.freedBy, panel:p.doing, owner:p.numbers.find(n=>n.label==='Civ').value}));
};
try {
  await page.button('Tests');
  for (const name of ['army-wins-clans', 'only-armies-at-home']) {
    await page.press(`[data-test="${name}"]`);
    await page.eval(frames);
    const id = name === 'army-wins-clans' ? 13 : 18;
    const tile = (await inspect(id)).at.tile;
    while (true) {
      const state = await page.eval('game.testState()');
      await page.click(tile);
      await page.click(tile);
      const ids = name === 'army-wins-clans' ? [12,13] : [16,17,18,19,20];
      const residents = [];
      for (const resident of ids) {
        const k = await inspect(resident);
        for (let n=0;n<3;n++) {
          if ((await page.eval("document.getElementById('tests-clan').textContent")).startsWith(`Clan ${resident} ·`)) break;
          await page.click(k.at.tile);
        }
        const panel = await page.eval("document.getElementById('tests-clan').textContent");
        assert.ok(panel.startsWith(`Clan ${resident} ·`),panel);
        const land = (await page.eval(`game.inspect(${k.at.tile})`)).civ;
        residents.push({id:resident,civ:k.civ,freedBy:k.freedBy,people:k.state.people,land,panel});
      }
      const camps = await page.eval('Object.values(game.testView().units).filter(u=>u.kind==="camp").map(u=>({id:u.id,civ:u.civ,tile:u.tile,people:u.people}))');
      const cloth = await page.eval(`game.map.stats.clans.filter(k=>${JSON.stringify(ids)}.includes(k.clan)).map(k=>({id:k.clan,civ:k.civ}))`);
      console.log(JSON.stringify({name,turn:state.turn,residents,camps,cloth,holds:state.holds.map(h=>h.state)}));
      if (state.done) {
        assert.equal(state.passed,true);
        break;
      }
      await page.button('Step');
    }
    await page.button('Tests');
  }
  // Remove the army's arrival on turn 1. Core must reject the occupation hold.
  await page.eval(`(() => { const t = JSON.parse(game.tests().find(x=>x.name==='army-wins-clans').json); t.orders=t.orders.filter(o=>o.turn!==0||o.order.type!=='move'); game.test(t); })()`);
  await page.button('Step');
  const bad = await page.eval('game.testState()');
  assert.equal(bad.holds[0].state,'failed');
  console.log('occupation perturbation:',bad.holds[0]);
  await page.eval(`(() => { const t = JSON.parse(game.tests().find(x=>x.name==='army-wins-clans').json);
    t.orders=t.orders.filter(o=>o.turn===0); t.turns=2; t.holds=[t.holds[0],{end:{residents:{at:{mark:'h'},civ:0,eq:2}}}]; game.test(t); })()`);
  await page.button('Step');
  assert.equal((await inspect(13)).freedBy,8);
  await page.button('Step');
  assert.equal((await inspect(13)).civ,8);
  assert.equal((await inspect(13)).freedBy,null);
  assert.equal((await page.eval('game.testState()')).passed,true);
  console.log('clean hold: clan 13 Red on turn 2');
  // The real small-6 front, before the last end, on release, on reload, and after expiry.
  const before = JSON.parse(readFileSync(saved('release'),'utf8'));
  before.log.pop();
  const prior = join(dir,'before.json');
  writeFileSync(prior,JSON.stringify(before));
  await load(prior);
  await read(375,410,null);
  await page.button('End turn');
  await read(375,null,411);
  await select(416);
  console.log('occupier', (await page.panel()).name);
  const release = join(dir,'release.json');
  writeFileSync(release,JSON.stringify(await page.eval('game.save()')));
  const digest = await page.eval('game.digest()');
  await load(release);
  assert.equal(await page.eval('game.digest()'),digest);
  await read(375,null,411);
  await page.button('End turn');
  await read(375,null,null);
  const gap = join(dir,'gap.json');
  writeFileSync(gap,JSON.stringify(await page.eval('game.save()')));
  console.log('replay files',dir);
  await load(saved('pick'));
  const standing = () => page.eval('Object.values(game.view().civs).map(c=>c.standing)');
  const beforeStanding = await standing();
  await page.eval(`document.querySelector('button.chip[data-civ="453"]').click()`);
  await page.key('p');
  await page.click(307);
  await page.key('Escape');
  assert.deepEqual(await standing(),beforeStanding);
  assert.equal((await inspect(429)).civ,null);
  assert.equal((await page.eval('game.inspect(307)')).civ,453);
  await page.stepper('Raise…',{n:1,option:'warriors',go:true});
  const afterStanding = await standing();
  assert.deepEqual(afterStanding,beforeStanding);
  console.log('Standing after paint and Raise',afterStanding,'neutral #429',(await inspect(429)).state.people);

  assert.deepEqual(page.errors(),[]);
} finally {
  await page.close();
}
