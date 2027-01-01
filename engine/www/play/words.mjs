// The panel says what an order brings before it is given: a Raise… stepper stops at the people who can come, and says when
// it makes a second army beside one; Keep… sets the keep in one order and the Gift row says when it stops the gift; and an
// army that marches hungry says where it goes and that it surrenders if it stops on a rival's land; and an army on ground
// it has stripped has Forage greyed with the turns the ground rests, which are the turns it gives nothing. Exits non-zero on any miss.
//   node www/play/words.mjs [--out DIR]
import { mkdirSync, mkdtempSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { open } from '../play.mjs';
import { marks, plains, stage } from '../play-stage.mjs';

const args = process.argv.slice(2);
const at = args.indexOf('--out');
const out = resolve(at >= 0 ? args[at + 1] : mkdtempSync(join(tmpdir(), 'play-words-')));
mkdirSync(out, { recursive: true });

let failed = false;
const need = (ok, msg) => {
  console[ok ? 'log' : 'error'](`${ok ? 'ok      ' : 'words: '}${msg}`);
  if (!ok) failed = true;
};
const frames = 'new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))';
const row = async (page, label) => (await page.panel())?.numbers.find((n) => n.label === label)?.value ?? '';

const SPEC = {
  map: plains(8),
  marks: marks(8, { A: [-4, 0], B: [5, 0], n: [4, 2], c: [5, 1], v: [-2, 2] }),
  civs: [{ mark: 'A' }, { mark: 'B' }],
  people: 12,
  lead: 0,
  armies: [{ civ: 0, at: { mark: 'n' }, people: 3, pack: 0 }],
  clans: [{ home: { mark: 'c' }, tiles: [{ mark: 'c' }, { mark: 'n' }], people: 6, civ: 1, market: 1 }, { home: { mark: 'v' }, tiles: [{ mark: 'v' }], people: 6, civ: 1, market: 0 }],
  stores: [{ civ: 0, food: 60 }],
};
// The led civ's army stands on open ground with grain on it and an empty pack.
const STRIP = {
  map: plains(8),
  marks: marks(8, { A: [-4, 0], B: [5, 0], n: [-2, 0] }),
  civs: [{ mark: 'A' }, { mark: 'B' }],
  people: 12,
  lead: 0,
  armies: [{ civ: 0, at: { mark: 'n' }, people: 3, pack: 0 }],
  stores: [{ civ: 0, food: 60 }],
  food: [{ at: { mark: 'n' }, good: 1, amount: 6 }],
};
const page = await open('');
try {
  await stage(page, SPEC);
  const v = await page.eval('game.view()');
  const me = v.player;
  const cap = v.civs[me].capital;
  const people = `Object.values(game.view().units).filter((u) => u.civ === ${me}).reduce((a, u) => a + u.people, 0)`;
  await page.select(cap, 'civ');
  await page.stepper('Raise…', { n: 1, go: true });
  const before = await page.eval(people);
  const step = await page.stepper('Raise…', { n: 1 });
  await page.eval(`[...document.querySelectorAll('#detail .actions > button')].find((b) => b.textContent.trim() === 'Raise…').click()`);
  await page.eval(frames);
  const open1 = await page.eval(`document.getElementById('detail').textContent`);
  need(/a new army beside army \d+/.test(open1), 'Raise… says it makes a second army beside the one there');
  await page.shot(join(out, 'raise.png'), 1);
  await page.eval(`[...document.querySelectorAll('#detail .stepper button')].find((b) => b.textContent.trim() === 'Cancel').click()`);
  await page.stepper('Raise…', { n: step.max, go: true });
  const came = (await page.eval(people)) - before;
  need(Math.abs(came - step.max) < 1e-6, `the most it offers is what comes (${step.max}, ${came})`);

  const r = await page.stepper('Keep…', { n: 60, go: true });
  need(r.go && (await page.eval(`game.view().civs[${me}].keep`)) === 60, 'Keep… sets the keep in one order');
  await page.button('Gift +1');
  need(/keep/i.test(await row(page, 'Gift')), `the Gift row says the keep stops it (${await row(page, 'Gift')})`);

  const out2 = Object.values(v.units).find((u) => u.civ === me && u.tile !== cap && u.kind === 'camp');
  for (let k = 0; k < 6; k++) {
    if (((await page.eval(`game.view().units[${out2.id}]?.hungry ?? 9`))) >= 2) break;
    await page.button('End turn');
  }
  const u = await page.eval(`game.view().units[${out2.id}]`);
  await page.select(u.tile, 'unit');
  await page.command(cap);
  await page.eval(frames);
  const doing = (await page.panel()).doing;
  need(/Hungry \d turns/.test(doing) && doing.includes('it surrenders') && doing.includes('Marching to'), `the marching army says both (${doing})`);

  await stage(page, STRIP);
  const w = await page.eval('game.view()');
  const id = Object.values(w.units).find((x) => x.civ === w.player && x.kind === 'camp').id;
  const army = () => page.eval(`game.view().units[${id}]`);
  const forage = async () => (await page.panel()).buttons.find((b) => b.label === 'Forage');
  await page.select((await army()).tile, 'unit');
  need(!(await forage()).disabled, 'Forage is live on fresh ground');
  await page.button('Forage');
  await page.button('End turn');
  await page.eval(frames);
  const { came: got, rests } = await army();
  need(got.foraged > 0 && rests > 0, `the army strips the ground (${got.foraged.toFixed(1)} food), which rests ${rests} more turns`);
  const b = await forage();
  need(b.disabled && b.title.includes(`nothing to take for ${rests} more turn`), `Forage is greyed with the turns (${b.title})`);
  need((await row(page, 'Food in')).includes('stripped'), `the Food in row says it (${await row(page, 'Food in')})`);
  await page.shot(join(out, 'stripped.png'), 1);
  let blank = 0;
  for (; blank < 9 && (await forage()).disabled; blank++) {
    await page.button('End turn');
    await page.eval(frames);
    need((await army()).came.foraged === 0, `turn ${blank + 1} of rest gives nothing`);
  }
  need(blank === rests, `Forage is live again after the ${rests} turns it said (${blank})`);
  for (const e of page.errors()) need(false, `page error: ${e}`);
} catch (e) {
  need(false, e.stack ?? String(e));
} finally {
  await page.close();
}
process.exitCode = failed ? 1 : 0;
