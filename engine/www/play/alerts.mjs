// The alert box on the page: a rival's armies win a clan far off and one on the led civ's land in the same game. The
// feed has both lines; the box holds the near one alone. Exits non-zero when any of these is missing.
//   node www/play/alerts.mjs [--out DIR]
import { mkdirSync, mkdtempSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { open } from '../play.mjs';
import { marks, plains, stage } from '../play-stage.mjs';

const args = process.argv.slice(2);
const at = args.indexOf('--out');
const out = resolve(at >= 0 ? args[at + 1] : mkdtempSync(join(tmpdir(), 'play-alerts-')));
mkdirSync(out, { recursive: true });

let failed = false;
const need = (ok, msg) => {
  console[ok ? 'log' : 'error'](`${ok ? 'ok      ' : 'alerts: '}${msg}`);
  if (!ok) failed = true;
};
const frames = 'new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))';

// Red (led, west) keeps an army at its capital and claims east to n, where a clan lives; Blue's army starts on it.
// Gold's army starts on a clan of its own far off, at f.
const spec = {
  map: plains(8),
  marks: marks(8, { A: [-4, 0], B: [6, -6], C: [0, 6], n: [-1, 0], f: [4, 2] }),
  civs: [{ mark: 'A' }, { mark: 'B' }, { mark: 'C' }],
  people: 12,
  lead: 0,
  clans: ['n', 'f'].map((k) => ({ home: { mark: k }, tiles: [{ mark: k }], people: 10 })),
  armies: [
    { civ: 0, at: { mark: 'A' }, people: 20 },
    { civ: 1, at: { mark: 'n' }, people: 5, pack: 30 },
    { civ: 2, at: { mark: 'f' }, people: 5, pack: 30 },
  ],
  food: ['n', 'f'].flatMap((mark) => [0, 1, 2].map((good) => ({ at: { mark }, good, amount: 200 }))),
};

const page = await open('');
try {
  await stage(page, spec);
  const me = await page.eval('game.view().player');
  const cap = await page.eval(`game.view().civs[${me}].capital`);
  const tileAt = (q, r) => page.eval(`game.layout().q.findIndex((q, i) => q === ${q} && game.layout().r[i] === ${r})`);
  await page.select(cap, 'civ');
  await page.press('[data-action="claim-p"]');
  for (const q of [-3, -2, -1]) await page.click(await tileAt(q, 0));
  await page.key('Escape');
  const near = await tileAt(-1, 0);
  need(await page.eval(`game.view().civs[${me}].claim.includes(${near})`), 'the led civ claims the near clan’s tile');
  // Turn by turn until a rival's army has won the near clan.
  const joins = () => page.eval(`game.feed.items.filter((i) => i.kind === 'clanJoined' && i.civ !== ${me})`);
  let near_join = null;
  for (let t = 0; t < 20 && !near_join; t++) {
    await page.button('End turn');
    near_join = (await joins()).find((i) => i.tile === near) ?? null;
  }
  const all = await joins();
  const far = all.find((i) => i.tile !== near);
  need(!!near_join && !!far, `the feed has a rival's win on the led civ's land and one far off (${near_join?.text}; ${far?.text})`);
  const shown = await page.eval("[...document.querySelectorAll('#feed li')].map((l) => l.textContent)");
  need(!!near_join && !!far && shown.some((l) => l.includes(near_join.text)) && shown.some((l) => l.includes(far.text)), 'both lines are in the feed');
  const box = await page.eval("[...document.querySelectorAll('#alerts li')].map((l) => l.textContent)");
  need(!!near_join && box.some((l) => l.includes(near_join.text)), 'the alert box holds the near one');
  need(!!far && !box.some((l) => l.includes(far.text)), 'and not the far one');
  await page.eval(frames);
  await page.shot(join(out, 'alerts.png'), 1);
  for (const e of page.errors()) need(false, `page error: ${e}`);
} catch (e) {
  need(false, e.stack ?? String(e));
} finally {
  await page.close();
}
process.exitCode = failed ? 1 : 0;
