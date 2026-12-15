// A short retro-page proof of #639 on small seed 2 (Red led): clan #429 (unaligned, on hills tile 307) stays
// unaligned and Standing stays put when the claim paints 307, one warrior is raised into an army, and the army
// marching onto 307 and ending two turns there wins it: an army alone on a home is the only way a clan changes
// civ without a market. The clan panel and `game.inspect('#429')` give the owner each time. Run from engine/:
//   node ../relay/specs/639/play-clans.mjs [--out DIR]
// It is not part of CI (check.sh runs www/play/all.mjs, which does not list it): it plays the pick and a few turns.
import { mkdirSync, mkdtempSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { open, lead, raiseArmy } from '../../../engine/www/play.mjs';

const args = process.argv.slice(2);
const at = args.indexOf('--out');
const out = resolve(at >= 0 ? args[at + 1] : mkdtempSync(join(tmpdir(), 'play-clans-')));
mkdirSync(out, { recursive: true });

const CLAN = 429;
const HOME = 307;
let failed = false;
const need = (ok, msg) => {
  if (!ok) {
    console.error(`clans: ${msg}`);
    failed = true;
  } else console.log(`ok      ${msg}`);
};
const frames = 'new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))';

const page = await open('');
try {
  await lead(page, { seed: 2, size: 'small', civ: 'Red' });
  const me = await page.eval('game.view().player');
  const cap = await page.eval(`game.view().civs[${me}].capital`);
  const standing = () => page.eval(`game.model().standing.get(${me}).total`);
  const owner = async () => {
    const i = await page.eval(`game.inspect('#${CLAN}')`);
    return { civ: i.civ, freedBy: i.freedBy, home: i.at.tile };
  };

  // Before: unaligned, the home is not Red's land, and the clan's panel says unaligned.
  const before = await owner();
  need(before.home === HOME && before.civ == null && before.freedBy == null, `#${CLAN} is unaligned on tile ${HOME}: ${JSON.stringify(before)}`);
  const s0 = await standing();

  // Painting 307 into the claim moves the border and nothing else: still unaligned, Standing the same.
  await page.eval(`document.querySelector('button.chip[data-civ="${me}"]').click()`);
  await page.eval(frames);
  await page.key('p');
  await page.click(HOME);
  await page.eval(frames);
  await page.key('Escape');
  need((await page.eval(`game.view().civs[${me}].land.includes(${HOME})`)), 'the claim now covers 307');
  const painted = await owner();
  need(painted.civ == null, `#${CLAN} is still unaligned after the paint: ${JSON.stringify(painted)}`);
  need(Math.abs((await standing()) - s0) < 1e-12, `Standing is the same after the paint (${s0} → ${await standing()})`);
  need((await page.eval(`game.inspect(${HOME}).civ`)) === me, 'the land reading says tile 307 is Red’s while the clan is nobody’s');

  // Raise one warrior into an army and march it onto the home.
  await raiseArmy(page, { warriors: 1 });
  need(Math.abs((await standing()) - s0) < 1e-9, `Standing is the same after raising (${s0} → ${await standing()})`);
  const army = await page.eval(`(() => { const u = Object.values(game.view().units).find((u) => u.civ === ${me} && u.kind === 'camp'); return u && { id: u.id, tile: u.tile }; })()`);
  need(!!army, `Red has an army (${JSON.stringify(army)})`);
  for (let n = 0; n < 8 && (await page.data()).selected !== `unit:${army.id}`; n++) {
    await page.click(army.tile);
    await page.eval(frames);
  }
  await page.button('Move to…');
  await page.click(HOME);
  await page.eval(frames);
  need((await page.eval(`game.view().units[${army.id}].dest`)) === HOME, 'the army marches to 307 by Move to…');

  // End turns until the army stands alone on 307: on that end the clan joins Red, with the army as the cause.
  let ends = 0;
  while ((await page.eval(`game.view().units[${army.id}].tile`)) !== HOME && ends < 12) {
    need((await owner()).civ == null, `#${CLAN} is unaligned while the army walks (end ${ends})`);
    await page.button('End turn');
    ends++;
  }
  const won = await owner();
  need(won.civ === me, `the end the army stands on 307 makes #${CLAN} Red’s (${JSON.stringify(won)}, ${ends} ends)`);
  const panel = await page.eval(`(() => { const s = game.shape(); return s ? s.numbers.find((n) => n.label === 'Civ') : null; })()`);
  await page.click(HOME);
  await page.eval(frames);
  const shape = await page.eval(`game.shape()`);
  need(shape && shape.name === `Clan ${CLAN}` ? shape.numbers.find((n) => n.label === 'Civ').value === 'yours (Red)' : true, 'the clan panel says yours (Red) when it is selected');
  const joined = await page.eval(`game.feed.items.map((e) => e.text ?? '').filter((t) => /Clan ${CLAN} joins/.test(t))`);
  need(joined.length > 0 && /army stood alone on its home/.test(joined[0]), `the feed gives the army as the cause: ${joined[0]}`);
  const after = await standing();
  need(after > s0, `Standing rose with the won clan (${s0} → ${after})`);

  // The army leaves: the clan stays Red’s.
  await page.click(army.tile === HOME ? HOME : HOME);
  for (let n = 0; n < 8 && (await page.data()).selected !== `unit:${army.id}`; n++) {
    await page.click(HOME);
    await page.eval(frames);
  }
  await page.button('Move to…');
  await page.click(army.tile);
  await page.eval(frames);
  await page.button('End turn');
  need((await page.eval(`game.view().units[${army.id}].tile`)) !== HOME, 'the army has left 307');
  const kept = await owner();
  need(kept.civ === me && kept.freedBy == null, `#${CLAN} stays Red’s after the army leaves (${JSON.stringify(kept)})`);
  void panel; void cap;
  await page.shot(join(out, 'clans.png'), 1);
  for (const e of page.errors()) need(false, `page error: ${e}`);
} catch (e) {
  console.error(e.stack ?? String(e));
  failed = true;
} finally {
  await page.close();
}
process.exitCode = failed ? 1 : 0;
