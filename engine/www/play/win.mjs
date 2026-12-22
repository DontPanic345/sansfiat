// Winning a clan on the page (#547, build-3): the real small 2 opening, Red leads, the AI plays the rest. Two games from the
// pick, each marched by Move to… from the capital (506), ending turns on the page.
//   One warrior to 291: its army wins clan 134 on the way, at +2, and the clan reads Red's.
//   Three warriors asked for (two clans can spare one) to 219, clan 92's home: Blue's army stands there when it arrives, at +6. Two civs on one home block each
//   other (`leaning::army::win`), so the clan stays Blue's, nothing is freed, and the panel's Civ says Blue.
// Checks the world, the panel's text and `game.inspect`; a release's panel and feed are the stages' (army-wins-a-clan).
// Writes defended-panel.png to --out. Exits non-zero when any of these is missing.   node www/play/win.mjs [--out DIR]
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
const PICK_TURN = 287;
const CAPITAL = 506;
const WON = { clan: 134, warriors: 1, to: 291, turns: 2 };
const DEFENDED = { clan: 92, warriors: 3, to: 219, turns: 6, by: 'Blue' };

const selectKey = async (page, key, i) => {
  for (let n = 0; n < 8; n++) {
    if ((await page.data()).selected === key) return;
    await page.click(i);
    await page.eval(frames);
  }
  throw new Error(`clicking tile ${i} never selected ${key}`);
};
const clanOf = (page, id) =>
  page.eval(`(() => { const k = game.view().clans[${id}]; return k && { civ: k.civ, freed: k.freed ?? null, home: k.home }; })()`);
const inspect = (page, id) => page.eval(`JSON.stringify(game.inspect('#${id}'))`).then((s) => JSON.parse(s));

// From a fresh pick, Red raises `warriors` at its capital through the civ's panel, sends them to `to` by Move to…, and ends
// `turns` turns. Returns the led civ and the army's id.
const march = async (page, { warriors, to, turns }) => {
  await lead(page, { seed: 2, size: 'small', civ: 'Red' });
  const me = await page.eval('game.view().player');
  need((await page.eval('game.view().turn')) === PICK_TURN, `the pick is at turn ${PICK_TURN}`);
  const before = await page.eval(`Object.values(game.view().units).filter((u) => u.civ === ${me} && u.kind === 'camp').map((u) => u.id)`);
  await selectKey(page, `civ:${me}`, CAPITAL);
  const r = await page.stepper('Raise…', { n: warriors, option: 'warriors', go: true });
  need(r.go === true, `the civ raises up to ${warriors} at its capital`);
  await page.eval(frames);
  const army = await page.eval(`(() => { const ids = ${JSON.stringify(before)};
    const u = Object.values(game.view().units).find((u) => u.civ === ${me} && u.kind === 'camp' && !ids.includes(u.id));
    return u ? { id: u.id, tile: u.tile, people: u.people } : null; })()`);
  need(army?.tile === CAPITAL && army.people >= 1 && army.people <= warriors, `army ${army?.id} of ${army?.people} stands at the capital ${CAPITAL}`);
  if (!army) throw new Error('no army raised');

  await selectKey(page, `unit:${army.id}`, army.tile);
  await page.button('Move to…');
  await page.click(to);
  await page.eval(frames);
  need((await page.eval(`game.view().units[${army.id}].dest`)) === to, `army ${army.id} marches to ${to} by Move to…`);
  for (let k = 0; k < turns; k++) await page.button('End turn');
  need((await page.eval('game.view().turn')) === PICK_TURN + turns, `${turns} turns on: turn ${PICK_TURN + turns}`);
  return { me, army: army.id };
};

const run = async (play) => {
  const page = await open('');
  try {
    await play(page);
  } finally {
    await page.close();
  }
};

await run(async (page) => {
  const start = await march(page, { ...WON, turns: 0 });
  need((await clanOf(page, WON.clan))?.civ !== start.me, `clan ${WON.clan} isn't Red's at the pick`);
  for (let k = 0; k < WON.turns; k++) await page.button('End turn');
  const clan = await clanOf(page, WON.clan);
  need(clan?.civ === start.me, `clan ${WON.clan} is Red's at turn ${PICK_TURN + WON.turns} (civ ${clan?.civ})`);
  const tile = await page.eval(`game.view().units[${start.army}]?.tile`);
  need(tile === clan?.home, `army ${start.army} stands on its home ${clan?.home} (${tile})`);
  const ins = await inspect(page, WON.clan);
  need((ins.notes ?? []).some((n) => /army/.test(n.text)), `inspect '#${WON.clan}' names the army: ${JSON.stringify((ins.notes ?? []).map((n) => n.text))}`);
});

await run(async (page) => {
  const { me, army } = await march(page, DEFENDED);
  const { clan: id, to } = DEFENDED;
  const clan = await clanOf(page, id);
  const camps = await page.eval(`JSON.stringify(Object.values(game.view().units).filter((u) => u.kind === 'camp' && u.tile === ${to}).map((u) => ({ id: u.id, civ: u.civ })))`).then(JSON.parse);
  const guard = camps.find((u) => u.civ !== me);
  need(clan?.home === to && camps.some((u) => u.id === army), `army ${army} stands on clan ${id}'s home ${to}`);
  need(guard != null && guard.civ === clan?.civ, `so does its civ's army ${guard?.id}, and the clan stays its civ's (${clan?.civ})`);
  const ins = await inspect(page, id);
  need(ins.freed == null && ins.freshRelease === false, `inspect '#${id}': civ ${ins.civ}, freed ${JSON.stringify(ins.freed)}`);
  await selectKey(page, `clan:${id}`, to);
  const cue = (await page.panel()).numbers.find((n) => n.label === 'Civ');
  need(cue?.value === DEFENDED.by, `the clan panel's Civ reads "${cue?.value}"`);
  await page.shot(join(out, 'defended-panel.png'));
});
if (failed) process.exit(1);
