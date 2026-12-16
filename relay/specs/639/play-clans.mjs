// #639 build-2: read clan allegiance on the page, as a player does. Two parts, each short:
//   tests  the two new cases on Start → Tests: step through the named turns, pick the resident's tile and read the
//          cloth's words (owner, who freed it, the Next end line), the armies and core's verdict;
//   front  small 6, lead Red: raise an army, Move it to the nearest aligned rival clan's home, and read that clan
//          before the freeing, on the freed turn, after the next end, in a saved-and-reloaded freed turn, and in a
//          gap fork (the army leaves: the hint expires). Every ID is read through game.inspect.
// Writes shots and the freed-turn save (front-freed.save.json) to --out; prints each reading. Exit 1 on a failed check.
//   node relay/specs/639/play-clans.mjs [--out DIR] [--only tests|front]
import { mkdirSync, mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { open, lead, raiseArmy } from '../../../engine/www/play.mjs';

const args = process.argv.slice(2);
const flag = (name) => {
  const i = args.indexOf(name);
  return i >= 0 ? args.splice(i, 2)[1] : null;
};
const out = resolve(flag('--out') ?? mkdtempSync(join(tmpdir(), 'play-clans-')));
const only = flag('--only');
mkdirSync(out, { recursive: true });

let failed = false;
const need = (ok, msg) => {
  if (!ok) {
    console.error(`clans: ${msg}`);
    failed = true;
  } else console.log(`ok      ${msg}`);
};
const say = (msg) => console.log(`        ${msg}`);
const frames = 'new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))';

// ---- part 1: the two cases on the Tests screen ------------------------------------------------------------------

/** The tile of hex (q, r) on the open test's map. */
const hexTile = (page, q, r) =>
  page.eval(`(() => { const L = game.testLayout(); return L.q.findIndex((x, i) => x === ${q} && L.r[i] === ${r}); })()`);

/** Picks the tile at hex (q, r) with a click and reads what the screen says about it. */
const read = async (page, q, r) => {
  await page.click(await hexTile(page, q, r));
  await page.eval(frames);
  return page.eval("[...document.querySelectorAll('#tests-reading li')].map((l) => l.textContent).join(' | ')");
};

const stepTo = async (page, turn) => {
  for (let now = await page.eval('game.testState().turn'); now < turn; now++) {
    await page.button('Step');
    await page.until(`document.body.dataset.testTurn === '${now + 1}'`);
  }
  await page.eval(frames);
};

const testsPart = async () => {
  const page = await open('?tests&pace=20');
  try {
    await page.until("document.body.dataset.screen === 'tests'");
    // From Start: the Tests button opens the list; the two new cases are in it.
    await page.goto('');
    await page.until("document.body.dataset.screen === 'start'");
    await page.button('Tests');
    await page.until("document.body.dataset.screen === 'tests'");
    const names = await page.eval('game.tests().map((t) => t.name)');
    need(names.includes('army-wins-and-frees-homes') && names.includes('contested-homes-change-nothing'), 'both cases are listed');
    const hold = async (i, state = 'held') => (await page.eval('game.testState()')).holds[i].state === state;

    // Case 1: a fed army wins one household, frees another, leaves and returns.
    await page.eval(`document.querySelector('[data-test="army-wins-and-frees-homes"]').click()`);
    await page.until("document.body.dataset.testTurn === '0'");
    say('army-wins-and-frees-homes: h = (0, 0) holds an unaligned clan and a Blue one; k = (0, -1) holds a Blue one');
    await stepTo(page, 1);
    let h = await read(page, 0, 0);
    say(`turn 1, h: ${h}`);
    need(/Clan 12: [\d.]+ people, yours/.test(h) && /Clan 13: [\d.]+ people, unaligned, freed by Red/.test(h), 'turn 1: the unaligned clan joined at once, the Blue one is freed by Red');
    need(/You win it if your army stays alone on its home another turn/.test(h), 'turn 1: the freed clan says another turn alone wins it');
    need(/Army \d+: Red/.test(h), 'turn 1: Red\'s army is on the home');
    await stepTo(page, 2);
    h = await read(page, 0, 0);
    say(`turn 2, h: ${h}`);
    need(/Clan 13: [\d.]+ people, yours/.test(h) && !/freed by/.test(h), 'turn 2: staying another turn won the freed clan; the hint is gone');
    await stepTo(page, 3);
    const home3 = await read(page, 0, 0);
    const k3 = await read(page, 0, -1);
    say(`turn 3, h: ${home3}`);
    say(`turn 3, k: ${k3}`);
    need(/Clan 12: .*yours; No army/.test(home3) && /Clan 13: .*yours; No army/.test(home3), 'turn 3: both Red clans stay Red\'s after the army left h');
    need(/Clan 14: [\d.]+ people, unaligned, freed by Red/.test(k3), 'turn 3: the army freed the Blue clan at k');
    await stepTo(page, 4);
    const k4 = await read(page, 0, -1);
    say(`turn 4, k: ${k4}`);
    need(/Clan 14: [\d.]+ people, unaligned; No army/.test(k4) && !/freed by/.test(k4), 'turn 4: the army left; the clan stays unaligned and the hint expired');
    await stepTo(page, 5);
    const k5 = await read(page, 0, -1);
    say(`turn 5, k: ${k5}`);
    need(/Clan 14: [\d.]+ people, yours/.test(k5), 'turn 5: returning won the clan after a gap');
    await stepTo(page, 6);
    await page.shot(join(out, 'tests-case1-end.png'), 1);
    need((await page.eval('game.testState()')).passed === true, 'case 1: core says every hold held');
    need(await page.eval("document.getElementById('tests-result').textContent === 'Passed'"), 'case 1: the result reads Passed');
    need((await page.eval('document.getElementById("tests-map").getContext("2d").getImageData(0,0,40,40).data.length')) > 0, 'case 1: the map is drawn');

    // Case 2: two armies, a scout, a zone and a claim win nobody; one army alone wins.
    await page.eval("game.test('contested-homes-change-nothing')");
    await page.until("document.body.dataset.testTurn === '0'");
    await stepTo(page, 1);
    const c1 = await read(page, 0, 0);
    say(`turn 1, C: ${c1}`);
    need(/Army \d+: Red/.test(c1) && /Army \d+: Blue/.test(c1) && /unaligned; Contested/.test(c1) && /Blue’s; Contested/.test(c1), 'turn 1: two armies on C, both clans unchanged, the panel says contested');
    const s1 = await read(page, -2, 2);
    say(`turn 1, S: ${s1}`);
    need(/Scout \d+: Red/.test(s1) && /unaligned; No army/.test(s1), 'turn 1: a scout alone wins nobody');
    const w1 = await read(page, 2, -2);
    say(`turn 1, W: ${w1}`);
    need(/unaligned; No army/.test(w1), 'turn 1: a zone beside an army wins nobody');
    const d1 = await read(page, 3, -3);
    say(`turn 1, D: ${d1}`);
    need(/Army \d+: Gold/.test(d1) && /Clan \d+: [\d.]+ people, Gold’s/.test(d1), 'turn 1: a sole-civ army home joined Gold');
    const m1 = await read(page, -6, 0);
    say(`turn 1, m (claimed, unaligned): ${m1}`);
    need(/unaligned; No army/.test(m1), 'turn 1: a clan on Red\'s new claim is still unaligned');
    need(await hold(0), 'turn 1: core holds the first hold (Standing kept across the Raise and the claim)');
    await stepTo(page, 3);
    const c3 = await read(page, 0, 0);
    say(`turn 3, C: ${c3}`);
    need(!/Contested/.test(c3) && (c3.match(/people, Blue’s;/g) ?? []).length === 2, 'turn 3: Red left C; Blue alone has won the unaligned clan too');
    need((await page.eval('game.testState()')).passed === true, 'case 2: core says every hold held');
    await page.shot(join(out, 'tests-case2-end.png'), 1);
    need(page.errors().length === 0, `the Tests screen has no page errors${page.errors().length ? `: ${page.errors().join('; ')}` : ''}`);
  } finally {
    await page.close();
  }
};

// ---- part 2: a real front, small 6 --------------------------------------------------------------------------------

const frontPart = async () => {
  const page = await open('');
  try {
    await lead(page, { seed: 6, civ: 'Red' });
    const me = await page.eval('game.view().player');
    const army = await raiseArmy(page, { warriors: 3 });
    say(`Red (${me}) raised ${army.toFixed(1)} people into an army on turn ${await page.eval('game.view().turn')}`);
    // A capital with no army of its civ on it falls to a rival army: raise a guard that stays at home.
    const cap = await page.eval(`game.view().civs[${me}].capital`);
    const marcher = await page.eval(`Object.values(game.view().units).find((u) => u.civ === ${me} && u.kind === 'camp').id`);
    const guard = () => page.eval(`Object.values(game.view().units).filter((u) => u.civ === ${me} && u.kind === 'camp' && u.id !== ${marcher}).reduce((a, u) => a + u.people, 0)`);
    for (let n = 0; n < 40 && (await guard()) < 3; n++) {
      for (let k = 0; k < 8 && (await page.data()).selected !== `civ:${me}`; k++) {
        await page.click(cap);
        await page.eval(frames);
      }
      if (!(await page.stepper('Raise…', { n: 1, option: 'warriors', go: true })).go) await page.button('End turn');
    }
    say(`a guard of ${(await guard()).toFixed(1)} people stays at the capital`);

    // The nearest aligned rival clan to the army, by hex steps.
    const target = await page.eval(`(() => { const v = game.view(), L = game.layout(); const u = Object.values(v.units).find((x) => x.civ === ${me} && x.kind === 'camp');
      const d = (a, b) => { const dq = L.q[a] - L.q[b], dr = L.r[a] - L.r[b]; return (Math.abs(dq) + Math.abs(dr) + Math.abs(dq + dr)) / 2; };
      const ks = Object.values(v.clans).filter((k) => k.civ != null && k.civ !== ${me}).sort((a, b) => d(u.tile, a.home) - d(u.tile, b.home) || a.id - b.id);
      return { army: u.id, from: u.tile, clan: ks[0].id, home: ks[0].home, civ: ks[0].civ, steps: d(u.tile, ks[0].home) }; })()`);
    say(`target: clan ${target.clan} of civ ${target.civ} at tile ${target.home}, ${target.steps} steps from army ${target.army}`);
    const reading = async (id) => {
      const k = await page.eval(`game.inspect('#${id}')`);
      return { turn: await page.eval('game.view().turn'), civ: k.civ, freedBy: k.freedBy, people: k.people };
    };
    const panelOf = async (id, home) => {
      for (let n = 0; n < 8 && (await page.data()).selected !== `clan:${id}`; n++) {
        await page.click(home);
        await page.eval(frames);
      }
      return page.panel();
    };
    const before = await reading(target.clan);
    say(`before: ${JSON.stringify(before)}`);
    need(before.civ === target.civ && before.freedBy == null, `clan ${target.clan} is civ ${target.civ}'s with no releasing civ before the march`);
    let p = await panelOf(target.clan, target.home);
    need(p?.numbers.find((n) => n.label === 'Civ')?.value === (await page.eval(`game.view().civs[${target.civ}].name`)), 'the panel names the rival civ before the march');

    // March: Move to… the home.
    for (let n = 0; n < 8 && (await page.data()).selected !== `unit:${target.army}`; n++) {
      await page.click(target.from);
      await page.eval(frames);
    }
    await page.button('Move to…');
    await page.click(target.home);
    await page.eval(frames);
    need((await page.eval(`game.view().units[${target.army}].dest`)) === target.home, 'the army marches to the clan\'s home');
    let freed = null;
    for (let n = 0; n < 15 && !freed; n++) {
      await page.button('End turn');
      const k = await reading(target.clan);
      const at = await page.eval(`game.view().units[${target.army}]?.tile ?? null`);
      say(`end → turn ${k.turn}: army at ${at}, clan ${JSON.stringify(k)}`);
      if (k.freedBy != null) freed = k;
      if (k.civ == null && k.freedBy == null && at === target.home) break;
      if (k.civ === me) break;
    }
    need(freed != null && freed.civ == null && freed.freedBy === me, `the army alone on the home freed clan ${target.clan}: no civ, releasing civ ${freed?.freedBy}`);
    if (!freed) return;
    // The freed turn: the panel, the co-residents, the occupier, and the same turn saved and reloaded.
    p = await panelOf(target.clan, target.home);
    say(`freed panel: ${p.doing} | ${p.numbers.filter((n) => ['Civ', 'Next end', 'On its home'].includes(n.label)).map((n) => `${n.label}: ${n.value}`).join(' | ')}`);
    need(p.numbers.find((n) => n.label === 'Civ')?.value === 'Unaligned', 'the panel says Unaligned');
    need(/^You win it if your army stays alone on its home another turn$/.test(p.numbers.find((n) => n.label === 'Next end')?.value ?? ''), 'the panel says another turn alone wins it for you');
    await page.shot(join(out, 'front-freed.png'), 1);
    const here = await page.eval(`Object.values(game.view().clans).filter((k) => k.home === ${target.home}).map((k) => k.id)`);
    for (const id of here) {
      const k = await page.eval(`game.inspect('#${id}')`);
      say(`clan ${id}: civ ${k.civ}, freedBy ${k.freedBy}`);
      need('civ' in k && 'freedBy' in k, `inspect gives clan ${id} its civ and releasing civ`);
    }
    const occ = await page.eval(`game.inspect('#${target.army}')`);
    need(occ.civ === me && occ.at.tile === target.home, 'the occupier reads through inspect: Red\'s army on the home');
    const savePath = join(out, 'front-freed.save.json');
    writeFileSync(savePath, JSON.stringify(await page.eval('game.save()')));
    say(`saved the freed turn: ${savePath}`);
    const reload = async () => {
      await page.goto('');
      await page.until("document.body.dataset.screen === 'start'");
      await page.file('#start-load', savePath);
      await page.until("document.body.dataset.screen === 'play'");
      await page.until('!game.map.anim');
    };
    await reload();
    const reloaded = await reading(target.clan);
    need(reloaded.freedBy === me && reloaded.civ == null, 'reloading the freed turn gives the same civ and releasing civ');
    p = await panelOf(target.clan, target.home);
    need(!!p.numbers.find((n) => n.label === 'Next end'), 'and the panel still says another turn wins it');

    // The next end with the army still alone there: the clan is Red's and the hint is gone.
    await page.button('End turn');
    const won = await reading(target.clan);
    say(`next end: ${JSON.stringify(won)}`);
    need(won.civ === me && won.freedBy == null, `one more end alone wins clan ${target.clan} for Red and clears the releasing civ`);
    p = await panelOf(target.clan, target.home);
    need(p.numbers.find((n) => n.label === 'Civ')?.value === 'Red (yours)' && !p.numbers.some((n) => n.label === 'Next end'), 'the panel says Red (yours) and has no Next end line');
    await page.shot(join(out, 'front-won.png'), 1);
    await reload();

    // Gap fork: the army leaves for a neighbouring tile; two ends later the hint is gone and the clan unaligned.
    const away = await page.eval(`(() => { const L = game.layout(), T = game.terrain(), h = ${target.home};
      const d = (i) => { const dq = L.q[i] - L.q[h], dr = L.r[i] - L.r[h]; return (Math.abs(dq) + Math.abs(dr) + Math.abs(dq + dr)) / 2; };
      return L.q.map((q, i) => i).find((i) => d(i) === 1 && T[L.terrain[i]].land); })()`);
    for (let n = 0; n < 8 && (await page.data()).selected !== `unit:${target.army}`; n++) {
      await page.click(target.home);
      await page.eval(frames);
    }
    await page.button('Move to…');
    await page.click(away);
    await page.eval(frames);
    await page.button('End turn');
    const gap1 = await reading(target.clan);
    await page.button('End turn');
    const gap2 = await reading(target.clan);
    say(`gap fork: after leaving ${JSON.stringify(gap1)}, one more end ${JSON.stringify(gap2)}`);
    need(gap1.freedBy == null, 'in the gap fork the army left and the hint is gone at once');
    need(gap2.civ == null || gap2.civ !== me, 'and the clan is not Red\'s after waiting away');
    p = await panelOf(target.clan, target.home);
    need(!p.numbers.some((n) => n.label === 'Next end'), 'the panel has no stale Next end line after waiting');
    // Back on the home after the gap: one end alone wins the still-unaligned clan.
    for (let n = 0; n < 8 && (await page.data()).selected !== `unit:${target.army}`; n++) {
      await page.click(away);
      await page.eval(frames);
    }
    await page.button('Move to…');
    await page.click(target.home);
    await page.eval(frames);
    let back = null;
    for (let n = 0; n < 4 && !(back?.civ === me); n++) {
      await page.button('End turn');
      back = await reading(target.clan);
    }
    say(`return after the gap: ${JSON.stringify(back)}`);
    need(back?.civ === me, 'returning after a gap wins the clan: the gap reset nothing');
    need(page.errors().length === 0, `the page has no errors${page.errors().length ? `: ${page.errors().join('; ')}` : ''}`);
  } finally {
    await page.close();
  }
};

if (only !== 'front') await testsPart();
if (only !== 'tests') await frontPart();
if (failed) process.exit(1);
console.log(`ok: shots in ${out}`);
