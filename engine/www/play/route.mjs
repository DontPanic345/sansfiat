// A scout's route over a pass no trail lies on yet: the page answers at once, with the route's days, turns and the
// trails to lay on it; and an errand says what food its pack takes from the store first. Exits non-zero on any miss.
//   node www/play/route.mjs [--out DIR]
import { mkdirSync, mkdtempSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { open } from '../play.mjs';
import { readFileSync } from 'node:fs';
import { stage } from '../play-stage.mjs';

const args = process.argv.slice(2);
const at = args.indexOf('--out');
const out = resolve(at >= 0 ? args[at + 1] : mkdtempSync(join(tmpdir(), 'play-route-')));
mkdirSync(out, { recursive: true });

let failed = false;
const need = (ok, msg) => {
  console[ok ? 'log' : 'error'](`${ok ? 'ok      ' : 'route: '}${msg}`);
  if (!ok) failed = true;
};
const frames = 'new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))';
const row = async (page, label) => (await page.panel())?.numbers.find((n) => n.label === label)?.value ?? '';

const spec = JSON.parse(readFileSync(new URL('../../core/stage/scout-crosses-a-pass.json', import.meta.url), 'utf8'));
const markAt = (m) => {
  const rows = spec.marks.map((r) => r.trim().split(/\s+/));
  const r = rows.findIndex((cells) => cells.includes(m));
  const R = (rows.length - 1) / 2;
  return [Math.max(-R, -R - (r - R)) + rows[r].indexOf(m), r - R];
};
const page = await open('');
try {
  await stage(page, { ...spec, orders: [], holds: [], turns: 0 });
  const [q, r] = markAt('F');
  const to = await page.eval(`(() => { const L = game.layout(); return [...L.q].findIndex((x, i) => x === ${q} && L.r[i] === ${r}); })()`);
  const v = await page.eval('game.view()');
  const scout = Object.values(v.units).find((u) => u.civ === v.player && u.kind === 'scout');
  for (let k = 0; k < 6 && (await page.data()).selected !== `unit:${scout.id}`; k++) await page.click(scout.tile);
  need((await page.data()).selected === `unit:${scout.id}`, 'the scout is selected');
  await page.button('Route to…');
  need(/fills its pack first: \d+\.\d food from the store/.test(await page.eval(`document.getElementById('detail').textContent`)), 'the errand says what its pack takes from the store');
  // Before the fix the page never comes back from this click.
  const answered = await Promise.race([page.click(to).then(() => page.eval(frames)).then(() => true), new Promise((f) => setTimeout(f, 8000, false))]);
  need(answered, 'the page answers after the route is set');
  if (!answered) process.exit(1);
  const possible = await row(page, 'Possible route');
  need(/^\d+(\.\d+)? days, \d+ turns?$/.test(possible), `the possible route has its days and turns (${possible})`);
  for (let k = 0; k < 8 && !/trails? (to lay|on it)/.test(await row(page, 'Known route')); k++) await page.button('End turn');
  need(/trails? (to lay|on it)/.test(await row(page, 'Known route')), `the known route says its trails (${await row(page, 'Known route')})`);
  await page.shot(join(out, 'route.png'), 1);
  for (const e of page.errors()) need(false, `page error: ${e}`);
} catch (e) {
  need(false, e.stack ?? String(e));
} finally {
  await page.close();
}
process.exitCode = failed ? 1 : 0;
