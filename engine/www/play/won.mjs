// A clan won by an army (#638, the views): Red (led, west) has an army three tiles from an unaligned clan U and a Blue
// clan X beyond it, a scout on another unaligned clan S, and a Blue army on a third unaligned clan T's home.
// The page is pressed as a player: the army is selected, Move to… the unaligned clan, turns end, and the clan panel, the
// feed and `game.inspect` say U is Red's; then Move to… Blue's clan X: one turn frees it (the panel says so, `inspect`
// gives `civ: null, freed: Red`), the next makes it Red's. The scout on S wins nothing, and T, with Red's army and Blue's both
// on it, stays unaligned. Grain lies on every tile, so the armies are fed on the march.
// Exits non-zero when any of these is missing.   node www/play/won.mjs [--out DIR]
import { mkdirSync, mkdtempSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { open } from '../play.mjs';
import { grid, marks, stage } from '../play-stage.mjs';

const args = process.argv.slice(2);
const at = args.indexOf('--out');
const out = resolve(at >= 0 ? args[at + 1] : mkdtempSync(join(tmpdir(), 'play-won-')));
mkdirSync(out, { recursive: true });

const R = 9;
const edge = (q, r) => Math.max(Math.abs(q), Math.abs(r), Math.abs(q + r)) === R;
const MARKS = { A: [-7, 0], B: [7, 0], a: [-5, 0], u: [-2, 0], x: [1, 0], s: [-4, 4], t: [0, -5] };
const ALL = [];
for (let q = -R; q <= R; q++) for (let r = -R; r <= R; r++) if (Math.max(Math.abs(q), Math.abs(r), Math.abs(q + r)) < R) ALL.push([q, r]);
const SPEC = {
  map: grid(R, (q, r) => (edge(q, r) ? '~' : '.')),
  marks: marks(R, MARKS),
  civs: [{ mark: 'A' }, { mark: 'B' }],
  people: 30,
  lead: 0,
  armies: [
    { civ: 0, at: { mark: 'a' }, people: 6 },
  ],
  scouts: [{ civ: 0, at: { mark: 's' }, pack: 0 }],
  clans: [
    { home: { mark: 'u' }, tiles: [{ mark: 'u' }], people: 6 },
    { home: { mark: 'x' }, tiles: [{ mark: 'x' }], people: 6, civ: 1 },
    { home: { mark: 's' }, tiles: [{ mark: 's' }], people: 6 },
    { home: { mark: 't' }, tiles: [{ mark: 't' }], people: 6 },
  ],
  stores: [{ civ: 0, food: 400 }, { civ: 1, food: 400 }],
  food: ALL.map(([q, r]) => ({ at: { tile: indexOf(q, r) }, good: 1, amount: 200 })),
};

/** The tile index of (q, r), as `map::index` numbers it: column by column, each from the top. */
function indexOf(q, r) {
  let i = 0;
  for (let c = -R; c < q; c++) i += 2 * R + 1 - Math.abs(c);
  return i + r - Math.max(-R, -q - R);
}

let failed = false;
const need = (ok, msg) => {
  if (!ok) {
    console.error(`won: ${msg}`);
    failed = true;
  } else console.log(`ok      ${msg}`);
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
  const me = await page.eval('game.view().player');
  const rival = await page.eval(`Object.values(game.view().civs).find((c) => c.id !== ${me}).id`);
  const tileOf = (q, r) => indexOf(q, r);
  const clanAt = (q, r) => page.eval(`Object.values(game.view().clans).filter((k) => k.home === ${tileOf(q, r)}).map((k) => k.id)`);
  const [U] = await clanAt(...MARKS.u);
  const [X] = await clanAt(...MARKS.x);
  const [S] = await clanAt(...MARKS.s);
  const [T] = await clanAt(...MARKS.t);
  const army = await page.eval(`Object.values(game.view().units).find((u) => u.civ === ${me} && u.kind === 'camp' && u.tile === ${tileOf(...MARKS.a)}).id`);
  const key = `unit:${army}`;
  /** The clan as `game.inspect` gives it (its own fields: civ, freed). */
  const inspect = (id) => page.eval(`game.inspect('#${id}').state`);
  const panel = async (id, home) => {
    await selectKey(page, `clan:${id}`, home);
    return page.panel();
  };
  const numberOf = (p, label) => p?.numbers.find((n) => n.label === label);
  const end = async () => {
    await page.button('End turn');
    await page.eval(frames);
  };

  // The three clans start unaligned, and X is Blue's.
  need((await inspect(U)).civ === null && (await inspect(S)).civ === null && (await inspect(T)).civ === null, 'U, S and T start unaligned');
  need((await inspect(X)).civ === rival, 'X starts Blue\'s');
  need((await panel(U, tileOf(...MARKS.u)))?.numbers.some((n) => n.label === 'Whose' && n.value === 'Nobody’s'), 'the panel says U is nobody\'s');

  // One turn: a scout on S's home wins nothing (the scout stands on it at the first turn's end).
  await end();
  need((await inspect(S)).civ === null, 'a scout on a clan\'s home wins nothing: S is unaligned');

  // March the army to U: select it, Move to…, click U's home, and end turns until U is Red's.
  await selectKey(page, key, tileOf(...MARKS.a));
  await page.button('Move to…');
  await page.click(tileOf(...MARKS.u));
  await page.eval(frames);
  need((await page.eval(`game.view().units[${army}].dest`)) === tileOf(...MARKS.u), 'Move to… sends the army to U\'s home');
  let won = null;
  for (let k = 0; k < 20 && won == null; k++) {
    await end();
    if ((await inspect(U)).civ === me) won = await page.eval('game.view().turn');
  }
  need(won != null, `the army wins U: inspect gives civ ${me} (turn ${won})`);
  const pu = await panel(U, tileOf(...MARKS.u));
  const whoseU = numberOf(pu, 'Whose')?.value ?? '';
  need(/^Yours: won by your army on turn \d+$/.test(whoseU), `the panel says "${whoseU}"`);
  need(numberOf(pu, 'Civ')?.tip?.length > 10, 'the Civ row\'s tooltip says the rule');
  const joined = await page.eval(`game.feed.items.find((it) => it.kind === 'clanJoined' && it.clan === ${U})`);
  need(joined && /won by .* army standing on its home/.test(joined.text), `the feed says "${joined?.text}"`);

  // On to X, Blue's: one turn on its home frees it, a second wins it.
  await selectKey(page, key, (await page.eval(`game.view().units[${army}].tile`)));
  await page.button('Move to…');
  await page.click(tileOf(...MARKS.x));
  await page.eval(frames);
  let freed = null;
  for (let k = 0; k < 20 && freed == null; k++) {
    await end();
    const c = await inspect(X);
    if (c.civ === null && c.freed === me) freed = await page.eval('game.view().turn');
  }
  need(freed != null, `one turn on X frees it: inspect gives civ null, freed ${me} (turn ${freed})`);
  const px = await panel(X, tileOf(...MARKS.x));
  const line = numberOf(px, 'Freed')?.value ?? '';
  need(/^Freed by you: one more turn with an army on its home makes it yours$/.test(line), `the panel says "${line}"`);
  need((numberOf(px, 'Whose')?.value ?? '') === 'Nobody’s', 'a freed clan is nobody\'s');
  const feedFreed = await page.eval(`game.feed.items.find((it) => it.kind === 'clanFreed' && it.clan === ${X})`);
  need(feedFreed && /freed from .* by .*'s army/.test(feedFreed.text), `the feed says "${feedFreed?.text}"`);
  const pale = await page.eval(`(() => { const k = game.view().clans[${X}]; return k.civ == null; })()`);
  need(pale, 'a freed clan is unaligned, so its cloth is the pale one');
  await page.shot?.(join(out, 'won-freed.png'));
  await end();
  const cx = await inspect(X);
  need(cx.civ === me && cx.freed == null, `the next turn makes X Red's (civ ${cx.civ}, freed ${cx.freed})`);
  const px2 = await panel(X, tileOf(...MARKS.x));
  need(/^Yours: won by your army on turn \d+$/.test(numberOf(px2, 'Whose')?.value ?? ''), `the panel says "${numberOf(px2, 'Whose')?.value}"`);
  need(!numberOf(px2, 'Freed'), 'the freed line is gone once it is Red\'s');

  // Two civs' armies on T's home: a fresh stage with T an island (neither army can leave it) with Red's and Blue's on it;
  // after a turn neither has won it.
  const island = (q, r) => Math.abs(q - MARKS.t[0]) + Math.abs(r - MARKS.t[1]) + Math.abs(q + r - MARKS.t[0] - MARKS.t[1]) === 2;
  await stage(page, { ...SPEC, map: grid(R, (q, r) => (edge(q, r) || island(q, r) ? '~' : '.')), armies: [{ civ: 0, at: { mark: 't' }, people: 6 }, { civ: 1, at: { mark: 't' }, people: 6 }] });
  const onT = await page.eval(`Object.values(game.view().units).filter((u) => u.kind === 'camp' && u.tile === ${tileOf(...MARKS.t)}).map((u) => u.civ)`);
  need(onT.length === 2 && onT.includes(me) && onT.includes(rival), 'a Red and a Blue army stand on T\'s home');
  await end();
  const ct = await inspect(T);
  need(ct.civ === null && ct.freed == null, `a Red and a Blue army on T's home: T is unaligned after the turn (civ ${ct.civ})`);
} catch (e) {
  console.error(`won: ${e.stack ?? e}`);
  failed = true;
} finally {
  page.close();
}
process.exit(failed ? 1 : 0);
