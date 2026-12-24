// A rival's army near the led civ's capital, and stronger than what holds it, is an alert that says how many come and
// how soon; it comes once, and again when the capital's last guard leaves; people leaving a civ's clans is no alert.
// Exits non-zero on any miss.
//   node www/play/threat.mjs [--out DIR]
import { mkdirSync, mkdtempSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { open } from '../play.mjs';
import { marks, plains, stage } from '../play-stage.mjs';

const args = process.argv.slice(2);
const at = args.indexOf('--out');
const out = resolve(at >= 0 ? args[at + 1] : mkdtempSync(join(tmpdir(), 'play-threat-')));
mkdirSync(out, { recursive: true });

let failed = false;
const need = (ok, msg) => {
  console[ok ? 'log' : 'error'](`${ok ? 'ok      ' : 'threat: '}${msg}`);
  if (!ok) failed = true;
};
const frames = 'new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))';
const row = async (page, label) => (await page.panel())?.numbers.find((n) => n.label === label)?.value ?? '';

const SPEC = {
  map: plains(8),
  marks: marks(8, { A: [-4, 0], B: [5, 0], n: [4, -3] }),
  civs: [{ mark: 'A' }, { mark: 'B' }],
  people: 12,
  lead: 0,
  armies: [
    { civ: 0, at: { mark: 'A' }, people: 2, pack: 30 },
    { civ: 1, at: { mark: 'n' }, people: 8, pack: 100 },
  ],
  stores: [{ civ: 0, food: 40 }],
};
const events = (kind) => `game.feed.items.filter((e) => e.kind === '${kind}')`;
const threats = events('capitalThreatened');
const page = await open('');
try {
  await stage(page, SPEC);
  await page.button('End turn');
  const first = await page.eval(threats);
  need(first.length === 1 && first[0].alert, `the threat is one alert (${first.length})`);
  need(/can bring \d+\.\d people onto Red's capital, enough to overcome its guard: its army at \(-?\d+, -?\d+\) is \d turns? off/.test(first[0]?.text ?? ''), `it says who, how many and how soon (${first[0]?.text})`);
  await page.shot(join(out, 'threat.png'), 1);
  await page.button('End turn');
  need((await page.eval(threats)).length === 1, 'it is not said again while the guard stays');
  await stage(page, SPEC);
  await page.button('End turn');
  const v = await page.eval('game.view()');
  // The capital's stack holds its scout too: click round to the army.
  const guard = Object.values(v.units).find((u) => u.civ === v.player && u.kind === 'camp');
  for (let k = 0; k < 6 && (await page.data()).selected !== `unit:${guard.id}`; k++) await page.click(guard.tile);
  await page.button('Disband all');
  await page.button('End turn');
  const again = await page.eval(threats);
  need(again.length === 2 && again.every((e) => e.alert), 'it is said again once nobody holds the capital');
  need((await page.eval(`game.feed.items.filter((e) => e.kind === 'peopleLeft' && e.alert)`)).length === 0, 'people leaving is no alert');
  for (const e of page.errors()) need(false, `page error: ${e}`);
} catch (e) {
  need(false, e.stack ?? String(e));
} finally {
  await page.close();
}
process.exitCode = failed ? 1 : 0;
