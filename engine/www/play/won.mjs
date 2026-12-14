// A clan is won by an army that stands on its home, on the page: the led civ (Red) sends an army with Move to… to an
// unaligned clan (won at the turn's end), then to a Blue clan (freed, then Red's one turn on), and the clan panel, the
// feed and `game.inspect` say so. A Red scout on a clan's home, and a Red and a Blue army on one home, win nothing.
// Exits non-zero on any miss.   node www/play/won.mjs [--out DIR]
import { mkdirSync, mkdtempSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { open } from '../play.mjs';
import { grid, marks, stage } from '../play-stage.mjs';

const args = process.argv.slice(2);
const at = args.indexOf('--out');
const out = resolve(at >= 0 ? args[at + 1] : mkdtempSync(join(tmpdir(), 'play-won-')));
mkdirSync(out, { recursive: true });

const R = 8;
const P = { A: [-6, 0], a: [-5, 1], B: [6, 0], c: [-1, 0], v: [2, 0], x: [-3, -3] };
const clan = (m, extra = {}) => ({ home: { mark: m }, tiles: [{ mark: m }], people: 6, ...extra });
const SPEC = {
  map: grid(R, (q, r) => (Math.max(Math.abs(q), Math.abs(r), Math.abs(q + r)) === R ? '~' : '.')),
  marks: marks(R, P),
  civs: [{ mark: 'A' }, { mark: 'B' }],
  people: 40,
  lead: 0,
  clans: [clan('c'), clan('v', { civ: 1, market: 1 }), clan('x')],
  armies: [
    { civ: 0, at: { mark: 'a' }, people: 14 },
    { civ: 1, at: { mark: 'v' }, people: 6 },
  ],
  scouts: [{ civ: 0, at: { mark: 'x' }, pack: 30 }],
  stores: [{ civ: 0, food: 400 }, { civ: 1, food: 60 }],
  food: Array.from({ length: 3 * R * (R + 1) + 1 }, (_, tile) => ({ at: { tile }, good: 1, amount: 200 })),
};
let failed = false;
const need = (ok, msg) => {
  if (!ok) {
    console.error(`won: ${msg}`);
    failed = true;
  } else console.log(`ok      ${msg}`);
};
const frames = 'new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))';

const page = await open('');
try {
  await stage(page, SPEC);
  const me = await page.eval('game.view().player');
  const tileOf = (m) => page.eval(`(() => { const L = game.layout(); const [q, r] = ${JSON.stringify(P[m])};
    return [...Array(L.q.length).keys()].find((i) => L.q[i] === q && L.r[i] === r); })()`);
  const tc = await tileOf('c'), tv = await tileOf('v'), tx = await tileOf('x');
  const tA = await tileOf('a');
  const clanAt = (t) => page.eval(`Object.values(game.view().clans).find((k) => k.home === ${t}).id`);
  const kc = await clanAt(tc), kv = await clanAt(tv), kx = await clanAt(tx);
  const civOf = (k) => page.eval(`game.inspect('#${k}').state.civ`);
  // Red's capital needs a guard, or Blue's army walks in: raise one warrior army there through the civ's panel.
  const cap = await page.eval(`game.view().civs[${me}].capital`);
  const selectCap = async () => {
    for (let n = 0; n < 12 && (await page.data()).selected !== `civ:${me}`; n++) {
      await page.click(cap);
      await page.eval(frames);
    }
  };
  await selectCap();
  for (let k = 0; k < 12 && (await page.eval(`game.view().civs[${me}].gift`)) > 0; k++) await page.button('Gift −1');
  for (let k = 0; k < 6; k++) {
    await selectCap();
    await page.stepper('Raise…', { n: 1, option: 'warriors', go: true });
    await page.eval(frames);
  }
  const army = await page.eval(`Object.values(game.view().units).find((u) => u.civ === ${me} && u.kind === 'camp' && u.tile === ${tA}).id`);
  const armyTile = () => page.eval(`game.view().units[${army}].tile`);
  const turn = () => page.eval('game.view().turn');
  const feedHas = (kind, k) => page.eval(`game.feed.items.some((i) => i.kind === '${kind}' && i.clan === ${k})`);

  const select = async () => {
    for (let n = 0; n < 12 && (await page.data()).selected !== `unit:${army}`; n++) {
      await page.click(await armyTile());
      await page.eval(frames);
    }
    return (await page.data()).selected === `unit:${army}`;
  };
  const sendTo = async (t) => {
    await select();
    await page.button('Move to…');
    await page.click(t);
    await page.eval(frames);
    return page.eval(`game.view().units[${army}].dest === ${t}`);
  };

  // The army goes to the unaligned clan c.
  need(await sendTo(tc), `Move to… sends the army to the unaligned clan ${kc}`);
  need((await civOf(kc)) == null, `clan ${kc} starts unaligned`);
  await page.button('End turn');
  need((await civOf(kx)) == null, `a scout on clan ${kx}'s home wins nothing`);
  for (let n = 0; n < 8 && (await armyTile()) !== tc; n++) await page.button('End turn');
  need((await armyTile()) === tc, `the army reaches clan ${kc}'s home (turn ${await turn()})`);
  need((await civOf(kc)) === me, `an army ending a turn on clan ${kc}'s home wins it: inspect says civ ${await civOf(kc)}`);
  need(await feedHas('clanJoined', kc), 'the feed says clan joined, by army');
  const joined = await page.eval(`game.feed.items.find((i) => i.kind === 'clanJoined' && i.clan === ${kc})?.text ?? ''`);
  need(/army/.test(joined), `its words name the army ("${joined}")`);
  for (let n = 0; n < 12 && (await page.data()).selected !== `clan:${kc}`; n++) {
    await page.click(tc);
    await page.eval(frames);
  }
  let p = await page.panel();
  const civRow = p?.numbers.find((n) => n.label === 'Civ');
  need(/won by your army on turn \d+/.test(civRow?.tip ?? ''), `the clan panel says why it is yours ("${civRow?.tip}")`);

  // On to Blue's clan v, where Blue's army may still stand: while it does, the clan stays Blue's; once Red's army
  // stands alone on it, the clan is freed at that turn's end and Red's one turn on.
  need(await sendTo(tv), `Move to… sends the army to Blue's clan ${kv}`);
  for (let n = 0; n < 8 && (await armyTile()) !== tv; n++) await page.button('End turn');
  need((await armyTile()) === tv, `the army reaches clan ${kv}'s home (turn ${await turn()})`);
  const blue = () => page.eval(`Object.values(game.view().units).some((u) => u.civ !== ${me} && u.kind === 'camp' && u.tile === ${tv} && u.people > 0)`);
  if (await blue()) {
    need((await page.eval(`game.inspect('#${kv}').state.civ`)) !== me, `a Red and a Blue army on clan ${kv}'s home win nothing`);
    for (let n = 0; n < 12 && (await blue()); n++) await page.button('End turn');
  }
  const freed = await page.eval(`game.inspect('#${kv}').state`);
  need(!(await blue()) && freed.civ == null && freed.freed === me, `clan ${kv} is freed once Red's army stands alone: inspect gives civ ${freed.civ}, freed ${freed.freed}`);
  need(await feedHas('clanFreed', kv), 'the feed says the clan is freed');
  for (let n = 0; n < 12 && (await page.data()).selected !== `clan:${kv}`; n++) {
    await page.click(tv);
    await page.eval(frames);
  }
  p = await page.panel();
  const row = p?.numbers.find((n) => n.label === 'Freed');
  need(/by you/.test(row?.value ?? '') && /one more turn/.test(row?.value ?? ''), `the panel's freed line ("${row?.value}")`);
  await page.shot(join(out, 'won-freed.png'), 1);
  await page.button('End turn');
  need((await civOf(kv)) === me, `one more turn makes clan ${kv} Red's`);
  need((await page.eval(`game.inspect('#${kv}').state.freed`)) == null, 'its freed mark is cleared');
  need((await civOf(kx)) == null, `the scout's clan ${kx} is still unaligned`);
} catch (e) {
  console.error(`won: ${e.stack ?? e}`);
  failed = true;
} finally {
  await page.close();
}
process.exit(failed ? 1 : 0);
