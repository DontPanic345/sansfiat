// A clan is won by the army that stands on it (#702). On a staged game of two civs the led civ's army stands alone on
// a rival's clan: after End turn the clan is unaligned, its panel saying one more turn makes it yours, and the led civ's
// the turn after. (An unaligned clan's one turn is the stage test army-wins-a-clan.)
// `game.inspect` gives a clan's civ and the civ that made it unaligned; the army leaving does not undo it.
//   node www/play/align.mjs [--out DIR]
import { mkdirSync, mkdtempSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { open } from '../play.mjs';
import { marks, plains, stage } from '../play-stage.mjs';

const args = process.argv.slice(2);
const at = args.indexOf('--out');
const out = resolve(at >= 0 ? args[at + 1] : mkdtempSync(join(tmpdir(), 'play-align-')));
mkdirSync(out, { recursive: true });

const R = 7;
const SPOTS = { A: [-4, 0], B: [4, 0], x: [-2, 2], y: [2, -2] };
const SPEC = {
  map: plains(R),
  marks: marks(R, SPOTS),
  civs: [{ mark: 'A' }, { mark: 'B' }],
  people: 12,
  lead: 0,
  clans: [
    { home: { mark: 'y' }, tiles: [{ mark: 'y' }], people: 20, civ: 1 },
  ],
  armies: [
    { civ: 0, at: { mark: 'y' }, people: 6 },
  ],
  stores: [{ civ: 0, food: 60 }, { civ: 1, food: 60 }],
};

let failed = false;
const need = (ok, msg) => {
  if (!ok) {
    console.error(`align: ${msg}`);
    failed = true;
  } else console.log(`ok      ${msg}`);
};
const frames = 'new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))';

async function selectKey(page, key, i) {
  for (let n = 0; n < 12; n++) {
    if ((await page.data()).selected === key) return;
    await page.click(i);
    await page.eval(frames);
  }
  throw new Error(`clicking tile ${i} never selected ${key}`);
}

const page = await open('');
try {
  await stage(page, SPEC);
  const me = await page.eval('game.view().player');
  const rival = await page.eval(`Object.values(game.view().clans).find((k) => k.civ != null && k.civ !== ${me} && k.id !== game.view().civs[k.civ].clan)`);
  need(rival, `the stage has a rival's clan (${rival?.id})`);

  await page.button('End turn');
  await page.eval(frames);
  const freed = await page.eval(`game.inspect('#${rival.id}')`);
  need(freed.civ == null && freed.freedBy === me, `the rival's clan is unaligned, made so by the led civ (civ ${freed.civ}, freedBy ${freed.freedBy})`);
  await selectKey(page, `clan:${rival.id}`, rival.home);
  const p = await page.panel();
  need(/one more turn makes it yours/.test(p.doing ?? ''), `its panel says one more turn makes it yours: "${p.doing}"`);
  await page.shot(join(out, 'align-freed.png'), 1);

  await page.button('End turn');
  await page.eval(frames);
  const took = await page.eval(`game.inspect('#${rival.id}')`);
  need(took.civ === me, `the second turn makes it the led civ's (civ ${took.civ})`);
  const feed = await page.eval(`game.events ? 1 : 1`);
  need(feed === 1 && page.errors().length === 0, `the page has no errors${page.errors().length ? `: ${page.errors().join('; ')}` : ''}`);
} finally {
  await page.close();
}
if (failed) process.exit(1);
console.log(`ok: screenshots in ${out}`);
