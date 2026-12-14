// #638 build-5: the page on small 2, played as a player does through www/play/live.mjs.
//
//   node relay/specs/638/page-small2.mjs [--dir D]        (run from engine/: needs www/pkg built, `./build-web.sh`)
//
// Part 1, led as Red from the pick (turn 281): the Reach line names a clan; Claim a tile over clan 429's home and see it stay
// unaligned; raise one warrior, Move to… the clan the Reach line names, end turns, read the panel, the feed and `inspect`
// (AC1, AC3); wait for the warrior's pack, march to the rival clan nearest it, and read the freed line, then the win (AC2,
// D7); sum Red's clans and units against its Standing (AC6). Part 2: a fresh game with no civ led, 60 turns from the pick:
// the AI's armies win clans (D6). It exits non-zero on a miss and writes what it saw, with two shots, to relay/specs/638/page.md.
import { spawn } from 'node:child_process';
import { copyFileSync, mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { request } from 'node:http';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { readFileSync } from 'node:fs';

const here = dirname(fileURLToPath(import.meta.url));
const engine = resolve(here, '../../../engine');
const argv = process.argv.slice(2);
const at = argv.indexOf('--dir');
const dir = resolve(at >= 0 ? argv[at + 1] : '/tmp/sansfiat-page-small2');
mkdirSync(dir, { recursive: true });
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const QUERY = '?size=small&seed=2&run=1';

const seen = [];
const log = (s) => {
  seen.push(s);
  console.log(s);
};
let failed = 0;
const need = (ok, msg) => {
  log(`${ok ? 'ok     ' : 'MISSED '} ${msg}`);
  if (!ok) failed++;
  return ok;
};

/** Starts a live page in `d`, returns commands to it. */
async function live(d) {
  mkdirSync(d, { recursive: true });
  rmSync(join(d, 'port'), { force: true });
  const child = spawn('node', ['www/play/live.mjs', 'start', QUERY, '--dir', d], { cwd: engine, stdio: 'ignore' });
  let port = null;
  for (let n = 0; n < 200 && !port; n++) {
    await sleep(250);
    try {
      port = readFileSync(join(d, 'port'), 'utf8').trim();
    } catch {}
  }
  if (!port) throw new Error('the live page never started');
  const send = (cmd, ...a) =>
    new Promise((done, fail) => {
      const req = request({ host: '127.0.0.1', port, method: 'POST' }, (res) => {
        let body = '';
        res.on('data', (x) => (body += x));
        res.on('end', () => done(body));
      });
      req.on('error', fail);
      req.end(JSON.stringify({ cmd, args: a.map(String) }));
    });
  // The page runs the pre-game up to the pick before it takes a civ.
  for (let n = 0; n < 240; n++) {
    if (/^turn 281\b/m.test(await send('look'))) break;
    await sleep(500);
  }
  const api = {
    dir: d,
    feed: [],
    send: async (cmd, ...a) => {
      const out = await send(cmd, ...a);
      for (const m of out.matchAll(/feed \(\d+ new\): (.*)/g)) api.feed.push(...m[1].split(' | '));
      for (const m of out.matchAll(/^ALERT: (.*)$/gm)) api.feed.push(m[1]);
      return out;
    },
    json: async (cmd, ...a) => {
      const out = await send(cmd, ...a);
      try {
        return JSON.parse(out);
      } catch {
        return null;
      }
    },
    inspect: (t) => api.json('inspect', t),
    stop: async () => {
      await send('stop').catch(() => {});
      child.kill();
    },
  };
  return api;
}

const turnOf = (out) => Number(/^turn (\d+)/m.exec(out)?.[1]);
const standingOf = (out, civ) => Number(new RegExp(`${civ} ([\\d.]+)%`).exec(out)?.[1]);
const hex = (a, b) => Math.max(Math.abs(a.q - b.q), Math.abs(a.r - b.r), Math.abs(a.q + a.r - b.q - b.r));

try {
  // ---------------------------------------------------------------- part 1: Red led
  const g = await live(join(dir, 'red'));
  let out = await g.send('lead', 'Red');
  const pick = turnOf(out);
  log(`# small 2, led as Red, from the pick (turn ${pick})`);
  const reach = /Reach (.*)/.exec(out)?.[1] ?? '';
  log(`Reach line: ${reach}`);
  const target = /win clan (\d+) at \((-?\d+), (-?\d+)\)/.exec(reach);
  need(!!target && !/claim/i.test(reach), 'the Reach line names an army and a clan to win, not a claim');
  const [, C, cq, cr] = target;
  const stand0 = standingOf(out, 'Red');

  // AC4: a claim over unaligned clan 429's home
  const k429 = await g.inspect('#429');
  const home429 = k429.at;
  need(k429.state.civ === null, `clan 429 is unaligned at the pick, home (${home429.q}, ${home429.r})`);
  await g.send('press', 'button[data-action="claim-p"]');
  out = await g.send('click', `${home429.q},${home429.r}`);
  await g.send('key', 'Escape');
  const tile = await g.inspect(`${home429.q},${home429.r}`);
  need(tile.civ === 453, `Claim: the tile (${home429.q}, ${home429.r}) over clan 429's home is Red's land`);
  const feedBeforeEnd = g.feed.length;

  // Goal, AC1: raise one warrior and send it to the clan the Reach line names
  await g.send('button', 'Red');
  await g.send('stepper', 'Raise…', 1, 'go');
  const units = (await g.send('list', 'units')).split('\n');
  const army = /^#(\d+) .* civ 453, kind camp/m.exec(units.join('\n'))?.[1];
  need(!!army, `raised one warrior: army ${army}`);
  await g.send('select', `#${army}`);
  await g.send('press', 'button[data-action="move-to"]');
  out = await g.send('click', `${cq},${cr}`);
  log(`army ${army}: ${/because \d+ · marching[^\n]*/.exec(out)?.[0]}`);
  const clan = await g.inspect(`#${C}`);
  need(clan.state.civ === null, `clan ${C} is unaligned before the army arrives`);
  let arrived = null;
  let joined = null;
  for (let n = 0; n < 20; n++) {
    out = await g.send('end', 1);
    const a = await g.inspect(`#${army}`);
    const k = await g.inspect(`#${C}`);
    if (a && a.at.q === Number(cq) && a.at.r === Number(cr) && arrived === null) arrived = turnOf(out);
    if (k.state.civ === 453) {
      joined = turnOf(out);
      break;
    }
  }
  need(joined !== null && arrived !== null && joined - arrived <= 1, `clan ${C} turns Red's: army arrived turn ${arrived}, clan Red's by turn ${joined}`);
  const panel = await g.send('select', `#${C}`);
  log(panel.split('\n').filter((l) => /^panel|Civ|Whose|because \d+ · joined/.test(l)).join('\n'));
  need(/Civ Red/.test(panel) && /Whose Yours: won by your army/.test(panel), `clan ${C}'s panel: Civ Red, Whose "Yours: won by your army"`);
  need(g.feed.some((f) => new RegExp(`Clan ${C} joins Red: won by Red's army standing on its home`).test(f)), `the feed says "Clan ${C} joins Red: won by Red's army standing on its home"`);
  await g.send('shot', 'won');

  // AC4 after the turns: the claim over clan 429's home made it nobody's
  const k429b = await g.inspect('#429');
  need(k429b?.state.civ === null, `clan 429 (claimed tile over its home) is still unaligned at turn ${turnOf(out)}`);
  need(!g.feed.some((f) => /Clan 429 joins/.test(f)), 'no feed line says clan 429 joined');
  const p429 = await g.send('select', '#429');
  need(/Civ (nobody|none|unaligned)/i.test(p429) || !/Civ Red/.test(p429), "clan 429's panel does not say Red");

  // AC3 + the second march: rest for the pack, then march to the rival clan nearest the won clan
  const packs = [];
  for (let n = 0; n < 10; n++) {
    out = await g.send('end', 1);
    packs.push(/Pack ([\d.]+) of ([\d.]+)/.exec(await g.send('select', `#${army}`))?.slice(1, 3).join('/'));
  }
  log(`the warrior waits on clan ${C}, pack by turn: ${packs.join(' ')}`);
  const k2 = await g.inspect(`#${C}`);
  need(k2.state.civ === 453, `ten turns later clan ${C} is still Red's (turn ${turnOf(out)})`);
  // The second march: a warrior from the capital's store (the first one's pack stays empty off Red's line) to the rival clan
  // nearest the capital by its steps.
  const WAIT = Number(process.env.WAIT ?? 40);
  for (let n = 0; n < WAIT; n++) out = await g.send('end', 1);
  const capital = { q: -8, r: -6 };
  const rows = (await g.send('list', 'clans')).split('\n').map((l) => /^#(\d+) \((-?\d+), (-?\d+)\)/.exec(l)).filter(Boolean);
  const near = rows.map((m) => ({ id: Number(m[1]), q: Number(m[2]), r: Number(m[3]) })).filter((c) => hex(c, capital) <= 16);
  near.sort((a, b) => hex(a, capital) - hex(b, capital));
  const rivals = [];
  for (const c of near) {
    const k = await g.inspect(`#${c.id}`);
    if ((k.state.civ === 454 || k.state.civ === 455) && k.state.people >= 4) rivals.push({ ...c, civ: k.state.civ });
  }
  const WAR = 3;
  for (let n = 0; n < WAR; n++) {
    await g.send('button', 'Red');
    await g.send('stepper', 'Raise…', 2, 'go');
  }
  const camps = [...(await g.send('list', 'units')).matchAll(/^#(\d+) .* civ 453, kind camp/gm)].map((m) => m[1]).filter((id) => id !== army);
  const army2 = camps[0];
  need(camps.length === WAR, `raised ${WAR} more armies of two warriors at the capital (a rival's clan is past one warrior's pack): ${camps.join(', ')}`);
  let rival = null;
  let steps = 1e9;
  for (const c of rivals.slice(0, 5)) {
    await g.send('select', `#${army2}`);
    await g.send('press', 'button[data-action="move-to"]');
    const o = await g.send('click', `${c.q},${c.r}`);
    const n = Number(/marching to \([^)]*\), (\d+) steps/.exec(o)?.[1] ?? 1e9);
    if (n < steps) {
      steps = n;
      rival = c;
    }
  }
  need(!!rival, `the rival's clan nearest the capital by steps: clan ${rival?.id} at (${rival?.q}, ${rival?.r}), civ ${rival?.civ}, ${steps} steps`);
  for (const id of camps) {
    await g.send('select', `#${id}`);
    await g.send('press', 'button[data-action="move-to"]');
    out = await g.send('click', `${rival.q},${rival.r}`);
  }
  log(`army ${army2}: ${/because \d+ · marching[^\n]*/.exec(out)?.[0]}`);
  let freedTurn = null;
  let seenFreed = null;
  for (let n = 0; n < 20 && freedTurn === null; n++) {
    out = await g.send('end', 1);
    const u = await g.inspect(`#${army2}`);
    log(`  turn ${turnOf(out)}: army ${army2} ${u ? `at (${u.at.q}, ${u.at.r}), ${u.state.people} people, ${u.notes[0].text}` : 'gone'}`);
    let k = await g.inspect(`#${rival.id}`);
    if (!k) {
      // a small clan merges into another: take the nearest rival clan to the army
      const here = u?.at ?? capital;
      let best = null;
      for (const c of rivals) {
        const kk = await g.inspect(`#${c.id}`);
        if (kk && (best === null || hex(c, here) < hex(best, here))) best = c;
      }
      if (!best) break;
      rival = best;
      log(`  the clan merged away: the nearest rival's clan is ${rival.id} at (${rival.q}, ${rival.r})`);
      for (const id of camps) {
        await g.send('select', `#${id}`);
        await g.send('press', 'button[data-action="move-to"]');
        await g.send('click', `${rival.q},${rival.r}`);
      }
      continue;
    }
    if (k.state.freed === 453 && k.state.civ === null) {
      freedTurn = turnOf(out);
      seenFreed = k;
    }
    if (k.state.civ === 453) break;
  }
  need(freedTurn !== null, `after the army stands there: clan ${rival.id} is civ null, freed 453 (turn ${freedTurn})`);
  const fp = await g.send('select', `#${rival.id}`);
  log(fp.split('\n').filter((l) => /^panel|Civ|Whose|Freed|because \d+ · (freed|joined)/.test(l)).join('\n'));
  need(/Freed by you: one more turn with an army on its home makes it yours/.test(fp), `the panel says "Freed by you: one more turn with an army on its home makes it yours"`);
  need(g.feed.some((f) => new RegExp(`Clan ${rival.id} is freed from \\w+ by Red's army`).test(f)), 'the feed says the clan is freed by Red\'s army');
  await g.send('shot', 'freed');
  out = await g.send('end', 1);
  const won = await g.inspect(`#${rival.id}`);
  need(won.state.civ === 453, `one more turn: clan ${rival.id} is Red's (civ ${won.state.civ}, turn ${turnOf(out)})`);
  need(g.feed.some((f) => new RegExp(`Clan ${rival.id} joins Red: won by Red's army`).test(f)), 'the feed says clan joins Red: won by Red\'s army');

  // AC3 again: the won clan stays Red's with the army gone
  need((await g.inspect(`#${C}`)).state.civ === 453, `clan ${C} is Red's with the army gone`);

  // AC6: the Standing is the people of Red's clans and units over everyone's
  const all = (await g.send('list', 'clans')).split('\n').map((l) => /^#(\d+)/.exec(l)?.[1]).filter(Boolean);
  let red = 0;
  let total = 0;
  for (const id of all) {
    const k = await g.inspect(`#${id}`);
    if (!k) continue;
    total += k.state.people;
    if (k.state.civ === 453) red += k.state.people;
  }
  for (const m of (await g.send('list', 'units')).split('\n')) {
    const x = /civ (\d+), kind \w+, people ([\d.]+)/.exec(m);
    if (!x) continue;
    total += Number(x[2]);
    if (Number(x[1]) === 453) red += Number(x[2]);
  }
  const share = (100 * red) / total;
  const bar = standingOf(await g.send('look'), 'Red');
  need(Math.abs(share - bar) < 0.06, `Red's clans and units are ${red.toFixed(1)} of ${total.toFixed(1)} = ${share.toFixed(2)}%; the top bar says ${bar}%`);
  const tip = await g.send('tip', '#chips .chip');
  log(`Standing tooltip: ${tip.split('\n')[0]}`);
  need(!/land/i.test(tip.split('\n')[0]), 'the Standing tooltip has no land part');
  await g.send('click', `${home429.q},${home429.r}`);
  copyFileSync(join(g.dir, 'won.png'), join(here, 'page-won.png'));
  copyFileSync(join(g.dir, 'freed.png'), join(here, 'page-freed.png'));
  await g.send('save', join(g.dir, 'game.json'));
  await g.stop();

  // ---------------------------------------------------------------- part 2: no civ led, 60 turns
  const w = await live(join(dir, 'watch'));
  await w.send('lead', 'watch');
  log('\n# small 2, no civ led, 60 turns from the pick');
  let wout = '';
  for (let n = 0; n < 60; n++) wout = await w.send('end', 1);
  const joinedBy = w.feed.filter((f) => /joins \w+: won by \w+'s army/.test(f));
  const freedBy = w.feed.filter((f) => /is freed from \w+ by \w+'s army/.test(f));
  log(`turn ${turnOf(wout)}: ${joinedBy.length} clans won by army, ${freedBy.length} freed (feed lines)`);
  for (const f of [...joinedBy.slice(0, 6), ...freedBy.slice(0, 4)]) log(`  ${f}`);
  need(joinedBy.length > 0, "the AI's armies win clans (ClanJoined by army in the feed)");
  const us = (await w.send('list', 'units')).split('\n').filter((l) => /kind camp/.test(l) && /civ 45[345]/.test(l));
  let shownReason = false;
  for (const l of us) {
    const id = /^#(\d+)/.exec(l)[1];
    const info = await w.inspect(`#${id}`);
    const note = (info?.notes ?? []).find((n) => /\b(win|free|defend|guard|answer)\b[^]*\bclan \d+/.test(n.text));
    log(`  army ${id} (civ ${info?.civ}) at (${info?.at.q}, ${info?.at.r}): latest "${info?.notes?.[0]?.text}" (${info?.notes?.[0]?.turn})${note ? `; naming a clan: "${note.text}" (${note.turn})` : ''}`);
    if (note) shownReason = true;
  }
  need(shownReason, 'an AI army\'s reason names a clan');
  await w.stop();
  need(true, 'done');
} catch (e) {
  log(`FAILED: ${e.stack}`);
  failed++;
}

writeFileSync(
  join(here, 'page.md'),
  `# #638 build-5: the page on small 2 (\`page-small2.mjs\`, through \`www/play/live.mjs\`)\n\nThe second march waits 40 turns (WAIT) first: at the pick the nearest rival clan is 17 steps from Red's capital (Gold's) or 22 (Blue's), beyond what a warrior's pack carries (about 12 steps; armies sent at the pick at 17 and 22 steps starved or surrendered to Gold's or Blue's army: three tries, in the notes of \`readings.md\`). Blue's land has come to 14 steps by turn 334, and three armies of two go. The first warrior's pack stays empty off Red's line, so it stays on clan 2.\n\nRun from \`engine/\`: \`node ../relay/specs/638/page-small2.mjs\`. Shots: \`page-won.png\` (the first clan won), \`page-freed.png\` (a rival's clan freed).\n\n\`\`\`\n${seen.join('\n')}\n\`\`\`\n`,
);
process.exit(failed ? 1 : 0);
