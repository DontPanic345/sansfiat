// The gift on the page: a civ gives at its capital's market and at a settlement's, its Gift row says what each
// gave last turn and what it reaches now, and both clans' panels say they took a gift and lean to it. With no clan
// to reach, the row names the nearest market where clans that aren't the civ's trade, and a click on the map there
// selects that festival. Exits non-zero when any of these is missing.   node www/play/gift.mjs [--out DIR]
import { mkdirSync, mkdtempSync, readFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { open } from '../play.mjs';
import { grid, marks, stage } from '../play-stage.mjs';

const args = process.argv.slice(2);
const at = args.indexOf('--out');
const out = resolve(at >= 0 ? args[at + 1] : mkdtempSync(join(tmpdir(), 'play-gift-')));
mkdirSync(out, { recursive: true });

let failed = false;
const need = (ok, msg) => {
  console[ok ? 'log' : 'error'](`${ok ? 'ok      ' : 'gift: '}${msg}`);
  if (!ok) failed = true;
};
const frames = 'new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))';
const row = async (page, label) => (await page.panel())?.numbers.find((n) => n.label === label)?.value ?? null;

const stageTest = JSON.parse(readFileSync(fileURLToPath(new URL('../../core/stage/gift-at-a-settlement.json', import.meta.url)), 'utf8'));
// The nearer rival market lies across the sea. Only the longer walk reaches visitors.
const NOBODY = {
  map: grid(8, (q) => q === -3 ? '~' : '.'),
  marks: marks(8, { A: [-4, 0], B: [-2, 0], C: [-4, 5] }),
  civs: [{ mark: 'A' }, { mark: 'B' }, { mark: 'C' }],
  people: 12,
  lead: 0,
  clans: [{ home: { mark: 'B' }, tiles: [], people: 5, market: 1 }, { home: { mark: 'C' }, tiles: [], people: 5, market: 2 }],
  stores: [{ civ: 0, food: 40 }],
};

const page = await open('');
try {
  await stage(page, stageTest);
  const me = await page.eval('game.view().player');
  const cap = await page.eval(`game.view().civs[${me}].capital`);
  await page.select(cap, 'civ');
  await page.button('End turn');
  const civ = await page.eval(`game.view().civs[${me}]`);
  const gift = await row(page, 'Gift');
  console.log(`      ${gift}`);
  const places = civ.gift_places.filter((p) => p.given >= 0.05);
  need(places.length === 2, `the gift went out at both markets (${places.length})`);
  need(/last turn gave \d+\.\d: \d+\.\d at .+, \d+\.\d at .+ · now reaches/.test(gift ?? '') && gift.includes('at the capital'), 'the row gives what each place gave, and what it reaches now');
  need(Math.abs(places.reduce((a, p) => a + p.given, 0) - civ.given) < 1e-6, 'the places add up to what was given');
  const clans = await page.eval(`Object.values(game.view().clans).filter((k) => k.civ !== ${me}).map((k) => ({ id: k.id, home: k.home }))`);
  need(clans.length === 2, `two visiting clans (${clans.length})`);
  for (const k of clans) {
    await page.select(k.home, 'clan');
    const p = await page.panel();
    const leans = p.numbers.find((n) => n.label === 'Leanings')?.value ?? '';
    need(p.reasons.some((r) => /gift/i.test(r)) && /\d+%/.test(leans), `clan ${k.id} says it took a gift (${p.reasons[0]}) and leans (${leans})`);
  }
  await page.shot(join(out, 'gift.png'), 1);

  await stage(page, NOBODY);
  const led = await page.eval('game.view().player');
  const home = await page.eval(`game.view().civs[${led}].capital`);
  await page.select(home, 'civ');
  const c = await page.eval(`game.view().civs[${led}]`);
  const none = await row(page, 'Gift');
  console.log(`      ${none}`);
  need(none.includes('(-4, 5), 5 steps from your capital'), 'the row skips the nearer market across the sea');
  const near = c.gift_near;
  const tile = near && (await page.eval(`(() => { const L = game.layout(); return [L.q[${near.tile}], L.r[${near.tile}]]; })()`));
  need(!!near && none.includes(`(${tile[0]}, ${tile[1]}), ${near.steps} steps from your capital: ${near.clans} clan`), 'the row names the market, the steps, the store and the clans there');
  await page.select(near.tile, 'festival');
  await page.eval(frames);
  need((await page.data()).selected === `festival:${near.market}`, 'a click on the map there selects that festival');
  await page.select(home, 'civ');
  for (let i = 0; i < Math.ceil(c.gift); i++) await page.button('Gift −1');
  need((await page.panel()).buttons.some((b) => b.label === 'Gift −1' && b.disabled && /zero/.test(b.title)), 'the gift at zero greys its decrease with the reason');
  for (const e of page.errors()) need(false, `page error: ${e}`);
} catch (e) {
  need(false, e.stack ?? String(e));
} finally {
  await page.close();
}
process.exitCode = failed ? 1 : 0;
