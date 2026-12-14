// A clan won by the army on its home (#638), on the page: a staged strip of plains, the planner off so Blue holds
// still. Red (led, west) raises a warrior at its capital, four steps from an unaligned clan at U, and Blue's clan
// lives at L beyond it. The page presses as a player: Raise… on the civ's panel, selects the army, Move to… U, ends turns until it stands there; the clan's panel
// says it is Red's, won by its army, the feed says so and `game.inspect` gives civ Red. Then Move to… L: after one
// turn the panel's freed line, the feed's ClanFreed and `inspect` give `civ: null, freed: Red`; after the second it
// is Red's. On the first turn Red's scout stands on clan V's home, and Red's staged army and Blue's stand on clan
// W's home: both stay unaligned (a stage gives a civ one army, so the marching one is raised). Exits non-zero on any miss; writes won-*.png to --out.
//   node www/play/won.mjs [--out DIR]
import { mkdirSync, mkdtempSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { open } from '../play.mjs';
import { grid, marks, stage } from '../play-stage.mjs';

const args = process.argv.slice(2);
const at = args.indexOf('--out');
const out = resolve(at >= 0 ? args[at + 1] : mkdtempSync(join(tmpdir(), 'play-won-')));
mkdirSync(out, { recursive: true });

const R = 7;
const land = (q, r) => r >= -1 && r <= 1 && q >= -6 && q <= 6 && Math.max(Math.abs(q), Math.abs(r), Math.abs(q + r)) < R;
const M = { A: [-5, 0], B: [5, 0], U: [-1, 0], L: [2, 0], V: [-1, -1], W: [3, 1] };
const mk = (mark) => ({ mark });
// Food on each clan's tile and the capitals, so nobody starves while the armies walk.
const feed = (mark) => [0, 1, 2, 3, 4].map((good) => ({ at: mk(mark), good, amount: 40 }));
const SPEC = {
  map: grid(R, (q, r) => (land(q, r) ? '.' : '~')),
  marks: marks(R, M),
  civs: [mk('A'), mk('B')],
  people: 12,
  lead: 0,
  ai: false,
  food: ['A', 'B', 'U', 'L', 'V', 'W'].flatMap(feed),
  armies: [
    { civ: 0, at: mk('W'), people: 6 }, // Red's army on W, beside Blue's
    { civ: 1, at: mk('W'), people: 6 }, // Blue's army on W
  ],
  scouts: [{ civ: 0, at: mk('V'), pack: 20 }],
  clans: [
    { home: mk('U'), tiles: [mk('U')], people: 6 }, // unaligned
    { home: mk('L'), tiles: [mk('L')], people: 6, civ: 1, market: 1 }, // Blue's
    { home: mk('V'), tiles: [mk('V')], people: 6 }, // unaligned, under Red's scout
    { home: mk('W'), tiles: [mk('W')], people: 6 }, // unaligned, under both civs' armies
  ],
  stores: [
    { civ: 0, food: 60 },
    { civ: 1, food: 60 },
  ],
};

let failed = false;
const fail = (msg) => {
  console.error(`won: ${msg}`);
  failed = true;
};
const need = (ok, msg) => {
  if (!ok) fail(msg);
  else console.log(`ok      ${msg}`);
};
const frames = 'new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))';

/** Clicks tile `i` until the selection is `key` (a click on a stack moves to its next thing). */
async function selectKey(page, key, i) {
  for (let n = 0; n < 12; n++) {
    if ((await page.data()).selected === key) return;
    await page.click(i);
    await page.eval(frames);
  }
  throw new Error(`clicking tile ${i} never selected ${key}`);
}

const page = await open('');
try {
  await stage(page, SPEC);
  const v0 = await page.eval('game.view()');
  const me = v0.player;
  const blue = Object.keys(v0.civs).map(Number).find((id) => id !== me);
  const tileOf = await page.eval(`(() => { const L = game.layout(), at = ${JSON.stringify(M)}, o = {};
    for (const [k, [q, r]] of Object.entries(at)) o[k] = L.q.findIndex((x, i) => x === q && L.r[i] === r);
    return o; })()`);
  const clanAt = (t) => Object.values(v0.clans).find((k) => k.home === t)?.id;
  const [U, Lc, V, W] = ['U', 'L', 'V', 'W'].map((m) => clanAt(tileOf[m]));
  need(U && Lc && V && W, `the stage: clans U ${U}, L ${Lc}, V ${V}, W ${W}`);
  need(v0.clans[Lc].civ === blue && v0.clans[U].civ == null, 'L is Blue’s and U unaligned at the start');

  const clan = (id) => page.eval(`game.inspect('#${id}')`);
  /** The clan's panel, selected by clicking its home. */
  const clanPanel = async (id, t) => {
    await selectKey(page, `clan:${id}`, t);
    return page.panel();
  };
  const civRow = (p) => p.numbers.find((n) => n.label === 'Civ');
  const freedRow = (p) => p.numbers.find((n) => n.label === 'Freed');
  const feedItem = (kind, id) => page.eval(`game.feed.items.findLast((it) => it.kind === '${kind}' && it.clan === ${id}) ?? null`);

  /** Selects the army, presses Move to… and clicks `t`; ends turns until it stands on `t` (at most `turns`). */
  const march = async (t, first = async () => {}, turns = 12) => {
    const from = await page.eval(`game.view().units[${army}].tile`);
    await selectKey(page, `unit:${army}`, from);
    await page.button('Move to…');
    await page.click(t);
    await page.eval(frames);
    need((await page.eval(`game.view().units[${army}].dest`)) === t || from === t, `Move to… sends army ${army} to tile ${t}`);
    for (let k = 0; k < turns; k++) {
      await page.button('End turn');
      if (k === 0) await first();
      if ((await page.eval(`game.view().units[${army}]?.tile`)) === t) return true;
    }
    return false;
  };

  // Raise one warrior at the capital through the civ's panel: the army that marches.
  const cap = v0.civs[me].capital;
  await selectKey(page, `civ:${me}`, cap);
  const raised = await page.stepper('Raise…', { n: 1, option: 'warriors', go: true });
  need(raised.go === true, `the civ's Raise… raises a warrior${raised.go ? '' : ` (greyed: ${raised.title})`}`);
  await page.eval(frames);
  const army = await page.eval(`Object.values(game.view().units).find((u) => u.civ === ${me} && u.kind === 'camp' && u.tile === ${cap})?.id ?? null`);
  need(army != null, `a new army ${army} stands at the capital`);
  if (army == null) throw new Error('no army was raised');

  // The first turn: Red's scout on V, and Red's and Blue's armies on W, win nobody.
  const firstTurn = async () => {
    const vs = await clan(V);
    need(vs.civ === null, `the scout on V's home wins nobody: clan ${V} is ${vs.civ ?? 'unaligned'}`);
    const onW = await page.eval(`Object.values(game.view().units).filter((u) => u.kind === 'camp' && u.tile === ${tileOf.W}).map((u) => u.civ)`);
    need(onW.includes(me) && onW.includes(blue), `Red's and Blue's armies both stand on W (${onW.join(', ')})`);
    const ws = await clan(W);
    need(ws.civ === null, `two civs' armies on W's home win nobody: clan ${W} is ${ws.civ ?? 'unaligned'}`);
    const pw = await clanPanel(W, tileOf.W);
    need(civRow(pw)?.value === 'None', `W's panel says Civ "${civRow(pw)?.value}"`);
  };
  const arrivedU = await march(tileOf.U, firstTurn);
  need(arrivedU, `Red's army stands on U's home on turn ${await page.eval('game.view().turn')}`);

  // U: Red's the turn the army stands there, on the panel, in the feed and in inspect.
  const us = await clan(U);
  need(us.civ === me && us.freed === null, `inspect gives clan ${U} civ ${us.civ}, freed ${us.freed}`);
  let p = await clanPanel(U, tileOf.U);
  need(/^Red \(yours\): won by your army on turn \d+$/.test(civRow(p)?.value ?? ''), `U's panel: Civ "${civRow(p)?.value}"`);
  need(/army that ends its turn alone on a clan’s home wins it/.test(civRow(p)?.tip ?? ''), `the Civ row's tooltip gives the rule ("${civRow(p)?.tip}")`);
  const joined = await feedItem('clanJoined', U);
  need(joined?.text?.includes('won by Red\'s army standing on its home'), `the feed: "${joined?.text}"`);
  await page.shot(join(out, 'won-joined.png'), 1);

  // L, Blue's: the first turn on it frees it; the second makes it Red's.
  const before = await page.eval('game.view().turn');
  const arrivedL = await march(tileOf.L);
  need(arrivedL, `Red's army stands on L's home after ${(await page.eval('game.view().turn')) - before} turns`);
  const ls = await clan(Lc);
  need(ls.civ === null && ls.freed === me, `after the first turn inspect gives clan ${Lc} civ ${ls.civ}, freed ${ls.freed}`);
  p = await clanPanel(Lc, tileOf.L);
  need(civRow(p)?.value === 'None', `L's panel: Civ "${civRow(p)?.value}"`);
  need(freedRow(p)?.value === 'Freed by you: one more turn with an army on its home makes it yours', `L's panel: "${freedRow(p)?.value}"`);
  const freed = await feedItem('clanFreed', Lc);
  need(freed?.text?.includes('one more turn makes it Red\'s'), `the feed: "${freed?.text}"`);
  // The map adds no mark (spec D-8): a freed clan is unaligned, so its cloth is the pale.
  const cloth = await page.eval(`(() => { game.map.drawNow(); return game.map.clanProbe().find((p) => p.clan === ${Lc}) ?? null; })()`);
  need(cloth && cloth.civ == null && cloth.nearest === 'none', `the freed clan's cloth is the pale of no civ (${cloth ? `${cloth.civ ?? 'none'}→${cloth.nearest}` : 'not drawn'})`);
  await page.shot(join(out, 'won-freed.png'), 1);

  await page.button('End turn');
  const ls2 = await clan(Lc);
  need(ls2.civ === me && ls2.freed === null, `after the second turn inspect gives clan ${Lc} civ ${ls2.civ}, freed ${ls2.freed}`);
  p = await clanPanel(Lc, tileOf.L);
  need(/^Red \(yours\): won by your army on turn \d+$/.test(civRow(p)?.value ?? '') && !freedRow(p), `L's panel: Civ "${civRow(p)?.value}", no freed line`);
  const won = await feedItem('clanJoined', Lc);
  need(won?.text?.includes('won by Red\'s army standing on its home'), `the feed: "${won?.text}"`);
  const us2 = await clan(U);
  need(us2.civ === me, `clan ${U} stays Red's with the army gone (${us2.civ})`);

  for (const e of page.errors()) fail(`page error: ${e}`);
  console.log(JSON.stringify({ U, L: Lc, V, W, army, turn: await page.eval('game.view().turn') }));
} finally {
  await page.close();
}
process.exit(failed ? 1 : 0);
