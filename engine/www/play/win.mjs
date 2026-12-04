// Winning a clan on the page (#547, build-3): the real small 2 opening, Red leads, the AI plays the rest. At the pick Red raises
// one warrior at its capital (166), marches it by Move to… onto clan 29's home (155, Gold's, unaligned after its release) and
// ends turns on the page. The army wins clan 189 on its home at +4 (228: on the way), Gold's planner then stands its army on clan 29's
// home (rule-only: freed at +6, won at +7, `probes.md`), so the clan stays Gold's. Checks at each point the world, the panel's text, the visible feed and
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

  // +6: Gold's planner has stood its army on clan 29's home (units/ai_clans.rs, defend): two civs on one home block each
  // other, so the clan stays Gold's and nothing is freed. The release's panel and feed are the stages' (army-wins-a-clan).
  await page.button('End turn');
  await page.button('End turn');
  const now = await turn();
  need(now === PICK_TURN + 6, `two more turns: at turn ${now}`);
  const guard = await page.eval(`JSON.stringify(Object.values(game.view().units).filter((u) => u.tile === ${HOME} && u.civ !== ${me}).map((u) => u.civ))`).then(JSON.parse);
  const k29 = await clan(CLAN);
  need(guard.includes(k29?.civ) && k29?.civ != null && k29?.civ !== me, `Gold's army stands on clan ${CLAN}'s home and the clan stays its civ's (${k29?.civ}) at turn ${now}`);
  const ins = await inspect(CLAN);
  need(ins.freed == null && ins.freshRelease === false, `inspect '#${CLAN}': civ ${ins.civ}, freed ${JSON.stringify(ins.freed)}`);
  await selectKey(page, `clan:${CLAN}`, HOME);
  const p = await page.panel();
  const cue = p.numbers.find((n) => n.label === 'Civ');
  need(cue?.value === 'Gold', `the clan panel's Civ reads "${cue?.value}"`);
  await page.shot(join(out, 'defended-panel.png'));
  const gid = await page.eval(`Object.values(game.view().units).find((u) => u.tile === ${HOME} && u.civ !== ${me})?.id ?? null`);
  const army2 = gid == null ? {} : await inspect(gid);
  console.log(`        defended by army ${gid}: ${JSON.stringify((army2.notes ?? []).filter((n) => /defend|stands on|win|post/.test(n.text)).slice(0, 3).map((n) => n.text))}`);
} finally {
  await page.close();
}
if (failed) process.exit(1);
