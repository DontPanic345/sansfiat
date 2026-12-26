// Short field games through the normal page controls.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { open, lead } from '../../../engine/www/play.mjs';

const page = await open('');
const inspect = id => page.eval(`game.inspect('#${id}')`);
const view = () => page.eval('game.view()');
const select = async id => {
  const k = await inspect(id);
  const key = `${k.kind === 'clan' ? 'clan' : 'unit'}:${id}`;
  for (let n=0; n<12; n++) {
    if ((await page.data()).selected === key) return;
    await page.click(k.at.tile);
  }
  throw Error(`selection ${key}`);
};
const save = async name => writeFileSync(fileURLToPath(new URL(`field/${name}.json`,import.meta.url)),JSON.stringify(await page.eval('game.save()'))+'\n');
const read = async id => {
  await select(id);
  const k = await inspect(id);
  const p = await page.panel();
  if (k.kind === 'clan') {
    const owner = k.civ == null ? 'Unaligned' : (await view()).civs[k.civ].name;
    assert.equal(p.numbers.find(n=>n.label==='Civ').value,owner);
    assert.equal(p.doing.includes('another turn'),k.freedBy!=null);
  }
  console.log(JSON.stringify({turn:(await view()).turn, id, kind:k.kind, tile:k.at.tile,civ:k.civ, freedBy:k.freedBy, people:k.state.people,dest:k.state.dest,notes:k.notes?.slice(0,5),panel:p.doing}));
};
try {
  await lead(page,{seed:2,civ:'Red'});
  await page.button('Red');
  await page.stepper('Raise…',{n:1,option:'warriors',go:true});
  const army = Object.values((await view()).units).find(u=>u.civ===453&&u.kind==='camp');
  await select(army.id);
  await page.button('Move to…');
  await page.click(307);
  await read(429);
  for(let n=0;n<3;n++){
    await page.button('End turn');
    await read(429);
    if((await inspect(429)).civ===453) break;
  }
  assert.equal((await inspect(429)).civ,453);
  await save('planner-red-join');
  for(const seed of [2,6]){
    await page.goto(`?size=small&seed=${seed}&run=1`);
    await page.until("document.body.dataset.phase === 'choose'");
    await page.button('Watch all');
    for(let n=0;n<(seed===2?10:8);n++){
      await page.button('End turn');
      const v = await view();
      for(const u of Object.values(v.units).filter(u=>u.kind==='camp')) await read(u.id);
      const ids = seed===2 ? [429,338,468,482] : [222,394,324];
      for(const id of ids) if(v.clans[id]) await read(id);
      if(seed===2 && v.turn===290){
        assert.equal(v.clans[482].civ,null);
        assert.equal(v.clans[482].freedBy,455);
        assert.equal(v.units[467].tile,134);
        await save('planner-army-release');
      }
      if(seed===2 && v.turn===291){
        assert.equal(v.clans[482].civ,455);
        assert.equal(v.clans[482].freedBy,null);
        assert.equal(v.units[467].tile,134);
        await save('planner-army-capture');
      }
    }
  }
  // Led Blue sends one warrior to a newly won Red home. Red can return in time.
  await lead(page,{seed:6,civ:'Blue'});
  await page.button('Blue');
  await page.stepper('Raise…',{n:1,option:'warriors',go:true});
  await page.button('End turn');
  await page.button('End turn');
  const attacker = Object.values((await view()).units).find(u=>u.civ===411&&u.kind==='camp');
  await select(attacker.id);
  await page.button('Move to…');
  await page.click(505);
  await read(222);
  await save('planner-defence-approach');
  for(let n=0;n<3;n++){
    await page.button('End turn');
    await read(222);
    await read(attacker.id);
    const defender=Object.values((await view()).units).find(u=>u.civ===410&&u.kind==='camp');
    await read(defender.id);
    assert.equal((await inspect(222)).civ,410);
    assert.equal(defender.tile,505);
  }
  await save('planner-defence-secured');
  // Gold's ordinary Auto opening ends with a fed army on its capital. The player now
  // chooses the same rival home the watcher took, then keeps the army there an extra end.
  await page.goto('');
  await page.until("game.screen() === 'start'");
  await page.file('#start-load',fileURLToPath(new URL('field/planner-gold-approach.json',import.meta.url)));
  await page.until("game.screen() === 'play'");
  await read(482);
  await select(467);
  await page.button('Move to…');
  await page.click(134);
  await page.button('End turn');
  await read(482);
  await read(467);
  assert.equal((await inspect(482)).freedBy,455);
  await save('planner-led-release');
  await page.button('End turn');
  await read(482);
  await read(467);
  assert.equal((await inspect(482)).civ,455);
  assert.equal((await inspect(482)).freedBy,null);
  await save('planner-led-capture');
  assert.deepEqual(page.errors(),[]);
} finally {
  await page.close();
}
