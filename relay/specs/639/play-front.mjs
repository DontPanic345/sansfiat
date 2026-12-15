// The front of #639 on small seed 2, on the page: (1) lead Red, raise one warrior, select its army, Move to the
// nearest clan home that is not Red's (a rival's clan if one is near, else an unaligned one), end until it stands
// there, hold, then leave; at each change the clan's owner is read from the panel's shape and `game.inspect`.
// (2) Watch the same seed and follow an AI army: its reason, destination and the clans it wins. Run from engine/:
//   node ../relay/specs/639/play-front.mjs [--out DIR]
// Not part of CI: it plays the pick and a few dozen turns.
import { mkdirSync, mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { open, lead, raiseArmy } from '../../../engine/www/play.mjs';

const args = process.argv.slice(2);
const at = args.indexOf('--out');
const out = resolve(at >= 0 ? args[at + 1] : mkdtempSync(join(tmpdir(), 'play-front-')));
mkdirSync(out, { recursive: true });
let failed = false;
const log = [];
const need = (ok, msg) => {
  log.push(`${ok ? 'ok     ' : 'FAILED '} ${msg}`);
  console.log(`${ok ? 'ok     ' : 'FAILED '} ${msg}`);
  if (!ok) failed = true;
};
const frames = 'new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))';

const page = await open('');
try {
  await lead(page, { seed: 2, size: 'small', civ: 'Red' });
  const me = await page.eval('game.view().player');
  const cap = await page.eval(`game.view().civs[${me}].capital`);
  const capitals = await page.eval('Object.values(game.view().civs).map((c) => c.capital)');
  const dist = async (a, b) => {
    const [p, q] = await Promise.all([page.eval(`game.inspect(${a}).at`), page.eval(`game.inspect(${b}).at`)]);
    const dq = p.q - q.q, dr = p.r - q.r;
    return (Math.abs(dq) + Math.abs(dr) + Math.abs(dq + dr)) / 2;
  };
  const clans = await page.eval(`Object.values(game.view().clans).filter((k) => k.civ !== ${me} && k.people > 0.5).map((k) => ({ id: k.id, home: k.home, civ: k.civ, people: k.people }))`);
  const rows = [];
  for (const k of clans) if (!capitals.includes(k.home)) rows.push({ ...k, d: await dist(cap, k.home) });
  rows.sort((a, b) => (a.civ != null) - (b.civ != null) || a.d - b.d || a.id - b.id);
  // Red's army walks at most a few turns: the nearest rival's clan within 6 steps, else the nearest unaligned one.
  const target = rows.find((r) => r.civ != null && r.d <= 6) ?? rows[0];
  need(!!target, `a target clan: ${JSON.stringify(target)}`);
  const owner = async () => {
    const i = await page.eval(`game.inspect('#${target.id}')`);
    return { civ: i.civ, freedBy: i.freedBy };
  };
  const standing = () => page.eval(`game.model().standing.get(${me}).total`);
  const s0 = await standing();
  await raiseArmy(page, { warriors: 1 });
  const army = await page.eval(`(() => { const u = Object.values(game.view().units).find((u) => u.civ === ${me} && u.kind === 'camp'); return u && { id: u.id, tile: u.tile }; })()`);
  for (let n = 0; n < 8 && (await page.data()).selected !== `unit:${army.id}`; n++) {
    await page.click(army.tile);
    await page.eval(frames);
  }
  await page.button('Move to…');
  await page.click(target.home);
  await page.eval(frames);
  need((await page.eval(`game.view().units[${army.id}].dest`)) === target.home, `the army marches to tile ${target.home} by Move to…`);
  let ends = 0, arrived = null;
  const states = [];
  while (ends < 20) {
    const now = await page.eval(`game.view().units[${army.id}].tile`);
    states.push({ end: ends, tile: now, ...(await owner()) });
    if (now === target.home && arrived == null) arrived = ends;
    const o = states.at(-1);
    if (arrived != null && o.civ === me) break;
    await page.button('End turn');
    ends++;
  }
  log.push(JSON.stringify(states));
  const last = states.at(-1);
  need(arrived != null, `the army stands on the home after ${arrived} ends`);
  need(last.civ === me, `the clan is Red's after ${ends} ends: ${JSON.stringify(last)}`);
  if (target.civ != null) need(states.some((s) => s.civ == null && s.freedBy === me), 'a rival clan is freed (unaligned, freedBy Red) the end before it joins');
  need((await standing()) > s0, `Standing rose (${s0} → ${await standing()})`);
  // Cycle to the clan: the panel names the owner.
  await page.click(target.home);
  await page.eval(frames);
  const shape = await page.eval('game.shape()');
  need(!!shape && JSON.stringify(shape).includes('yours (Red)'), 'the panel at the home says yours (Red)');
  await page.shot(join(out, 'front-led.png'), 1);

  // (2) Watch the same seed, follow an AI army through wins.
  await page.goto('?size=small&seed=2&run=1');
  await page.until("document.body.dataset.phase === 'choose'");
  await page.button('Watch');
  await page.until("document.body.dataset.phase === 'main'");
  const seen = new Map();
  for (let n = 0; n < 40; n++) {
    await page.button('End turn');
    const units = await page.eval("Object.values(game.view().units).filter((u) => u.kind === 'camp').map((u) => u.id)");
    for (const id of units) {
      const i = await page.eval(`game.inspect('#${id}')`);
      for (const t of i.notes ?? []) if (/marches to .* to (win|stand on)|holds /.test(t.text)) seen.set(`${id}@${t.turn}`, t.text);
    }
  }
  const wins = await page.eval(`game.feed.items.map((e) => e.text ?? '').filter((t) => /army stood alone on its home|freed from/.test(t))`);
  log.push(...[...seen].map(([k, v]) => `${k} ${v}`), ...wins.slice(0, 20));
  need(seen.size > 0, `AI armies give clan reasons (${seen.size}), e.g. ${[...seen.values()][0]}`);
  need(wins.length > 0, `the feed names clans won or freed by an army (${wins.length}): ${wins[0]}`);
  for (const e of page.errors()) need(false, `page error: ${e}`);
} catch (e) {
  console.error(e.stack ?? String(e));
  failed = true;
} finally {
  writeFileSync(join(out, 'play-front.log'), log.join('\n'));
  await page.close();
}
process.exitCode = failed ? 1 : 0;
