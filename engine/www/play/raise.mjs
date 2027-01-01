// What a raise adds, on the page: before Go the count shows the attack and defence the warriors would add and
// obsidian's part; after Go the army's Attack is that number, at the capital and into the army. The army's Pay row
// gives what its civ pays it, or why nothing. Exits non-zero when any of these is missing.
//   node www/play/raise.mjs [--out DIR]
import { mkdirSync, mkdtempSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { open } from '../play.mjs';
import { marks, plains, stage } from '../play-stage.mjs';

const args = process.argv.slice(2);
const at = args.indexOf('--out');
const out = resolve(at >= 0 ? args[at + 1] : mkdtempSync(join(tmpdir(), 'play-raise-')));
mkdirSync(out, { recursive: true });

let failed = false;
const need = (ok, msg) => {
  console[ok ? 'log' : 'error'](`${ok ? 'ok      ' : 'raise: '}${msg}`);
  if (!ok) failed = true;
};
const frames = 'new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))';
const row = async (page, label) => (await page.panel())?.numbers.find((n) => n.label === label)?.value ?? null;
const note = (page) => page.eval("document.querySelector('[data-role=note]')?.textContent.trim() ?? ''");

/** Opens the panel's Raise…, sets `n` warriors and returns what the count says it would add. */
async function preview(page, n) {
  await page.press('[data-action="raise"]');
  await page.eval(`(() => { const i = document.querySelector('[data-role=count]'); i.value = ${n}; i.dispatchEvent(new Event('input')); })()`);
  await page.eval(frames);
  return note(page);
}
/** Clicks the army's tile until it is selected: the scout shares the capital's. */
async function selectArmy(page, army) {
  for (let n = 0; n < 8 && (await page.data()).selected !== `unit:${army.id}`; n++) {
    await page.click(army.tile);
    await page.eval(frames);
  }
}
const adds = (text) => /adds (\d+\.\d) attack, (\d+\.\d) defence/.exec(text)?.slice(1).map(Number);

// The capital holds obsidian for one blade of the two warriors.
const SPEC = {
  map: plains(8),
  marks: marks(8, { A: [-4, 0], B: [4, 0], o: [-4, 1], c: [-2, 0], d: [-3, 2] }),
  civs: [{ mark: 'A' }, { mark: 'B' }],
  people: 40,
  lead: 0,
  // Its clans can spare three people: two for the first raise, one for the second.
  clans: ['c', 'd'].map((mark) => ({ home: { mark }, tiles: [{ mark }], people: 8, civ: 0, market: 0 })),
  sources: [{ at: { mark: 'o' }, good: 'obsidian' }],
  stores: [{ civ: 0, food: 80, obsidian: 0.5 }],
};
// Medium 9's salt and obsidian market, with a civ at tile 57 whose army stands on it, past its line's reach.
const PAY = (ware) => ({
  retro: { size: 'medium', seed: 9 },
  civs: [{ tile: 57 }],
  lead: 0,
  people: 10,
  armies: [{ civ: 0, at: { tile: 135 }, people: 6, pack: 3 }],
  stores: [{ civ: 0, food: 40, salt: ware, obsidian: ware }],
});

const page = await open('');
try {
  await stage(page, SPEC);
  const me = await page.eval('game.view().player');
  const cap = await page.eval(`game.view().civs[${me}].capital`);
  await page.select(cap, 'civ');
  const text = await preview(page, 2);
  console.log(`      ${text}`);
  need(!!adds(text) && /obsidian arms 1: [\d.]+ of it/.test(text), 'before Go the count shows what two warriors add, and obsidian’s part');
  await page.press('[data-role="go"]');
  const armyOf = () => page.eval(`Object.values(game.view().units).find((u) => u.civ === ${me} && u.kind === 'camp')`);
  const army = await armyOf();
  need(!!army, 'the warriors are raised');
  await selectArmy(page, army);
  const attack = Number(await row(page, 'Attack'));
  const defence = Number(await row(page, 'Defence'));
  const [a, d] = adds(text);
  need(Math.abs(attack - a) < 0.051 && Math.abs(defence - d) < 0.051, `the army’s Attack and Defence are what it said (${attack}, ${defence})`);
  const into = await preview(page, 1);
  console.log(`      into the army: ${into}`);
  await page.press('[data-role="go"]');
  const [a2, d2] = adds(into) ?? [NaN, NaN];
  const now = [Number(await row(page, 'Attack')), Number(await row(page, 'Defence'))];
  need(Math.abs(now[0] - attack - a2) < 0.06 && Math.abs(now[1] - defence - d2) < 0.06, `raised into the army, its Attack grows by the preview (${now})`);
  await page.shot(join(out, 'raise.png'), 1);

  await stage(page, PAY(0));
  const open0 = await page.eval(`Object.values(game.view().units).find((u) => u.civ === game.view().player && u.kind === 'camp')`);
  await selectArmy(page, open0);
  const none = await row(page, 'Pay');
  need(/^none: the store it draws on holds no salt or obsidian$/.test(none ?? ''), `with no salt the Pay row says why (${none})`);
  need(await page.eval(`!!document.querySelector('.num.grey[data-label="Pay"]')`), 'and is greyed');
  await stage(page, PAY(30));
  const paid = await page.eval(`Object.values(game.view().units).find((u) => u.civ === game.view().player && u.kind === 'camp')`);
  await selectArmy(page, paid);
  const pay = await row(page, 'Pay');
  need(/^(salt|obsidian) [\d.]+.* at the festival at \(/.test(pay ?? ''), `with wares and a market that trades them it says what it would be paid (${pay})`);
  await page.shot(join(out, 'pay.png'), 1);
  for (const e of page.errors()) need(false, `page error: ${e}`);
} catch (e) {
  need(false, e.stack ?? String(e));
} finally {
  await page.close();
}
process.exitCode = failed ? 1 : 0;
