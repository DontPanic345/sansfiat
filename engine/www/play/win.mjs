// Winning a clan on the page (#547, build-3): the real small 2 opening, Red leads, the AI plays the rest. At the pick Red raises
// one warrior at its capital (166), marches it by Move to… onto clan 29's home (155, Gold's, unaligned after its release) and
// ends turns on the page. The army wins clan 189 on its home at +4 (228: on the way), Gold's clan 29 is freed from Gold at +6 and
// won at +7 (`relay/specs/547/probes.md`, `rule.md`). Checks at each point the world, the panel's text, the visible feed and
// `game.inspect`: the release's panel says who freed the clan and that one more turn here makes it Red's, the feed holds the
// release, and the next turn the fresh cue is gone and the clan is Red's. Writes release-panel.png and release-feed.png to --out.
// Exits non-zero when any of these is missing.   node www/play/win.mjs [--out DIR]
import { mkdirSync, mkdtempSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { lead, open } from '../play.mjs';

const args = process.argv.slice(2);
const at = args.indexOf('--out');
const out = resolve(at >= 0 ? args[at + 1] : mkdtempSync(join(tmpdir(), 'play-win-')));
mkdirSync(out, { recursive: true });

let failed = false;
const need = (ok, msg) => {
  if (!ok) {
    console.error(`win: ${msg}`);
    failed = true;
  } else console.log(`ok      ${msg}`);
};
const frames = 'new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))';
const PICK_TURN = 281;
const HOME = 155;
const CAPITAL = 166;
const CLAN_WON = 189;
const CLAN = 29;

const selectKey = async (page, key, i) => {
  for (let n = 0; n < 8; n++) {
    if ((await page.data()).selected === key) return;
    await page.click(i);
    await page.eval(frames);
  }
  throw new Error(`clicking tile ${i} never selected ${key}`);
};

const page = await open('');
try {
  await lead(page, { seed: 2, size: 'small', civ: 'Red' });
  const me = await page.eval('game.view().player');
  need((await page.eval('game.view().turn')) === PICK_TURN, `the pick is at turn ${PICK_TURN}`);

  // Raise one warrior as a new army at the capital, through the civ's panel.
  const before = await page.eval(`Object.values(game.view().units).filter((u) => u.civ === ${me} && u.kind === 'camp').map((u) => u.id)`);
  await selectKey(page, `civ:${me}`, CAPITAL);
  const r = await page.stepper('Raise…', { n: 1, option: 'warriors', go: true });
  need(r.go === true, 'the civ raises one warrior at its capital');
  await page.eval(frames);
  const army = await page.eval(`(() => { const ids = ${JSON.stringify(before)};
    const u = Object.values(game.view().units).find((u) => u.civ === ${me} && u.kind === 'camp' && !ids.includes(u.id));
    return u ? { id: u.id, tile: u.tile } : null; })()`);
  need(army && army.tile === CAPITAL, `the warrior makes army ${army?.id} at the capital ${CAPITAL}`);
  if (!army) throw new Error('no army raised');

  // March by Move to… onto clan 29's home, then end turns.
  await selectKey(page, `unit:${army.id}`, army.tile);
  await page.button('Move to…');
  await page.click(HOME);
  await page.eval(frames);
  need((await page.eval(`game.view().units[${army.id}].dest`)) === HOME, `army ${army.id} marches to ${HOME} by Move to…`);

  const clan = (id) => page.eval(`(() => { const k = game.view().clans[${id}]; return k && { civ: k.civ, freed: k.freed ?? null, home: k.home }; })()`);
  const inspect = (id) => page.eval(`JSON.stringify(game.inspect('#${id}'))`).then((s) => JSON.parse(s));
  const turn = () => page.eval('game.view().turn');

  // +4: clan 189 is won on its home (228) by the army on its way.
  for (let k = 0; k < 4; k++) await page.button('End turn');
  need((await turn()) === PICK_TURN + 4, 'four turns on');
  const c189 = await clan(CLAN_WON);
  need(c189?.civ === me, `clan ${CLAN_WON} is Red's by army at turn ${PICK_TURN + 4} (civ ${c189?.civ})`);

  // +6: the army is on the home of clan 29, which Red's army freed from Gold.
  await page.button('End turn');
  await page.button('End turn');
  const now = await turn();
  need(now === PICK_TURN + 6, `two more turns: at turn ${now}`);
  const k29 = await clan(CLAN);
  need(k29?.civ == null && k29?.freed?.by === me, `clan ${CLAN} is unaligned and freed by Red at turn ${now}`);
  const ins = await inspect(CLAN);
  need(ins.civ == null && ins.freshRelease === true && ins.freed?.from != null, `inspect '#${CLAN}': civ ${ins.civ}, freed ${JSON.stringify(ins.freed)}, freshRelease ${ins.freshRelease}`);
  await selectKey(page, `clan:${CLAN}`, HOME);
  const p = await page.panel();
  const cue = p.numbers.find((n) => n.label === 'Civ');
  need(cue?.value === 'None (unaligned)', `the clan panel's Civ reads "${cue?.value}"`);
  need(/Freed by Red’s army from Gold this turn: one more turn here makes it yours/.test(cue?.tip ?? ''), `the Civ tip says who freed it and the one more turn: "${cue?.tip}"`);
  const feed = await page.eval(`(() => { const it = game.feed.items.findLast((it) => it.kind === 'clanFreed' && it.clan === ${CLAN}); return it ?? null; })()`);
  need(feed != null, `the feed holds the release of clan ${CLAN}${feed ? `: "${feed.text}"` : ''}`);
  const shown = await page.eval(`[...document.querySelectorAll('#feed li')].some((l) => /freed/i.test(l.textContent) && l.textContent.includes('${CLAN}'))`);
  need(shown, 'the feed shows the release on the page');
  await page.shot(join(out, 'release-panel.png'));
  await page.shot(join(out, 'release-feed.png'));

  // +7: the army stays on the home and wins the clan; the fresh cue is gone the turn after.
  await page.button('End turn');
  const won = await clan(CLAN);
  need(won?.civ === me, `clan ${CLAN} is Red's at turn ${PICK_TURN + 7}: its army stayed on the home`);
  await page.eval(frames);
  await selectKey(page, `clan:${CLAN}`, HOME);
  const p2 = await page.panel();
  const cue2 = p2.numbers.find((n) => n.label === 'Civ');
  need(!/one more turn/.test(cue2?.tip ?? ''), `the Civ tip drops the fresh cue the turn after: "${cue2?.tip}"`);
  const ins2 = await inspect(CLAN);
  need(ins2.civ === me && ins2.freshRelease === false, `inspect '#${CLAN}' after the win: civ ${ins2.civ}, freshRelease ${ins2.freshRelease}`);
  console.log(`        released turn 286 (view ${PICK_TURN + 6}), won turn ${PICK_TURN + 7}; land of clan ${CLAN}: ${ins2.landCiv ?? 'none'}`);
} finally {
  await page.close();
}
if (failed) process.exit(1);
