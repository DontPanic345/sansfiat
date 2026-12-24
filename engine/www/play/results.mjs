// What a lever did, on the page: an army's Move here (days, turns, what its line would carry, its pack), its march,
// the food that came into its pack, why it leads no pack animals, a zone that can take no tile more, a cut-off army's
// next step, and a signpost's worth or refusal while it is armed. Exits non-zero when any of these is missing.
//   node www/play/results.mjs [--out DIR]
import { mkdirSync, mkdtempSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { open } from '../play.mjs';
import { marks, plains, stage } from '../play-stage.mjs';

const args = process.argv.slice(2);
const at = args.indexOf('--out');
const out = resolve(at >= 0 ? args[at + 1] : mkdtempSync(join(tmpdir(), 'play-results-')));
mkdirSync(out, { recursive: true });

let failed = false;
const need = (ok, msg) => {
  console[ok ? 'log' : 'error'](`${ok ? 'ok      ' : 'results: '}${msg}`);
  if (!ok) failed = true;
};
const frames = 'new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))';
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const row = async (page, label) => (await page.panel())?.numbers.find((n) => n.label === label)?.value ?? null;
const R = 9;
const spec = (army) => ({
  map: plains(R),
  marks: marks(R, { A: [-6, 0], B: [6, 0] }),
  civs: [{ mark: 'A' }, { mark: 'B' }],
  people: 14,
  lead: 0,
  armies: [{ civ: 0, at: { tile: army.tile }, people: army.people, pack: army.pack }],
  stores: [{ civ: 0, food: 60 }],
});

const page = await open('');
try {
  // The map's tile indices, from a first staging.
  await stage(page, { ...spec({ tile: 0, people: 1, pack: 1 }), armies: [] });
  const tileAt = (q, r) => page.eval(`game.layout().q.findIndex((q, i) => q === ${q} && game.layout().r[i] === ${r})`);
  const near = await tileAt(-5, 0);
  const far = await tileAt(4, -4);
  const dest = await tileAt(-2, 0);

  // One warrior beside its capital.
  await stage(page, spec({ tile: near, people: 1, pack: 3 }));
  const me = await page.eval('game.view().player');
  const armyOf = () => page.eval(`Object.values(game.view().units).find((u) => u.civ === ${me} && u.kind === 'camp')`);
  const select = async (key, tile) => {
    for (let n = 0; n < 8 && (await page.data()).selected !== key; n++) {
      await page.click(tile);
      await page.eval(frames);
    }
  };
  let army = await armyOf();
  await select(`unit:${army.id}`, army.tile);
  let p = await page.panel();
  const paint = p.buttons.find((b) => b.label === 'Paint (P)');
  need(paint?.disabled && /^1 warrior holds at most 1 tile: raise more to hold more$/.test(paint.title), `Paint is greyed for one warrior (${paint?.title})`);
  await page.press('[data-action="pack-animals-off"]');
  const beasts = await row(page, 'Pack animals');
  need(beasts === 'none: no animals in the store', `Pack animals on with none led says why (${beasts})`);

  await page.hover(dest);
  await sleep(700);
  const tip = await page.eval("document.getElementById('tip').textContent");
  need(/Move here: [\d.]+ days, \d+ turns?/.test(tip), `Move here gives days and turns (${tip})`);
  need(/Its line would carry [\d.]+ there against the [\d.]+ it eats/.test(tip) && /Its pack lasts \d+ turns?/.test(tip), 'and what its line would carry there, and its pack');
  await page.command(dest);
  await page.eval(frames);
  const doing = (await page.panel()).doing;
  const said = /Marching to .*: [\d.]+ days, (\d+) turns?/.exec(doing);
  need(!!said, `the march gives days and turns (${doing})`);
  let turns = 0;
  for (; turns < 12 && (await armyOf())?.tile !== dest; turns++) await page.button('End turn');
  need(said && turns === Number(said[1]), `it arrives in the turns it said (${turns})`);
  const came = await row(page, 'Food in');
  need(/^last turn: (foraged|pillaged|its line brought) [\d.]+/.test(came ?? ''), `the food that came in is a row (${came})`);
  await page.shot(join(out, 'army.png'), 1);

  // An army far past its line's reach.
  await stage(page, spec({ tile: far, people: 2, pack: 4 }));
  army = await armyOf();
  await select(`unit:${army.id}`, army.tile);
  const cut = (await page.panel()).doing;
  need(/Cut off: its line brings [\d.]+ of the [\d.]+ it eats; its pack lasts \d+ turns?, and its nearest store is \d+ turns?'s? march/.test(cut), `a cut-off army says what comes next (${cut})`);
  await page.shot(join(out, 'cut-off.png'), 1);

  // A signpost: the tooltip gives its worth or the refusal, and a refused click stays armed.
  const cap = await page.eval(`game.view().civs[${me}].capital`);
  await select(`civ:${me}`, cap);
  await page.press('[data-action="signpost"]');
  const close = await tileAt(-5, 0);
  await page.hover(close);
  await sleep(700);
  const refusal = await page.eval("document.getElementById('tip').textContent");
  need(/No signpost here: a signpost stands at least/.test(refusal), `armed, a tile's tooltip gives the refusal (${refusal})`);
  await page.click(close);
  await page.eval(frames);
  p = await page.panel();
  need((await page.eval('document.body.dataset.armed')) === 'signpost' && /Not there: a signpost stands at least/.test(p.hint ?? ''), `a refused click stays armed and says why (${p.hint})`);
  const free = await tileAt(0, -3);
  await page.hover(free);
  await sleep(700);
  const worth = await page.eval("document.getElementById('tip').textContent");
  need(/Signpost here: would feed a daughter \d+% of her need/.test(worth), `armed, a free tile gives its worth (${worth})`);
  await page.click(free);
  await page.eval(frames);
  need((await page.eval(`game.view().signposts.some((s) => s.tile === ${free})`)) && (await page.eval('document.body.dataset.armed')) === '', 'a click there posts it and disarms');
  await page.shot(join(out, 'signpost.png'), 1);
  for (const e of page.errors()) need(false, `page error: ${e}`);
} catch (e) {
  need(false, e.stack ?? String(e));
} finally {
  await page.close();
}
process.exitCode = failed ? 1 : 0;
