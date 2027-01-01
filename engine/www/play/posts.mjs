// Where to post a signpost: arming Signpost… lights the tiles that would draw a daughter and lists the nearest, each a
// link to its tile; a post on one says it can draw. Exits non-zero on any miss.
//   node www/play/posts.mjs [--out DIR]
import { mkdirSync, mkdtempSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { open } from '../play.mjs';
import { marks, plains, stage } from '../play-stage.mjs';

const args = process.argv.slice(2);
const at = args.indexOf('--out');
const out = resolve(at >= 0 ? args[at + 1] : mkdtempSync(join(tmpdir(), 'play-posts-')));
mkdirSync(out, { recursive: true });

let failed = false;
const need = (ok, msg) => {
  console[ok ? 'log' : 'error'](`${ok ? 'ok      ' : 'posts: '}${msg}`);
  if (!ok) failed = true;
};
const frames = 'new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))';
const row = async (page, label) => (await page.panel())?.numbers.find((n) => n.label === label)?.value ?? '';

const SPEC = {
  map: plains(10),
  marks: marks(10, { A: [0, 0], B: [8, 0], c: [-3, 0], s: [-4, 3] }),
  civs: [{ mark: 'A' }, { mark: 'B' }],
  people: 12,
  lead: 0,
  clans: [{ home: { mark: 'c' }, tiles: [{ mark: 'c' }], people: 6, civ: 0 }],
  food: [0, 1, 2, 3, 4].map((good) => ({ at: { mark: 's' }, good, amount: 60 })),
};
const page = await open('');
try {
  await stage(page, SPEC);
  const v = await page.eval('game.view()');
  await page.select(v.civs[v.player].capital, 'civ');
  need((await page.eval('game.map.sites ?? null')) == null, 'no tile is lit before');
  await page.button('Signpost…');
  await page.eval(frames);
  const lit = (await page.eval('game.map.sites ?? []')).map((s) => s[0]);
  need(lit.length > 0, `${lit.length} tiles are lit`);
  const text = await page.eval(`document.getElementById('detail').textContent`);
  need(/lit tiles? would draw a daughter/.test(text) && text.includes('Lit tiles'), 'the panel counts them and lists the nearest');
  await page.shot(join(out, 'posts.png'), 1);
  if (lit.length) {
    await page.click(lit[0]);
    await page.eval(frames);
    need((await page.eval('game.view().signposts')).some((s) => s.tile === lit[0]), 'a click on the first posts there');
  }
  for (const e of page.errors()) need(false, `page error: ${e}`);
} catch (e) {
  need(false, e.stack ?? String(e));
} finally {
  await page.close();
}
process.exitCode = failed ? 1 : 0;
