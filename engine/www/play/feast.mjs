// Beer and the feast on the page: a settled clan brews and its panel says so; with `Beer −1` pressed to 0 no
// feast is named and the clan stays away; with `Beer +1` the feed names the feast, the civ's Feast row says who
// drank (and, with the beer stopped again, that its clans miss it), the map marks the festival, its panel has a Feast row, and the clan that comes says it walks there.
// Exits non-zero when any of these is missing.   node www/play/feast.mjs [--out DIR]
import { mkdirSync, mkdtempSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { open } from '../play.mjs';
import { grid, marks, stage } from '../play-stage.mjs';

const args = process.argv.slice(2);
const at = args.indexOf('--out');
const out = resolve(at >= 0 ? args[at + 1] : mkdtempSync(join(tmpdir(), 'play-feast-')));
mkdirSync(out, { recursive: true });

let failed = false;
const need = (ok, msg) => {
  console[ok ? 'log' : 'error'](`${ok ? 'ok      ' : 'feast: '}${msg}`);
  if (!ok) failed = true;
};
const row = async (page, label) => (await page.panel())?.numbers.find((n) => n.label === label) ?? null;

// A radius-7 plain: the led civ's capital at A, a settled brewer at w beside it, a clan of no civ at u four steps
// east, and a rival across a strait, so no army reaches the capital.
const food = (mark, amount) => [0, 1, 2, 3, 4].map((good) => ({ at: { mark }, good, amount }));
const STAGE = {
  map: grid(7, (q, r) => (q === 3 || Math.max(Math.abs(q), Math.abs(r), Math.abs(q + r)) === 7 ? '~' : '.')),
  marks: marks(7, { A: [-4, 0], w: [-4, 2], u: [0, 0], B: [5, 0], s: [0, -5] }),
  civs: [{ mark: 'A' }, { mark: 'B' }],
  people: 8,
  lead: 0,
  food: [...food('A', 40), ...food('B', 40), ...food('w', 40), ...food('u', 8)],
  clans: [
    { home: { mark: 'w' }, tiles: [{ mark: 'w' }], people: 5, civ: 0, market: 0, fields: 0.5, settled: true },
    { home: { mark: 'u' }, tiles: [{ mark: 'u' }], people: 6 },
  ],
  stores: [{ civ: 0, food: 80, beer: 20 }],
};

const page = await open('');
try {
  await stage(page, STAGE);
  const me = await page.eval('game.view().player');
  const civ = () => page.eval(`game.view().civs[${me}]`);
  const cap = (await civ()).capital;
  const market = (await civ()).market;
  const clan = (mark) => page.eval(`(() => { const t = game.map.at(${mark[0]}, ${mark[1]}); return Object.values(game.view().clans).find((k) => k.home === t)?.id; })()`);
  const brewer = await clan([-4, 2]);
  const far = await clan([0, 0]);
  const walks = () => page.eval(`game.view().clans[${far}].market`);
  const feasts = () => page.eval(`[...document.querySelectorAll('#feed li[data-kind="feastHeld"]')].map((l) => l.textContent.trim())`);

  await page.select(cap, 'civ');
  for (let i = 0; i < 4; i++) await page.button('Beer −1');
  need((await civ()).beer === 0, 'Beer −1 takes the beer gift to 0');
  need((await page.panel()).buttons.some((b) => b.label === 'Beer −1' && b.disabled && /zero/.test(b.title)), 'at 0 it is greyed with the reason');
  for (let i = 0; i < 2; i++) await page.button('End turn');
  need((await feasts()).length === 0, 'with no beer given the feed names no feast');
  need((await walks()) !== market, 'and the clan stays away');
  const off = await row(page, 'Feast');
  need(/no feast, as the beer gift is 0/.test(off?.value ?? ''), `the Feast row says why (${off?.value})`);

  const beerRow = await row(page, 'Beer');
  const tip = beerRow && (await page.eval(`[...document.querySelectorAll('.num')].find((n) => n.firstElementChild?.textContent.trim() === 'Beer')?.title`));
  need(!!beerRow && +beerRow.value > 0, `the civ has a Beer row above 0 (${beerRow?.value})`);
  need(/feast/.test(tip ?? '') && /spoils fast/.test(tip ?? '') && /spoiled \d/.test(tip ?? ''), `its tooltip says what it is for and what spoiled (${tip})`);

  await page.select((await page.eval(`game.view().clans[${brewer}].home`)), 'clan');
  const brews = await row(page, 'Brews');
  need(/^\d+\.\d beer from \d+\.\d grain · \d+\.\d days$/.test(brews?.value ?? ''), `the brewer has a Brews row (${brews?.value})`);
  await page.select((await page.eval(`game.view().clans[${far}].home`)), 'clan');
  need(!(await row(page, 'Brews')), 'a gathering clan has none');

  await page.select(cap, 'civ');
  for (let i = 0; i < 4; i++) await page.button('Beer +1');
  need((await civ()).beer === 4, 'Beer +1 raises the gift');
  let turns = 0;
  while (turns < 8 && (await walks()) !== market) {
    await page.button('End turn');
    turns++;
  }
  const said = await feasts();
  need(said.some((t) => /holds a feast at .* drinks? its beer/.test(t)), `the feed names the feast (${said[0]})`);
  need((await walks()) === market, `the clan walks to the capital's market within ${turns} turns`);
  const feast = await row(page, 'Feast');
  need(/beer a turn, last turn gave \d+\.\d at the capital · \d+ clans? drank/.test(feast?.value ?? ''), `the Feast row says who drank (${feast?.value})`);
  const tile = await page.eval(`game.view().markets[${market}].tile`);
  need((await page.eval(`game.view().markets[${market}].feast`)) > 0.02 && (await page.eval("game.map.on.feasts")), 'the festival has a feast the map marks');
  await page.shot(join(out, 'feast.png'), 1);

  await page.select(tile, 'festival');
  const at346 = await row(page, 'Feast');
  need(/· \d+\.\d+ beer · cups \d+% full · \+\d/.test(at346?.value ?? ''), `the festival's Feast row (${at346?.value})`);
  await page.select((await page.eval(`game.view().clans[${far}].home`)), 'clan');
  const p = await page.panel();
  need(p.doing.toLowerCase().includes(`walks to the feast at festival ${market}`), `its panel says it walks there (${p.doing})`);
  need(p.reasons.some((r) => /went to the feast/.test(r)), `and its reasons name the feast (${p.reasons.join(' | ')})`);
  await page.eval(`document.querySelector('#feed li[data-kind="feastHeld"] button').click()`);
  need((await page.data()).selected === `festival:${market}`, 'a click on the feast in the feed selects its market');

  await page.select(cap, 'civ');
  await page.eval(`[...document.querySelectorAll('.num')].find((n) => n.firstElementChild?.textContent.trim() === 'Beer').click()`);
  need((await page.data()).good === `${cap}:beer`, 'a click on the Beer row picks beer');
  need((await page.eval('game.map.flow?.chains.length ?? 0')) > 0, 'and the map draws where it was brewed');

  // Stop the beer and its clans miss it: the civ's row and the festival's say so.
  await page.select(cap, 'civ');
  for (let i = 0; i < 4; i++) await page.button('Beer −1');
  for (let i = 0; i < 4; i++) await page.button('End turn');
  const dry = await row(page, 'Feast');
  need(/its clans miss the beer and may leave/.test(dry?.value ?? ''), `a feast stopped is missed (${dry?.value})`);
  await page.select(tile, 'festival');
  const missed = await row(page, 'Feast');
  need(/−\d+\.\d days: less than its clans are used to/.test(missed?.value ?? ''), `and the festival's row says what that takes off (${missed?.value})`);

  // A settlement feasts on its own beer: the same stage with one, and a brewer's store to fill it by levy.
  await stage(page, { ...STAGE, settlements: [{ civ: 0, at: { mark: 's' }, people: 8, food: 30 }], clans: [STAGE.clans[0]] });
  const s = await page.eval('game.view().settlements[0].tile');
  for (let i = 0; i < 8 && !(await page.data()).selected?.startsWith('settlement:'); i++) await page.click(s);
  await page.button('End turn');
  await page.button('End turn');
  const own = await row(page, 'Feast');
  need(/4\.0 beer a turn/.test(own?.value ?? ''), `a settlement has a Feast row (${own?.value})`);
  for (const e of page.errors()) need(false, `page error: ${e}`);
} catch (e) {
  need(false, e.stack ?? String(e));
} finally {
  await page.close();
}
process.exitCode = failed ? 1 : 0;
