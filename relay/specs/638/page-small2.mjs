// #638 build-5: the page on small 2, as a player plays it, through www/play/live.mjs.
//
//   node relay/specs/638/page-small2.mjs        (from engine/, after the wasm build: check.sh builds it)
//
// Part 1, led as Red from the pick (turn 281): the Standing tooltip has no land part and Red's Standing is the people of its
// clans and units over everyone's (AC6, D5); a claim over unaligned clan 429's home leaves it unaligned (AC4); Red raises a warrior,
// moves it to the clan the Reach line names and the clan is Red's the turn the army stands on it (AC1, Goal), still Red's ten
// turns after it leaves (AC3, D2); it marches to a Blue clan off Blue's capital: unaligned with "Freed by you" the first turn,
// Red's the second (AC2, D7). Part 2, nobody led, 60 turns from the pick: the AI's armies win and free clans and say why (D6).
// Exits non-zero on a miss; writes relay/specs/638/page.md and two shots (page-small2-won.png, page-small2-freed.png) and a third
// for the watch (page-small2-watch.png).
import { spawn } from 'node:child_process';
import { copyFileSync, existsSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const out = here; // relay/specs/638
const liveJs = resolve(here, '../../../engine/www/play/live.mjs');
const QUERY = '?size=small&seed=2&run=1';
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

const notes = []; // what the page showed, in order: written to page.md
const misses = [];
const say = (s) => {
  notes.push(s);
  console.log(s);
};
const need = (ok, what) => {
  if (!ok) misses.push(what);
  say(`- ${ok ? 'ok' : 'MISS'}: ${what}`);
  return ok;
};

// ---- a live page, held across calls ---------------------------------------------------------------------------------
async function openLive() {
  const dir = mkdtempSync(join(tmpdir(), 'sansfiat-p2-'));
  const child = spawn('node', [liveJs, 'start', QUERY, '--dir', dir], { stdio: 'ignore', detached: true });
  child.unref();
  for (let n = 0; n < 200 && !existsSync(join(dir, 'port')); n++) await sleep(100);
  if (!existsSync(join(dir, 'port'))) throw new Error('the live page did not come up');
  const port = readFileSync(join(dir, 'port'), 'utf8').trim();
  // The same call `live.mjs CMD ARGS` makes: a POST of {cmd, args} to the page's port.
  const live = async (cmd, ...args) => {
    const res = await fetch(`http://127.0.0.1:${port}`, { method: 'POST', body: JSON.stringify({ cmd, args: args.map(String) }) });
    return res.text();
  };
  // The pre-game runs on the page first: wait for the pick.
  for (let n = 0; n < 600 && !/Pre-game over/.test(await live('look')); n++) await sleep(200);
  return { dir, live, stop: () => live('stop').catch(() => {}) };
}

const feedOf = (text) => [...text.matchAll(/^feed \(\d+ new\): (.*)$/gm)].flatMap((m) => m[1].split(' | '));
const turnOf = (text) => Number(/^turn (\d+)/m.exec(text)?.[1] ?? NaN);
const standingOf = (text, civ) => Number(new RegExp(`${civ} ([\\d.]+)%`).exec(/^turn .*$/m.exec(text)?.[0] ?? '')?.[1]);
const hex = (a, b) => (Math.abs(a.q - b.q) + Math.abs(a.r - b.r) + Math.abs(a.q + a.r - b.q - b.r)) / 2;

// ---- part 1 ---------------------------------------------------------------------------------------------------------
async function part1() {
  const { dir, live, stop } = await openLive();
  const feed = []; // every feed line the page showed, with the turn it was read at
  const run = async (cmd, ...args) => {
    const text = await live(cmd, ...args);
    for (const f of feedOf(text)) feed.push(f);
    if (/PAGE ERROR/.test(text)) misses.push(`page error after ${cmd}: ${/PAGE ERROR.*/.exec(text)[0]}`);
    return text;
  };
  const ins = async (target) => JSON.parse(await live('inspect', target));
  const clanOf = async (id) => {
    const d = await ins(`#${id}`).catch(() => null);
    if (!d) return { gone: true, civ: undefined, freed: undefined, at: { tile: -1 }, events: [], id };
    return { civ: d.state.civ, freed: d.state.freed, at: d.at, land: d.land, people: d.state.people, events: d.events ?? [], id };
  };
  const listRows = async (kind) =>
    (await live('list', kind)).split('\n').map((l) => /^#(\d+) \((-?\d+), (-?\d+)\) (\S+) (.*)$/.exec(l)).filter(Boolean)
      .map((m) => ({ id: Number(m[1]), at: { q: Number(m[2]), r: Number(m[3]) }, rest: m[5], civ: Number(/civ (\d+)/.exec(m[5])?.[1] ?? NaN), kind: /kind (\w+)/.exec(m[5])?.[1], people: Number(/people ([\d.]+)/.exec(m[5])?.[1]) }));
  // Standing from the page's own data: the people of the civ's clans and units over every clan and unit.
  const sumStanding = async (civ) => {
    const clans = await listRows('clans');
    const states = [];
    for (const c of clans) states.push(await clanOf(c.id));
    const units = await listRows('units');
    const all = states.reduce((s, c) => s + c.people, 0) + units.reduce((s, u) => s + u.people, 0);
    const mine = states.filter((c) => c.civ === civ).reduce((s, c) => s + c.people, 0) + units.filter((u) => u.civ === civ).reduce((s, u) => s + u.people, 0);
    return { share: (100 * mine) / all, mine, all, clans: states.filter((c) => c.civ === civ).length, units: units.filter((u) => u.civ === civ).length };
  };
  const reachLine = async () => {
    const t = await run('button', 'Red');
    return /^\s+Reach (.*)$/m.exec(t)?.[1] ?? '';
  };

  say('## Part 1: led as Red from the pick\n');
  let t = await run('lead', 'Red');
  const me = 453;
  const blue = 454;
  const pickTurn = turnOf(t);
  say(`Turn ${pickTurn}: ${/^turn .*$/m.exec(t)[0]}`);
  const standing0 = standingOf(t, 'Red');

  // AC6, D5: the tooltip, and Standing from the clans and units.
  const tip = await live('tip', 'Standing');
  say(`Standing's tooltip on the panel: "${tip.split('\n')[0]}"`);
  const barTip = await live('tip', 'button[data-role=chip]');
  say(`The bar's chip tooltip: "${/^tooltip: .*$/m.exec(barTip)?.[0]}"`);
  need(!/land/i.test(tip) && !/land/i.test(barTip), 'the Standing tooltips have no land part');
  const s0 = await sumStanding(me);
  say(`Red's clans (${s0.clans}) and units (${s0.units}): ${s0.mine.toFixed(2)} people of ${s0.all.toFixed(2)} = ${s0.share.toFixed(2)}%; the bar says ${standing0}%`);
  need(Math.abs(s0.share - standing0) < 0.06, `Standing at the pick is the people of Red's clans and units over everyone's (${s0.share.toFixed(2)}% against ${standing0}%)`);

  // AC4: a claim over an unaligned clan's home.
  const c429 = await clanOf(429);
  const home429 = `${c429.at.q},${c429.at.r}`;
  need(c429.civ === null, `clan 429 is unaligned at the pick, its home at (${home429})`);
  await run('button', 'Red');
  await run('key', 'p');
  await run('drag', '-8,-6', home429);
  await run('key', 'Escape');
  const claim = (await ins('#453')).state.claim;
  const tile429 = c429.at.tile;
  need(claim.includes(tile429), `Red's claim takes the tile over clan 429's home (tile ${tile429}; ${claim.length} tiles)`);

  // Raise a warrior at the pick: Standing unchanged (AC6).
  const before = standingOf(await run('button', 'Red'), 'Red');
  const raised = await run('stepper', 'Raise…', 1, 'warriors', 'go');
  const after = standingOf(raised, 'Red');
  need(before === after, `raising a warrior leaves Standing as it was (${before}% -> ${after}%)`);
  let reach = await reachLine();
  say(`The Reach line after one warrior is raised, this turn: "${reach}"`);
  t = await run('end', 1);
  say(`End turn ${pickTurn} -> ${turnOf(t)}.`);
  const c429b = await clanOf(429);
  need(c429b.civ === null, `clan 429 is still unaligned the turn after the claim over its home (civ ${c429b.civ}; the clan's land civ is ${JSON.stringify(c429b.land)})`);
  need(!feed.some((f) => /Clan 429 joins/.test(f)), 'no feed line says clan 429 joined');
  need(!(c429b.events ?? []).some((e) => e.kind === 'clanJoined' && e.turn > pickTurn), 'clan 429 has no join event after the pick');

  // The Reach line names an army; raise until it does.
  reach = await reachLine();
  for (let n = 0; n < 4 && !/army \d+ to \(/.test(reach); n++) {
    await run('stepper', 'Raise…', 1, 'warriors', 'go');
    await run('end', 1);
    reach = await reachLine();
  }
  say(`The Reach line, turn ${turnOf(await run('look'))}: "${reach}"`);
  const m = /army (\d+) to \((-?\d+), (-?\d+)\): (wins|frees) (?:\S+ )?clan (\d+)/.exec(reach) ?? /army (\d+) to \((-?\d+), (-?\d+)\): (wins) clan (\d+)/.exec(reach);
  if (!need(!!m && !/claim/i.test(reach), 'the Reach line names an army and a clan, and no claim')) return finish(stop, dir);
  const [, armyId, tq, tr, verb, clanId] = m;
  const target = `${tq},${tr}`;

  // AC1, Goal: the warrior goes to the clan.
  const marchTo = async (army, to, clan, limit) => {
    await run('select', `#${army}`);
    const mv = await run('button', 'Move to…');
    await run('click', to);
    const dest = await live('inspect', `#${army}`);
    const sent = (() => { try { return JSON.parse(dest).notes?.[0]?.text ?? ''; } catch { return `inspect: ${dest.split('\n')[0]}`; } })();
    say(`Army ${army} sent to (${to}): "${sent}"`);
    let n = 0;
    let arrived = null;
    for (; n < limit; n++) {
      const tt = await run('end', 1);
      let a = null;
      try {
        a = JSON.parse(await live('inspect', `#${army}`));
      } catch {
        a = null;
      }
      if (!a?.at) break;
      const c = await clanOf(clan);
      if (c.gone) break;
      if (a.at.tile === c.at.tile) {
        arrived = { turn: turnOf(tt), clan: c, text: tt };
        break;
      }
    }
    return { arrived, hint: mv.includes('Click the map') };
  };

  const win1 = await marchTo(armyId, target, clanId, 20);
  if (!need(!!win1.arrived, `army ${armyId} stands on clan ${clanId}'s home (${target}) ${win1.arrived ? `at turn ${win1.arrived.turn}` : ''}`)) return finish(stop, dir);
  let cs = await clanOf(clanId);
  if (verb === 'wins') {
    need(cs.civ === me, `clan ${clanId} is Red's the turn the army stands on its home (inspect: civ ${cs.civ})`);
  }
  const joinEv = cs.events.find((e) => e.kind === 'clanJoined');
  say(`inspect #${clanId} events: ${cs.events.map((e) => `t${e.turn} ${e.kind}: ${e.text}`).join(' | ')}`);
  need(!!joinEv && joinEv.by === 'army' && /won by Red's army standing on its home/.test(joinEv.text), `the clan's join event is "${joinEv?.text}" by ${joinEv?.by}`);
  need(feed.some((f) => new RegExp(`Clan ${clanId} joins Red: won by Red's army standing on its home`).test(f)), 'the feed says "Clan N joins Red: won by Red\'s army standing on its home"');
  const panel = await run('select', `#${clanId}`);
  const civRow = /^\s+Civ (.*)$/m.exec(panel)?.[1];
  say(`The clan's panel Civ row: "${civRow}"`);
  need(/^Red/.test(civRow ?? ''), "the clan's panel says Red");
  await run('shot', 'won', 0.5);
  copyFileSync(join(dir, 'won.png'), join(out, 'page-small2-won.png'));
  const wonTurn = turnOf(await run('look'));
  await run('end', 1);
  need((await clanOf(clanId)).civ === me, `one more turn: clan ${clanId} is still Red's`);

  // AC3, D2: the warrior walks on (home); ten turns later the clan is still Red's. A fresh warrior goes to a Blue clan off Blue's capital.
  const blueCap = (await ins(`#${blue}`)).state.capital;
  const capAt = (await ins(`#${me}`)).at;
  const bluePlaces = [];
  for (const c of await listRows('clans')) {
    const cc = await clanOf(c.id);
    if (cc.civ === blue && cc.at.tile !== blueCap) bluePlaces.push(cc);
  }
  bluePlaces.sort((a, b) => hex(capAt, a.at) - hex(capAt, b.at));
  say(`Blue's clans off its capital (tile ${blueCap}): ${bluePlaces.length}; the nearest to Red's capital: ${bluePlaces.slice(0, 6).map((c) => `clan ${c.id} (${c.at.q}, ${c.at.r}) ${hex(capAt, c.at)}`).join('; ')}`);
  await run('select', `#${armyId}`);
  await run('button', 'Move to…');
  await run('click', `${capAt.q},${capAt.r}`);
  say(`The first warrior (army ${armyId}) is sent home to the capital.`);
  let won2 = null;
  let sawFreed = false;
  const tried = new Set();
  for (let attempt = 0; attempt < 6 && !won2; attempt++) {
    // The Blue clan nearest Red's capital now (clans merge and change hands as the turns go).
    let cand = null;
    for (const c of await listRows('clans')) {
      if (tried.has(c.id)) continue;
      const cc = await clanOf(c.id);
      if (cc.civ === blue && cc.at.tile !== blueCap && (!cand || hex(capAt, cc.at) < hex(capAt, cand.at))) cand = cc;
    }
    if (!cand) break;
    tried.add(cand.id);
    const known = new Set((await listRows('units')).map((u) => u.id));
    await run('button', 'Red');
    await run('stepper', 'Raise…', 3, 'warriors', 'go');
    await run('end', 1);
    const fresh = (await listRows('units')).find((u) => !known.has(u.id) && u.civ === me && u.kind === 'camp');
    if (!fresh) {
      say('(no fresh army appeared after raising; trying again)');
      continue;
    }
    const res = await marchTo(fresh.id, `${cand.at.q},${cand.at.r}`, cand.id, 25);
    const now = await clanOf(cand.id);
    say(`Clan ${cand.id} (Blue's, ${hex(capAt, cand.at)} steps from Red's capital): ${res.arrived ? `army ${fresh.id} (3 warriors raised) stands on it at turn ${res.arrived.turn}` : `army ${fresh.id} did not reach it`}; civ ${now.civ}, freed ${now.freed}`);
    if (!(res.arrived && now.civ === null && now.freed === me)) continue;
    const fid = cand.id;
    if (!sawFreed) {
      sawFreed = true;
      need(true, `a Blue clan off Blue's capital (clan ${fid}) is unaligned with freed ${me} the turn the army arrives (turn ${res.arrived.turn})`);
      const fpanel = await run('select', `#${fid}`);
      const freedRow = /^\s+Freed (.*)$/m.exec(fpanel)?.[1];
      say(`Clan ${fid}'s panel after the freeing turn: Civ "${/^\s+Civ (.*)$/m.exec(fpanel)?.[1]}", Freed "${freedRow}"`);
      need(/^Freed by you: one more turn with an army on its home makes it yours/.test(freedRow ?? ''), 'the clan panel says "Freed by you: one more turn with an army on its home makes it yours"');
      const fEv = (await clanOf(fid)).events.find((e) => e.kind === 'clanFreed');
      say(`inspect #${fid} gives civ ${now.civ}, freed ${now.freed}; its event: "${fEv?.text}"`);
      need(!!fEv && /freed from Blue by Red's army/.test(fEv.text), "the freed event says Blue's clan is freed by Red's army");
      need(feed.some((f) => new RegExp(`Clan ${fid} is freed from Blue by Red's army`).test(f)), "the page's feed has the freeing line");
      await run('shot', 'freed', 0.5);
      copyFileSync(join(dir, 'freed.png'), join(out, 'page-small2-freed.png'));
    }
    await run('end', 1);
    const w2 = await clanOf(fid);
    say(`Clan ${fid} after the second turn: civ ${w2.civ}, freed ${w2.freed}; its events: ${w2.events.filter((e) => e.turn >= res.arrived.turn - 2).map((e) => `t${e.turn} ${e.text}`).join(' | ')}`);
    const near = (await listRows('units')).filter((u) => u.kind === 'camp' && hex(u.at, w2.at) <= 1);
    say(`Camps within a step of its home (${w2.at.q}, ${w2.at.r}): ${near.map((u) => `#${u.id} civ ${u.civ} at (${u.at.q}, ${u.at.r}) people ${u.people}`).join('; ') || 'none'}`);
    try {
      const ar = JSON.parse(await live('inspect', `#${fresh.id}`));
      say(`Army ${fresh.id} now: (${ar.at.q}, ${ar.at.r}), ${ar.state?.people ?? '?'} people; its notes: ${(ar.notes ?? []).slice(0, 3).map((n) => `t${n.turn} ${n.text}`).join(' | ')}`);
    } catch {
      say(`Army ${fresh.id} is gone.`);
    }
    if (w2.civ === me && w2.freed === null) won2 = fid;
    else say(`(Not Red's: another civ's army took the freed clan, or Red's army left it; trying another Blue clan.)`);
  }
  if (!need(sawFreed, "a Blue clan off Blue's capital was freed by Red's army")) return finish(stop, dir);
  need(!!won2, `the second turn: a freed clan is Red's (clan ${won2})`);
  need(feed.some((f) => new RegExp(`Clan ${won2} joins Red: won by Red's army standing on its home`).test(f)), 'the feed says the freed clan joins Red, won by Red\'s army');

  // AC3 again: the first clan, ten turns after the army left it.
  const leftAt = wonTurn;
  const now = turnOf(await run('look'));
  say(`Clan ${clanId} was won at turn ${wonTurn}; the army has been away since; it is turn ${now}.`);
  let ten = now - leftAt;
  while (ten < 10) {
    await run('end', 1);
    ten++;
  }
  const keep = await clanOf(clanId);
  need(keep.civ === me, `ten turns after the army left (turn ${turnOf(await run('look'))}), clan ${clanId} is still Red's (civ ${keep.civ})`);

  // AC6 again, after the wins.
  const s1 = await sumStanding(me);
  const bar = standingOf(await run('look'), 'Red');
  say(`Turn ${turnOf(await run('look'))}: Red's clans (${s1.clans}) and units (${s1.units}): ${s1.mine.toFixed(2)} of ${s1.all.toFixed(2)} = ${s1.share.toFixed(2)}%; the bar says ${bar}%`);
  need(Math.abs(s1.share - bar) < 0.06, 'Standing still equals the people of Red\'s clans and units over everyone\'s after the wins');
  return finish(stop, dir);
}

async function finish(stop) {
  await stop();
}

// ---- part 2: the AI's armies, nobody led -------------------------------------------------------------------------------
async function part2() {
  const { dir, live, stop } = await openLive();
  const feed = [];
  const run = async (cmd, ...args) => {
    const text = await live(cmd, ...args);
    for (const f of feedOf(text)) feed.push(f);
    return text;
  };
  say('\n## Part 2: nobody led, 60 turns from the pick\n');
  let t = await run('lead', 'watch');
  const start = turnOf(t);
  say(`Turn ${start}: ${/^turn .*$/m.exec(t)[0]}`);
  await run('shot', 'watch0', 0.5);
  for (let n = 0; n < 60; n++) t = await run('end', 1);
  say(`Turn ${turnOf(t)}: ${/^turn .*$/m.exec(t)[0]}`);
  await run('shot', 'watch', 0.5);
  copyFileSync(join(dir, 'watch.png'), join(out, 'page-small2-watch.png'));
  const won = feed.filter((f) => /joins .*: won by .*'s army standing on its home/.test(f));
  const freed = feed.filter((f) => /is freed from .* by .*'s army/.test(f));
  const byCiv = {};
  for (const f of won) byCiv[/joins (\w+):/.exec(f)[1]] = (byCiv[/joins (\w+):/.exec(f)[1]] ?? 0) + 1;
  const freedBy = {};
  for (const f of freed) freedBy[/ by (\w+)'s army/.exec(f)[1]] = (freedBy[/ by (\w+)'s army/.exec(f)[1]] ?? 0) + 1;
  say(`The feed (read a turn at a time; a turn's last 14 lines) showed ${won.length} clans won by an army ${JSON.stringify(byCiv)} and ${freed.length} freed ${JSON.stringify(freedBy)} in 60 turns.`);
  for (const f of [...won.slice(0, 3), ...freed.slice(0, 3)]) say(`  ${f}`);
  need(won.length > 0 && freed.length > 0, 'the AI armies win and free clans on the page');
  need(Object.keys(byCiv).length === 3, `all three civs win clans by army (${JSON.stringify(byCiv)})`);
  // Selecting AI armies: their reasons.
  const units = (await live('list', 'units')).split('\n').map((l) => /^#(\d+) \((-?\d+), (-?\d+)\) \S+ civ (\d+), kind camp, people ([\d.]+)/.exec(l)).filter(Boolean);
  say(`${units.length} armies stand on the map. Their reasons, as the panel gives them:`);
  let named = 0;
  for (const u of units) {
    const p = await run('select', `#${u[1]}`);
    const because = [...p.matchAll(/^\s+because (.*)$/gm)].map((x) => x[1]);
    const doing = /^panel: (.*)$/m.exec(p)?.[1] ?? '';
    const why = because.find((b) => /clan|capital|post|home|worth/.test(b)) ?? because[0] ?? '-';
    if (/clan \d+|capital/.test(why)) named++;
    say(`  army ${u[1]} (civ ${u[4]}, ${u[5]} people), ${doing.replace(/^[^—]*— /, '')}: because ${why}`);
  }
  need(named > 0, `at least one AI army's reason names the clan or capital it goes for (${named} of ${units.length})`);
  await stop();
}

try {
  await part1();
} catch (e) {
  misses.push(`part 1 failed: ${e.stack ?? e}`);
  say(`part 1 failed: ${e.stack ?? e}`);
}
try {
  await part2();
} catch (e) {
  misses.push(`part 2 failed: ${e.stack ?? e}`);
  say(`part 2 failed: ${e.stack ?? e}`);
}
const head = `# #638 build-5: the page on small 2

Written by \`relay/specs/638/page-small2.mjs\` (run from \`engine/\` with \`node ../relay/specs/638/page-small2.mjs\`), which drives
\`www/play/live.mjs\` on \`${QUERY}\`. Shots: \`page-small2-won.png\` (the clan won by the first warrior), \`page-small2-freed.png\` (a
Blue clan the turn it is freed), \`page-small2-watch.png\` (the map 60 turns into the watch).

**${misses.length ? `${misses.length} miss${misses.length > 1 ? 'es' : ''}` : 'every check passed'}.**

`;
writeFileSync(join(out, 'page.md'), `${head}${notes.join('\n')}\n`);
if (misses.length) {
  console.error(`\n${misses.length} miss(es):\n${misses.map((m) => `  ${m}`).join('\n')}`);
  process.exit(1);
}
console.log('\npage-small2: every check passed');
process.exit(0);
