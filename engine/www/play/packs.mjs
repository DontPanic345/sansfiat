// Pack animals and horsemen on the page: a staged game on a plains map of radius 8, its led civ (A) with an army of
// five warriors on its capital, animals in its store and a clan that keeps a herd. The army's `Pack animals: off`,
// pressed and a turn ended, draws a ring of more tiles than the civ's; pressed again, the civ's again. Raise…
// makes a horseman from the herding clan, whose Herd row says what its animals carry; marched with the warriors he
// goes twice as far. On a map with no
// room for a herd the horsemen option stays greyed with its reason, turns later too.
// Writes packs-*.png to --out.   node www/play/packs.mjs [--out DIR]
import { mkdirSync, mkdtempSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { open } from '../play.mjs';
import { grid, marks, plains, stage } from '../play-stage.mjs';

const args = process.argv.slice(2);
const at = args.indexOf('--out');
const out = resolve(at >= 0 ? args[at + 1] : mkdtempSync(join(tmpdir(), 'play-packs-')));
mkdirSync(out, { recursive: true });

let failed = false;
const fail = (msg) => {
  console.error(`packs: ${msg}`);
  failed = true;
};
const need = (ok, msg) => {
  if (!ok) fail(msg);
  else console.log(`ok      ${msg}`);
};
const frames = 'new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))';

const R = 8;
const HERDER = [[-4, 2], [-5, 2], [-3, 1], [-5, 3], [-4, 3], [-3, 2], [-4, 1], [-6, 3], [-6, 4], [-5, 4]];
const MARKS = { A: [-4, 0], B: [4, 0], M: [3, 0], ...Object.fromEntries(HERDER.map((t, i) => [String.fromCharCode(97 + i), t])) };
const spec = {
  map: plains(R),
  marks: marks(R, MARKS),
  civs: [{ mark: 'A' }, { mark: 'B' }],
  people: 12,
  lead: 0,
  armies: [{ civ: 0, at: { mark: 'A' }, people: 5 }],
  stores: [{ civ: 0, food: 200, animals: 10, everyTurn: true }],
  // Grain on the herder's tiles, so it eats and has food to take to its festival.
  food: HERDER.map((_, i) => ({ at: { mark: String.fromCharCode(97 + i) }, good: 1, amount: 60 })),
  clans: [{ home: { mark: 'a' }, tiles: HERDER.map((_, i) => ({ mark: String.fromCharCode(97 + i) })), people: 8, civ: 0, market: 0, herds: 0.6 }],
};

// No herd can be kept: each capital has one grazing tile beside it and mountains round them, fewer than a herd
// needs, so no clan takes herding up as the turns pass.
const PENNED = [MARKS.A, [-3, 0], MARKS.B, [3, 0]];
const herdless = {
  map: grid(R, (q, r) => (PENNED.some(([a, b]) => a === q && b === r) ? '.' : '^')),
  marks: marks(R, { A: MARKS.A, B: MARKS.B, x: PENNED[1], y: PENNED[3] }),
  civs: [{ mark: 'A' }, { mark: 'B' }],
  people: 12,
  lead: 0,
  stores: [{ civ: 0, food: 200, everyTurn: true }],
  food: PENNED.map(([q, r]) => ({ at: { mark: q < 0 ? (q === -4 ? 'A' : 'x') : q === 4 ? 'B' : 'y' }, good: 1, amount: 900 })),
};

/** Selects `key`, a click on its tile moving through the stack there. */
async function selectKey(page, key, i) {
  for (let n = 0; n < 12; n++) {
    if ((await page.data()).selected === key) return;
    await page.click(i);
    await page.eval(frames);
  }
  throw new Error(`clicking tile ${i} never selected ${key}`);
}
const number = async (page, label) => (await page.panel())?.numbers.find((n) => n.label === label)?.value ?? null;
const button = async (page, label) => (await page.panel())?.buttons.find((b) => b.label === label) ?? null;
/** The tiles of the drawn ring. */
const ringTiles = (page) => page.eval('[...game.map.ring.shares.values()].filter((s) => s < 1).length');

const page = await open('');
try {
  await stage(page, spec);
  const me = await page.eval('game.view().player');
  const cap = await page.eval(`game.view().civs[${me}].capital`);
  const civKey = `civ:${me}`;
  const units = () => page.eval(`Object.values(game.view().units).filter((u) => u.civ === ${me} && u.kind === 'camp')`);
  const foot = (await units())[0];
  const footKey = `unit:${foot.id}`;

  await selectKey(page, civKey, cap);
  const bare = await ringTiles(page);
  await selectKey(page, footKey, cap);
  need((await ringTiles(page)) === bare, `a bare army's ring is its civ's, ${bare} tiles`);
  need((await number(page, 'Pack animals')) === 'none', 'its Pack animals row reads none');

  await page.button('Pack animals: off');
  need((await button(page, 'Pack animals: on')) != null, 'the switch reads on');
  await page.button('End turn');
  await selectKey(page, footKey, cap);
  const laden = await ringTiles(page);
  const row = await number(page, 'Pack animals');
  need(/^\d\.\d of \d+(\.\d+)?, save \d+\.\d days a turn, take \d+\.\d$/.test(row), `its Pack animals row reads "${row}"`);
  need(laden > bare, `with animals its ring has ${laden} tiles, more than the civ's ${bare}`);
  need(await page.eval("[...document.querySelectorAll('#feed li')].some((l) => l.textContent.includes('takes pack animals'))"), 'the feed says the army takes pack animals');
  await page.eval(frames);
  need(await page.eval(`game.map.stats.labels.find((l) => l.unit === ${foot.id})?.beast === true`), 'the map draws a beast beside it');
  await page.eval(`(() => { document.getElementById('tip').hidden = true; game.map.centreOn(${cap}, { minK: 14 }); })()`);
  await page.eval(frames);
  await page.shot(join(out, 'packs-wide.png'), 1);
  await selectKey(page, civKey, cap);
  need((await ringTiles(page)) === bare, `the civ's ring is still ${bare} tiles`);

  await selectKey(page, footKey, cap);
  await page.button('Pack animals: on');
  await page.button('End turn');
  await selectKey(page, footKey, cap);
  need((await ringTiles(page)) === bare && (await number(page, 'Pack animals')) === 'none', `sent home, its ring is ${await ringTiles(page)} tiles again`);
  await page.shot(join(out, 'packs-bare.png'), 1);

  // A herding clan says what its animals carry, and gives a horseman.
  const herder = await page.eval(`(() => { const [id, k] = Object.entries(game.view().clans).find(([, k]) => k.herd) ?? []; return id ? { id: +id, home: k.home, herd: k.herd } : null; })()`);
  need(!!herder, 'a clan keeps a herd');
  await selectKey(page, `clan:${herder.id}`, herder.home);
  const herdRow = await number(page, 'Herd');
  need(/its animals carry \d+\.\d of the \d+\.\d food it takes to its festival/.test(herdRow), `its Herd row reads "${herdRow}"`);

  await selectKey(page, civKey, cap);
  const offer = await page.stepper('Raise…', { n: 1, option: 'horsemen', go: true });
  need(offer.go === true, `Raise… makes a horseman${offer.go ? '' : ` (${JSON.stringify(offer)})`}`);
  const riders = (await units()).find((u) => u.stack[2] >= 1);
  need(!!riders, 'the civ has a horse party');
  await selectKey(page, `unit:${riders.id}`, riders.tile);
  need((await number(page, 'Horsemen')) === '1', 'its panel counts 1 horseman');
  need((await number(page, 'March')) === 'two days’ walk a turn', `its March row reads "${await number(page, 'March')}"`);
  need(await page.eval("[...document.querySelectorAll('#feed li')].some((l) => l.textContent.includes('raises horsemen'))"), 'the feed says horsemen are raised');
  await page.eval(frames);
  const label = await page.eval(`game.map.stats.labels.find((l) => l.unit === ${riders.id})`);
  need(label?.horse === true && label.label === '0+0+1.0', `the map draws a horse's head and "${label?.label}"`);

  // Both sent to the far end of the plain: the horseman is further along after a turn.
  const far = await page.eval('game.map.at(3, 0)');
  for (const u of [foot, riders]) {
    await selectKey(page, `unit:${u.id}`, (await units()).find((x) => x.id === u.id).tile);
    await page.command(far);
  }
  await page.button('End turn');
  const gone = await page.eval(`(() => { const L = game.layout(), v = game.view(); const d = (a, b) => Math.max(Math.abs(L.q[a] - L.q[b]), Math.abs(L.r[a] - L.r[b]), Math.abs(L.q[a] + L.r[a] - L.q[b] - L.r[b]));
    return [${foot.id}, ${riders.id}].map((id) => d(${cap}, v.units[id].tile)); })()`);
  need(gone[0] > 0 && gone[1] >= 2 * gone[0], `in a turn the warriors go ${gone[0]} tiles and the horseman ${gone[1]}`);
  await page.eval(`(() => { document.getElementById('tip').hidden = true; game.map.centreOn(${cap}, { minK: 14 }); })()`);
  await page.eval(frames);
  await page.shot(join(out, 'packs-riders.png'), 1);

  // No herd: greyed with the engine's reason, and still so turns later.
  await stage(page, herdless);
  const civ = await page.eval('game.view().player');
  const home = await page.eval(`game.view().civs[${civ}].capital`);
  for (const turns of [0, 5]) {
    for (let k = 0; k < turns; k++) await page.button('End turn');
    await selectKey(page, `civ:${civ}`, home);
    const refused = await page.stepper('Raise…', { n: 1, option: 'horsemen' });
    need(refused.go === false && refused.title === 'none of your clans keeps a herd', `with no herd, after ${turns} turns, horsemen are greyed: "${refused.title}"`);
  }
  need(page.errors().length === 0, `the page has no errors${page.errors().length ? `: ${page.errors().join('; ')}` : ''}`);
} catch (e) {
  fail(e.stack ?? String(e));
} finally {
  await page.close();
}
process.exitCode = failed ? 1 : 0;
