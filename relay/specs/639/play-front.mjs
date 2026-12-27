// Normal game page, two small maps. Run after engine/build-web.sh.
// node relay/specs/639/play-front.mjs [output directory]
import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { tmpdir } from 'node:os';
import { open } from '../../../engine/www/play.mjs';

const out = resolve(process.argv[2] ?? mkdtempSync(join(tmpdir(), 'relay-699-front-')));
mkdirSync(out, { recursive: true });
const page = await open('');
const frames = () => page.eval('new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r)))');
const view = () => page.eval('game.view()');
const read = id => page.eval(`game.inspect('#${id}')`);
const readings = [];
const record = (label, data) => {
  readings.push({label, ...data});
  console.log(label, JSON.stringify(data));
};

async function start(seed, color) {
  await page.goto(`?size=small&seed=${seed}&run=1`);
  await page.until("document.body.dataset.phase === 'choose'");
  await page.button(color ? 'Lead ' + color : 'Watch all three');
  await page.until("document.body.dataset.phase === 'main'");
  await frames();
}
async function select(id, kind) {
  const target = await read(id);
  for (let n = 0; n < 16; n++) {
    if ((await page.data()).selected === `${kind}:${id}`) return page.panel();
    await page.click(target.at.tile);
    await frames();
  }
  throw Error(`cannot select ${kind} ${id}`);
}
async function clan(label, id, expected, freedBy = null) {
  const p = await select(id, 'clan');
  const k = await read(id);
  const v = await view();
  const owner = expected == null ? 'Unaligned' : v.civs[expected].name;
  assert.equal(k.civ, expected, label);
  assert.equal(k.freedBy, freedBy, label);
  assert.equal(p.numbers.find(n => n.label === 'Civ')?.value, owner, label);
  if (freedBy != null) {
    const name = v.civs[freedBy].name;
    const winner = freedBy === v.player ? 'yours' : name + '’s';
    assert.ok(p.doing.includes(`freed by ${name}’s army`), p.doing);
    assert.ok(p.doing.includes(`another turn makes it ${winner}`), p.doing);
  } else {
    assert.doesNotMatch(p.doing, /another turn makes it/);
  }
  record(label, {turn:v.turn, id, tile:k.at.tile, civ:k.civ, freedBy:k.freedBy,
    population:k.state.people, owner, doing:p.doing, reasons:p.reasons,
    events:k.events.filter(e => ['clanFreed','clanJoined','clanLeft'].includes(e.kind)).slice(0,3)});
  return k;
}
async function army(label, id) {
  const p = await select(id, 'unit');
  const v = await view();
  const k = await read(id);
  const u = v.units[id];
  assert.match(p.name, /army/i);
  record(label, {turn:v.turn, id, tile:u.tile, dest:u.dest, people:u.people,
    notes:k.notes, doing:p.doing, reasons:p.reasons});
  return u;
}
async function raiseAndMove(n, tile) {
  const v = await view();
  await page.eval(`document.querySelector('button.chip[data-civ="${v.player}"]').click()`);
  assert.ok((await page.stepper('Raise…', {n, option:'warriors', go:true})).go);
  const u = Object.values((await view()).units).find(u => u.civ === v.player && u.kind === 'camp');
  await select(u.id, 'unit');
  await page.command(tile);
  assert.equal((await view()).units[u.id].dest, tile);
  return u.id;
}
async function end() {
  const turn = (await view()).turn;
  await page.button('End turn');
  await page.until(`game.view().turn === ${turn+1}`);
  await frames();
}
async function save(label) {
  const s = await page.eval('game.save()');
  writeFileSync(join(out,label+'.json'), JSON.stringify(s));
  record(label, {turn:(await view()).turn, digest:await page.eval('game.digest()')});
}
async function front(label) {
  const v = await view();
  const camps = Object.values(v.units).filter(u => u.kind === 'camp');
  const rows = [];
  for (const u of camps) {
    const k = await read(u.id);
    rows.push({id:u.id,civ:u.civ,tile:u.tile,dest:u.dest,people:u.people,
      notes:k.notes.filter(n=>n.turn===v.turn-1)});
  }
  record(label, {turn:v.turn, camps:rows, standing:Object.values(v.civs).map(c=>[c.id,c.standing])});
}
try {
  await start(2,'Red');
  await clan('Red pick',429,null);
  const red = await raiseAndMove(1,307);
  await end();
  await army('Red march',red);
  await clan('Red approach',429,null);
  await end();
  await army('Red arrival',red);
  await clan('Red won',429,453);
  await save('red-capture');
  await end();
  await clan('Red home moves, owner stays',429,453);

  await start(2,'Gold');
  await clan('Gold pick',300,454);
  const gold = await raiseAndMove(2,410);
  for (let i=0;i<3;i++) {
    await end();
    await army('Gold march',gold);
    await clan('Gold approach',300,454);
  }
  await end();
  await army('Gold on home',gold);
  await clan('Gold release',300,null,455);
  await save('gold-release');
  await end();
  await army('Gold stays',gold);
  await clan('Gold captured',300,455);
  await save('gold-capture');

  await start(2);
  for (let i=0;i<13;i++) {
    await end();
    await front('Watch small 2');
    const v=await view();
    if (v.turn===282) {
      await army('Red AI chooses home',465);
      await clan('Red first target',429,null);
    }
    if (v.turn===283) {
      await army('Red AI changes target',465);
      await clan('Red alternative won',338,453);
    }
    // Follow the deliberate rival occupation by reading the real released resident and army.
    const freed = Object.values(v.clans).filter(k=>k.freedBy!=null);
    for (const k of freed) {
      const u=Object.values(v.units).find(u=>u.kind==='camp' && u.civ===k.freedBy && u.tile===k.home);
      if (!u) continue;
      await army('AI release occupier',u.id);
      await clan('AI release',k.id,null,k.freedBy);
      await save(`watch2-release-${k.id}`);
    }
    for (const k of Object.values(v.clans)) {
      if (!readings.some(r=>r.label==='AI release' && r.id===k.id && r.turn===v.turn-1)) continue;
      const release=readings.find(r=>r.label==='AI release' && r.id===k.id && r.turn===v.turn-1);
      if (k.civ===release.freedBy) {
        const captured = await clan('AI captured',k.id,k.civ);
        assert.ok(captured.events.some(e=>e.kind==='clanJoined' && e.by==='army' && e.turn===v.turn-1));
        const u=Object.values(v.units).find(u=>u.kind==='camp' && u.civ===k.civ && u.tile===k.home);
        assert.ok(u, 'the army occupies on the second end');
        await army('AI finishes occupation',u.id);
        assert.ok((await read(u.id)).notes.some(n=>n.turn===v.turn-1 && n.text.includes('holds clan homes')));
        await save(`watch2-capture-${k.id}`);
      }
    }
  }
  assert.ok(readings.some(r=>r.label==='AI captured'), 'watched rival release and military capture');

  await start(6);
  for(let i=0;i<13;i++){
    await end();
    await front('Watch small 6');
    const v=await view();
    if(v.turn===251){
      await army('Red front',417);
      await clan('Red front join',222,410);
      await army('Blue front',418);
      await clan('Blue front join',394,411);
    }
  }

  await start(6,'Red');
  await clan('Blue threatened before march',116,411);
  const attacker = await raiseAndMove(2,714);
  for(let i=0;i<4;i++){
    await end();
    await front('Led small 6 front');
    await army('Red attacker',attacker);
    await army('Blue defender',418);
    await clan('Blue protected',116,411);
    if((await view()).turn===252){
      assert.equal((await view()).units[418].tile,714,'Blue arrives before Red');
      assert.ok((await read(418)).notes.some(n=>n.turn===251 && n.text.includes('defends clans [116]')));
      await save('front-defence');
    }
    if((await view()).turn===253){
      assert.equal((await view()).units[418].tile,714,'Blue holds against arrival');
      assert.notEqual((await view()).units[attacker].tile,714,'Red is driven off');
      assert.ok((await read(418)).notes.some(n=>n.turn===252 && n.text.includes('defends clans [116]')));
      await save('front-secured');
    }
  }
  assert.deepEqual(page.errors(), []);
} finally {
  writeFileSync(join(out,'page-readings.json'),JSON.stringify(readings,null,2));
  await page.close();
}
console.log('Readings and saves in',out);
