// What a player needs next is in sight on a laptop: every button of a civ's and an army's panel, and the civ's Reach
// and Capital rows, without scrolling; the panel keeps its height as the selection changes, so the map stays put; the
// legend starts closed; Reach names up to three clans; and a clan's tooltip says whose it is. Exits non-zero on any miss.
//   node www/play/sight.mjs [--out DIR]
import { mkdirSync, mkdtempSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { open } from '../play.mjs';
import { LINEUP, CLANS, stage } from '../play-stage.mjs';

const args = process.argv.slice(2);
const at = args.indexOf('--out');
const out = resolve(at >= 0 ? args[at + 1] : mkdtempSync(join(tmpdir(), 'play-sight-')));
mkdirSync(out, { recursive: true });

let failed = false;
const need = (ok, msg) => {
  console[ok ? 'log' : 'error'](`${ok ? 'ok      ' : 'sight: '}${msg}`);
  if (!ok) failed = true;
};
const frames = 'new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))';
const row = async (page, label) => (await page.panel())?.numbers.find((n) => n.label === label)?.value ?? '';

const seen = (sel) => `[...document.querySelectorAll(${JSON.stringify(sel)})].map((b) => { const r = b.getBoundingClientRect(), p = document.getElementById('detail').getBoundingClientRect();
  return { t: b.textContent.trim(), ok: r.height > 0 && r.top >= p.top - 1 && r.bottom <= Math.min(p.bottom, innerHeight) + 1 }; })`;
const page = await open('');
try {
  await stage(page, CLANS);
  need(!(await page.eval(`document.getElementById('legend').open`)), 'the legend starts closed on a laptop');
  const v = await page.eval('game.view()');
  const heights = new Set();
  const height = async () => heights.add(await page.eval(`Math.round(document.getElementById('detail').getBoundingClientRect().height)`));
  await page.select(v.civs[v.player].capital, 'civ');
  await height();
  for (const b of await page.eval(seen('#detail .actions > button'))) need(b.ok, `the civ's ${b.t} is in sight`);
  for (const label of ['Reach', 'Capital']) {
    const r = (await page.eval(seen('#detail .num'))).find((n) => n.t.startsWith(label));
    need(!!r?.ok, `${label} is in sight`);
  }
  need(/; or clan \d+.*, clan \d+/.test(await row(page, 'Reach')), `Reach names three clans (${await row(page, 'Reach')})`);
  await page.shot(join(out, 'civ.png'), 1);
  for (const [civ, whose] of [[v.player, 'yours'], [null, 'no civ']]) {
    const k = Object.values(v.clans).find((c) => c.civ === civ && Object.values(v.clans).filter((o) => o.home === c.home).length === 1);
    await page.hover(k.home);
    await page.until(`(document.getElementById('tip')?.textContent ?? '').includes('${whose}')`, 3000).catch(() => {});
    const tip = await page.eval(`document.getElementById('tip')?.textContent ?? ''`);
    need(tip.includes(whose), `the tooltip of clan ${k.id} says whose it is: ${whose}`);
    await page.select(k.home, 'clan');
    await height();
  }
  await stage(page, LINEUP);
  const w = await page.eval('game.view()');
  await page.select(Object.values(w.units).find((u) => u.civ === w.player && u.kind === 'camp').tile, 'unit');
  await height();
  for (const b of await page.eval(seen('#detail .actions > button'))) need(b.ok, `the army's ${b.t} is in sight`);
  need(heights.size === 1, `the panel keeps its height (${[...heights]})`);
  for (const e of page.errors()) need(false, `page error: ${e}`);
} catch (e) {
  need(false, e.stack ?? String(e));
} finally {
  await page.close();
}
process.exitCode = failed ? 1 : 0;
