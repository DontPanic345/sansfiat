// Winning clans by standing on them (#700): a staged game of radius 6, the led civ (A, west) with an army of three
// warriors at G, an unaligned clan at U beside it and a rival's clan at V beyond. The rival (B, east) lives across a
// strait no army walks over, so its AI's armies can't reach U or V. The page marches the army by Move to… onto U and ends the turn: the clan is the
// led civ's (game.inspect, its panel's Civ, the feed). It marches on to V: the first turn frees it (its civ null, the
// civ that freed it in game.inspect, its panel's "One more turn makes it yours"), the second makes it the led civ's,
// and U stays the led civ's after the army has left. The control is the same stage with no order: U stays unaligned and
// V the rival's. Exits non-zero when any of these is missing; writes stand-*.png to --out.
//   node www/play/stand.mjs [--out DIR]
import { mkdirSync, mkdtempSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { open } from '../play.mjs';
import { grid, marks, stage } from '../play-stage.mjs';

const args = process.argv.slice(2);
const at = args.indexOf('--out');
const out = resolve(at >= 0 ? args[at + 1] : mkdtempSync(join(tmpdir(), 'play-stand-')));
mkdirSync(out, { recursive: true });

const R = 6;
const SPEC = {
  // A strait at q = 2 keeps the rival's armies on its own side.
  map: grid(R, (q, r) => (Math.max(Math.abs(q), Math.abs(r), Math.abs(q + r)) === R || q === 2 ? '~' : '.')),
  marks: marks(R, { A: [-4, 0], B: [4, 0], G: [-2, 0], U: [-1, 0], V: [0, 1] }),
  civs: [{ mark: 'A' }, { mark: 'B' }],
  people: 20,
  lead: 0,
  armies: [{ civ: 0, at: { mark: 'G' }, people: 3 }],
  clans: [
    { home: { mark: 'U' }, tiles: [{ mark: 'U' }], people: 6 },
    { home: { mark: 'V' }, tiles: [{ mark: 'V' }], people: 6, civ: 1 },
  ],
  stores: [
    { civ: 0, food: 60 },
    { civ: 1, food: 60 },
  ],
  // Grain on every tile, so nobody starves or moves on.
  food: Array.from({ length: 3 * R * (R + 1) + 1 }, (_, tile) => ({ at: { tile }, good: 1, amount: 200 })),
};

let failed = false;
const need = (ok, msg) => {
  if (!ok) {
    console.error(`stand: ${msg}`);
    failed = true;
  } else console.log(`ok      ${msg}`);
};

const page = await open('');
try {
  // The control: the same stage, three turns and no order.
  await stage(page, SPEC);
  const tileOf = (q, r) => page.eval(`game.map.at(${q}, ${r})`);
  const [U, V, G] = [await tileOf(-1, 0), await tileOf(0, 1), await tileOf(-2, 0)];
  const clanAt = (t) => page.eval(`Object.values(game.view().clans).find((k) => k.home === ${t})?.id`);
  const civOf = async (t) => (await page.eval(`game.inspect('#${await clanAt(t)}')`)).state.civ;
  const [me, rival] = await page.eval('(() => { const v = game.view(); return [v.player, Object.keys(v.civs).map(Number).find((c) => c !== v.player)]; })()');
  for (let n = 0; n < 3; n++) await page.button('End turn');
  need((await civOf(U)) == null && (await civOf(V)) === rival, `control: with no order, U stays unaligned and V the rival's after 3 turns`);

  // The game: the army marches onto U.
  await stage(page, SPEC);
  const name = await page.eval(`game.view().civs[${me}].name`);
  await page.select(G, 'unit');
  await page.button('Move to…');
  await page.click(U);
  await page.button('End turn');
  const army = await page.eval(`Object.values(game.view().units).find((u) => u.civ === ${me} && u.kind === 'camp')`);
  need(army.home === U, `the army stands on U (${army.home} = ${U})`);
  const u = await clanAt(U);
  need((await civOf(U)) === me, `one turn on U makes clan ${u} ${name}'s (game.inspect)`);
  const feed = await page.eval('game.feed.items.map((f) => f.text)');
  need(feed.some((t) => t.includes(`Clan ${u} joins ${name}: ${name}'s army stands on its home`)), `the feed says the army won it`);
  await page.select(U, 'clan');
  let p = await page.panel();
  const civRow = (p) => p.numbers.find((n) => n.label === 'Civ');
  need(civRow(p)?.value === name, `clan ${u}'s panel names its civ: ${civRow(p)?.value}`);
  await page.shot(join(out, 'stand-won.png'));

  // On to V, the rival's clan: the first turn frees it.
  await page.select(U, 'unit');
  await page.button('Move to…');
  await page.click(V);
  await page.button('End turn');
  const v = await clanAt(V);
  const freed = await page.eval(`game.inspect('#${v}')`);
  need(freed.state.civ == null && freed.state.freed?.by === me && freed.state.freed?.from === rival, `the first turn on V frees clan ${v}, and game.inspect says by whom and from whom: ${JSON.stringify(freed.state.freed)}`);
  await page.select(V, 'clan');
  p = await page.panel();
  const next = p.numbers.find((n) => n.label === 'Next turn');
  need(next?.value === 'One more turn makes it yours', `its panel says one more turn makes it yours: ${next?.value}`);
  need(civRow(p)?.value.startsWith('None · freed by'), `and its Civ row who freed it: ${civRow(p)?.value}`);
  await page.shot(join(out, 'stand-freed.png'));

  // The second turn makes it the led civ's; U stays the led civ's with the army gone.
  await page.button('End turn');
  need((await civOf(V)) === me, `the second turn makes clan ${v} ${name}'s`);
  need((await civOf(U)) === me, `clan ${u} stays ${name}'s after the army left`);
  await page.select(V, 'clan');
  p = await page.panel();
  need(civRow(p)?.value === name && !p.numbers.some((n) => n.label === 'Next turn'), `its panel names ${name}, with no Next turn line`);
} finally {
  await page.close();
}
if (failed) process.exit(1);
