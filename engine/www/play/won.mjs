// A clan is won by the army that stands on its home (#638), pressed as a player on a staged plains map of radius 8.
// Red (A, west, led) has a guard on its capital, an army M three tiles from an unaligned clan U, and an army D on the home
// of two clans (one unaligned, one Blue's) beside a third unaligned clan Z in its zone. Blue (B, east) has an army and a clan
// K. A Red scout stands on the home of an unaligned clan S, and a Red and a Blue army on the home of an unaligned clan X.
// The first turn: D's home wins the unaligned clan for Red and frees Blue's, Z is untouched, S and X stay unaligned. Then
// the page selects M, Moves it to U (the panel, the feed and `game.inspect` say Red's, won by its army), then on to K (one
// turn: the panel's freed line, `civ: null, freed: Red`; another: Red's). Exits non-zero when any is missing.
//   node www/play/won.mjs [--out DIR]
import { mkdirSync, mkdtempSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { open } from '../play.mjs';
import { grid, marks, stage } from '../play-stage.mjs';

const args = process.argv.slice(2);
const at = args.indexOf('--out');
const out = resolve(at >= 0 ? args[at + 1] : mkdtempSync(join(tmpdir(), 'play-won-')));
mkdirSync(out, { recursive: true });

const R = 8;
const dist = (q, r) => Math.max(Math.abs(q), Math.abs(r), Math.abs(q + r));
const M = {
  A: [-5, 0], B: [5, 0], g: [-4, 3], m: [-4, 1], u: [-1, 1], k: [2, -3], d: [-2, -4], z: [-1, -4], s: [-1, 5], x: [3, 4], b: [5, -3],
};
const clan = (mark, people, civ) => ({ home: { mark }, tiles: [{ mark }], people, ...(civ == null ? {} : { civ }) });
const SPEC = {
  map: grid(R, (q, r) => (dist(q, r) === R ? '~' : '.')),
  marks: marks(R, M),
  civs: [{ mark: 'A' }, { mark: 'B' }],
  people: 40,
  lead: 0,
  armies: [
    { civ: 0, at: { mark: 'A' }, people: 6 }, // Red's guard
    { civ: 0, at: { mark: 'm' }, people: 5, another: true }, // M, which the page sends
    { civ: 0, at: { mark: 'd' }, people: 5, another: true }, // D, on two clans' home
    { civ: 0, at: { mark: 'x' }, people: 5, another: true }, // Red on X's home
    { civ: 1, at: { mark: 'x' }, people: 5 }, // Blue on X's home
    { civ: 1, at: { mark: 'b' }, people: 6, another: true }, // Blue's army, away from its clan K
  ],
  scouts: [{ civ: 0, at: { mark: 's' }, pack: 20, dest: { mark: 's' } }],
  clans: [
    clan('u', 8), // U, unaligned
    clan('k', 8, 1), // K, Blue's
    clan('d', 8), // D's unaligned clan
    clan('d', 8, 1), // D's Blue clan
    clan('z', 8), // Z, in D's zone, not on its home
    clan('s', 8), // S, under the scout
    clan('x', 8), // X, under two armies
  ],
  food: Array.from({ length: 3 * R * (R + 1) + 1 }, (_, tile) => ({ at: { tile }, good: 1, amount: 200 })),
};
let failed = false;
const fail = (msg) => {
  console.error(`won: ${msg}`);
  failed = true;
};
const need = (ok, msg) => {
  if (!ok) fail(msg);
  else console.log(`ok      ${msg}`);
};
const frames = 'new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))';

const page = await open('');
try {
  await stage(page, SPEC);
  const v0 = await page.eval('game.view()');
  const me = v0.player;
  const blue = Object.values(v0.civs).find((c) => c.id !== me).id;
  const tileOf = (mark) => page.eval(`game.map.at(${M[mark][0]}, ${M[mark][1]})`);
  const homes = {};
  for (const m of ['u', 'k', 'd', 'z', 's', 'x', 'm']) homes[m] = await tileOf(m);
  const clansAt = (mark) => page.eval(`Object.values(game.view().clans).filter((c) => c.home === ${homes[mark]}).sort((a, b) => a.id - b.id).map((c) => c.id)`);
  const st = (id) => page.eval(`(() => { const s = game.inspect('#${id}').state; return { civ: s.civ ?? null, freed: s.freed ?? null }; })()`);
  const feed = (kind, id) => page.eval(`game.feed.items.some((it) => it.kind === '${kind}' && it.clan === ${id})`);
  const feedText = (kind, id) => page.eval(`game.feed.items.findLast((it) => it.kind === '${kind}' && it.clan === ${id})?.text ?? ''`);

  /** Clicks tile `i` until the selection is `key`. */
  const selectKey = async (key, i) => {
    for (let n = 0; n < 12; n++) {
      if ((await page.data()).selected === key) return;
      await page.click(i);
      await page.eval(frames);
    }
    throw new Error(`clicking tile ${i} never selected ${key}`);
  };
  const row = async (id, label) => {
    await selectKey(`clan:${id}`, await page.eval(`game.view().clans[${id}].home`));
    return (await page.panel())?.numbers.find((n) => n.label === label) ?? null;
  };

  const [uId] = await clansAt('u');
  const [kId] = await clansAt('k');
  const [dFree, dBlue] = await clansAt('d');
  const [zId] = await clansAt('z');
  const [sId] = await clansAt('s');
  const [xId] = await clansAt('x');
  need([uId, kId, dFree, dBlue, zId, sId, xId].every((x) => x != null), 'the staged clans are on their homes');

  const dump = () => page.eval(`(() => { const v = game.view(); return JSON.stringify({ turn: v.turn, me: v.player, units: Object.values(v.units).map(u => [u.id,u.civ,u.kind,u.tile,u.people,u.dest]), clans: Object.values(v.clans).slice(-8).map(c=>[c.id,c.home,c.civ,c.freed,c.people]) }); })()`);
  if (process.env.WON_DEBUG) console.log(await dump());
  // The first turn: one clan won, one freed, a zone's clan, a scout's and a shared home's unchanged.
  await page.button('End turn');
  await page.eval(frames);
  if (process.env.WON_DEBUG) console.log(await dump());
  let s = await st(dFree);
  need(s.civ === me, `D's unaligned clan is Red's after one turn (civ ${s.civ})`);
  s = await st(dBlue);
  need(s.civ === null && s.freed === me, `D's Blue clan is unaligned, freed by Red (civ ${s.civ}, freed ${s.freed})`);
  need((await st(zId)).civ === null && (await st(zId)).freed === null, 'a clan in D\'s zone but not on its home is unchanged');
  need((await page.eval(`Object.values(game.view().units).some((u) => u.kind === 'scout' && u.civ === ${me} && u.tile === ${homes.s})`)) && (await st(sId)).civ === null, 'a clan under a Red scout stays unaligned');
  need((await st(xId)).civ === null, 'a clan under a Red and a Blue army stays unaligned');
  need((await st(uId)).civ === null, 'U, with no army on it, is unaligned');
  need(await feed('clanFreed', dBlue), 'the feed has the freeing of D\'s Blue clan');
  need(await feed('clanJoined', dFree), 'the feed has the joining of D\'s unaligned clan');
  need(/won by Red's army standing on its home/.test(await feedText('clanJoined', dFree)), `the feed says ${await feedText('clanJoined', dFree)}`);
  const freedRow = await row(dBlue, 'Freed');
  need(freedRow && /^Freed by you: one more turn with an army on its home makes it yours/.test(freedRow.value), `D's Blue clan's panel: "${freedRow?.value}"`);
  await page.shot(join(out, 'won-freed.png'), 1);

  // M to U: Move to… the unaligned clan, end turns until it is Red's.
  const mId = await page.eval(`Object.values(game.view().units).find((u) => u.civ === ${me} && u.kind === 'camp' && u.tile === ${homes.m}).id`);
  await selectKey(`unit:${mId}`, homes.m);
  await page.button('Move to…');
  await page.click(homes.u);
  await page.eval(frames);
  need((await page.eval(`game.view().units[${mId}].dest`)) === homes.u, 'the army is sent to U by Move to…');
  let n = 0;
  for (; n < 12 && (await st(uId)).civ !== me; n++) await page.button('End turn');
  await page.eval(frames);
  need((await st(uId)).civ === me, `U is Red's after ${n + 1} turns, the army on its home (${await page.eval(`game.view().units[${mId}].tile === ${homes.u}`)})`);
  need((await page.eval(`game.view().units[${mId}].tile`)) === homes.u, 'the army stands on U\'s home');
  need(await feed('clanJoined', uId), 'the feed has U joining');
  need(/Red's army standing on its home/.test(await feedText('clanJoined', uId)), `the feed says "${await feedText('clanJoined', uId)}"`);
  const civRow = await row(uId, 'Civ');
  need(civRow?.value === 'Red' && /^Won by your army standing on its home on turn \d+/.test(civRow.tip), `U's panel: ${civRow?.value}: "${civRow?.tip}"`);
  need((await row(uId, 'Freed')) === null, 'a won clan has no freed line');
  await page.shot(join(out, 'won-joined.png'), 1);

  // On to K, Blue's: freed after the first turn there, Red's after the second.
  await selectKey(`unit:${mId}`, homes.u);
  await page.button('Move to…');
  await page.click(homes.k);
  await page.eval(frames);
  for (n = 0; n < 12 && (await st(kId)).freed !== me && (await st(kId)).civ === blue; n++) await page.button('End turn');
  await page.eval(frames);
  s = await st(kId);
  need(s.civ === null && s.freed === me, `K is unaligned, freed by Red the turn the army arrives (civ ${s.civ}, freed ${s.freed})`);
  const fr = await row(kId, 'Freed');
  need(fr && /^Freed by you: one more turn with an army on its home makes it yours/.test(fr.value), `K's panel: "${fr?.value}"`);
  need(await feed('clanFreed', kId), 'the feed has K freed');
  await page.button('End turn');
  await page.eval(frames);
  s = await st(kId);
  need(s.civ === me && s.freed === null, `one more turn makes K Red's (civ ${s.civ}, freed ${s.freed})`);
  need((await row(kId, 'Civ'))?.value === 'Red', 'K\'s panel says Red');
  need(/Red's army/.test(await feedText('clanJoined', kId)), 'the feed says K joined by Red\'s army');

  // The Reach line names an army or a raise, never a claim.
  await selectKey(`civ:${me}`, await page.eval(`game.view().civs[${me}].capital`));
  const reach = (await page.panel()).numbers.find((x) => x.label === 'Reach');
  need(reach && !/claim/i.test(reach.value) && !/claim/i.test(reach.tip), `the Reach line: "${reach?.value}"`);
  need(/an army that ends its turn on a clan’s home/.test(reach?.tip ?? ''), 'the Reach tooltip names an army on a clan\'s home');
  await page.shot(join(out, 'won-civ.png'), 1);

  for (const e of page.errors()) fail(`page error: ${e}`);
} catch (e) {
  fail(e.stack || e.message);
} finally {
  await page.close();
}
process.exit(failed ? 1 : 0);
