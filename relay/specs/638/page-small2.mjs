// #638 build-5's page script S2 (checks.md): small 2 led as Red, played as a player plays it through
// engine/www/play/live.mjs. Lead Red; Claim a tile over unaligned clan 429's home and see it stay unaligned; raise
// one warrior, Move to… the clan the Reach line names, end turns until it stands there: the clan's panel, the feed and
// `inspect` say Red's, won by its army; march on and ten turns later it is still Red's; march to a Blue clan off
// Blue's capital: after one turn the panel's freed line, the feed and `inspect` (civ null, freed Red), and the text
// view of the page's save; after the second, Red's. Then Red's clans and units summed against its Standing, and the
// Standing tooltip. Exits non-zero on a miss; writes what it saw, with two shots, to page.md beside it.
// `--watch` then watches small 2 with no civ led for 60 turns from the pick and adds what the AI's armies did.
//   node relay/specs/638/page-small2.mjs [--watch]      (from the repo root; needs engine/www/pkg and the release CLI)
import { spawn, spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { request } from 'node:http';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const engine = resolve(here, '../../../engine');
const live = join(engine, 'www/play/live.mjs');
const cli = join(engine, 'target/release/sansfiat');
const dir = '/tmp/s2-live';
const watch = process.argv.includes('--watch');
const RED = 453;
const BLUE = 454;
const seen = [];
let failed = 0;
const say = (s) => {
  console.log(s);
  seen.push(s);
};
const need = (ok, msg) => {
  say(`${ok ? 'ok  ' : 'MISS'} ${msg}`);
  if (!ok) failed++;
};

function startPage(query) {
  rmSync(dir, { recursive: true, force: true });
  mkdirSync(dir, { recursive: true });
  const child = spawn('node', [live, 'start', query, '--dir', dir], { stdio: 'ignore' });
  return new Promise((done, fail) => {
    const t0 = Date.now();
    const poll = () => {
      if (existsSync(join(dir, 'port'))) return done(child);
      if (Date.now() - t0 > 90000) return fail(new Error('the live page never came up'));
      setTimeout(poll, 200);
    };
    poll();
  });
}
const cmd = (c, ...args) =>
  new Promise((done, fail) => {
    const port = readFileSync(join(dir, 'port'), 'utf8').trim();
    const req = request({ host: '127.0.0.1', port, method: 'POST' }, (res) => {
      let body = '';
      res.on('data', (d) => (body += d));
      res.on('end', () => (body.startsWith('FAILED') ? fail(new Error(body)) : done(body)));
    });
    req.on('error', fail);
    req.end(JSON.stringify({ cmd: c, args }));
  });
const inspect = async (t) => JSON.parse(await cmd('inspect', t));
/** Leads `who` (a civ's name, or `watch`) once the pre-game has run to the pick. */
async function lead(who) {
  for (let k = 0; k < 600 && !/\npick: /.test(await cmd('look')); k++) await new Promise((r) => setTimeout(r, 200));
  await cmd('lead', who);
}
const turn = async () => (await inspect(`#${RED}`)).turn;
const line = (text, label) => text.split('\n').find((l) => l.trim().startsWith(label + ' '))?.trim().slice(label.length + 1) ?? null;
const feed = async (words) =>
  (await cmd('ui', words))
    .split('\n')
    .filter((l) => l.startsWith('#feed'))
    .map((l) => l.slice(l.indexOf('"') + 1, -1));
const rows = async (kind) =>
  (await cmd('list', kind)).split('\n').map((l) => {
    const m = /^#(\d+) \((-?\d+), (-?\d+)\)/.exec(l);
    return { id: Number(m[1]), q: Number(m[2]), r: Number(m[3]), line: l };
  });
const hexd = (a, b) => Math.max(Math.abs(a.q - b.q), Math.abs(a.r - b.r), Math.abs(a.q + a.r - b.q - b.r));

/** Move to… `at` ("q,r") with the army selected; ends turns until it stands there, at most `max`. */
async function march(army, at, max = 14) {
  await cmd('select', `#${army}`);
  await cmd('button', 'Move to…');
  const p = await cmd('click', at);
  say(`  Move to… ${at}: ${p.split('\n').find((l) => l.startsWith('panel:'))}`);
  for (let k = 0; k < max; k++) {
    const u = await inspect(`#${army}`).catch(() => null);
    if (!u) return false;
    if (`${u.at.q},${u.at.r}` === at) return true;
    await cmd('end');
  }
  const u = await inspect(`#${army}`).catch(() => null);
  return u && `${u.at.q},${u.at.r}` === at;
}

let child = await startPage('?size=small&seed=2&run=1');
try {
  await lead('Red');
  await cmd('press', '#feedtoggle'); // the feed open, so `ui` lists its lines
  const pick = await turn();
  say(`\n## S2: small 2 led as Red, from the pick (turn ${pick})\n`);
  let civ = await cmd('select', `#${RED}`);
  const reach = line(civ, 'Reach');
  say(`Reach line at the pick: "${reach}"`);
  need(/raise a warrior to win clan \d+/.test(reach ?? '') && !/claim/i.test(reach ?? ''), 'AC4: the Reach line names an army (a raise), not a claim');
  const stip = (await cmd('tip', 'Standing')).split('\n')[0];
  say(`Standing tooltip: ${stip}`);
  need(!/land[^\n]*counts? (?!for nothing)/i.test(stip) && /land counts for nothing/i.test(stip), 'AC6: the Standing tooltip has no land part (land counts for nothing)');

  // AC4: a claim over unaligned clan 429's home brings no clan.
  const c429 = await inspect('#429');
  need(c429.civ === null && c429.at.q === -3 && c429.at.r === -5, `clan 429 is unaligned at (-3, -5) at the pick (civ ${c429.civ})`);
  await cmd('button', 'Claim (P)');
  await cmd('click', '-3,-5');
  await cmd('key', 'Escape');
  const tile = await inspect('-3,-5');
  need(tile.civ === RED, `Claim (P) and a click make (-3, -5) Red's land (tile civ ${tile.civ})`);

  // The army: raise one warrior on the civ's panel.
  const before = new Set((await rows('units')).map((u) => u.id));
  const raised = await cmd('stepper', 'Raise…', '1', 'warriors', 'go');
  const army = (await rows('units')).find((u) => !before.has(u.id) && /kind camp/.test(u.line))?.id;
  need(army != null, `Raise… 1 warriors raises army ${army} (${raised.split('\n')[0]})`);
  await cmd('end');
  const t1 = await turn();
  const c429b = await inspect('#429');
  need(c429b.civ === null && c429b.land === RED, `AC4: a turn after the claim, clan 429 is unaligned (civ ${c429b.civ}) on Red's land (land ${c429b.land})`);
  const j429 = await feed('Clan 429 joins');
  need(j429.length === 0, `AC4: no feed line says clan 429 joined (${j429.length})`);
  const p429 = await cmd('select', '#429');
  say(`  clan 429's panel: Civ "${line(p429, 'Civ')}"`);
  need(line(p429, 'Civ') === 'None', "AC4: clan 429's panel says Civ None");

  // AC1: the clan the Reach line names.
  const m = /win clan (\d+) at \((-?\d+), (-?\d+)\)/.exec(reach);
  const first = Number(m[1]);
  const firstAt = `${m[2]},${m[3]}`;
  const arrived = await march(army, firstAt);
  const tA = await turn();
  need(arrived, `AC1: army ${army} stands on clan ${first}'s home ${firstAt} after turn ${tA - 1}`);
  const cf = await inspect(`#${first}`);
  need(cf.civ === RED && cf.freed === null, `AC1: inspect gives clan ${first} civ ${cf.civ} the turn the army stands there`);
  const pf = await cmd('select', `#${first}`);
  const civRow = line(pf, 'Civ');
  need(/^Red \(yours\): won by your army on turn \d+$/.test(civRow ?? ''), `AC1: clan ${first}'s panel: Civ "${civRow}"`);
  const jf = await feed(`Clan ${first} joins Red`);
  need(jf.some((t) => t.includes("won by Red's army standing on its home")), `AC1: the feed: "${jf[0]}"`);
  await cmd('shot', 'won', '0.5');
  copyFileSync(join(dir, 'won.png'), join(here, 'page-won.png'));

  // AC2: a Blue clan off Blue's capital, nearest Red's capital; the next if Blue's army holds it or the march fails.
  // The marcher is the first army; if it is gone or cut off, a fresh warrior raised at the capital.
  // Blue's clans lie 13 or more steps from Red's capital at first, past a lone warrior's pack, so the script waits
  // (a turn at a time, at most 60) for a Blue clan off Blue's capital within 9 steps of the marcher or of Red's
  // capital, with no Blue army on its home; then marches. The marcher is the first army; if it is gone or cut off, a
  // fresh warrior raised at the capital. A march that fails (Blue's army holds the home, or the warrior starves) waits
  // for the next.
  const blueCap = (await inspect(`#${BLUE}`)).state.capital;
  const redCap = (await inspect(`#${RED}`)).at;
  const tFirst = tA;
  let target = null;
  let marcher = army;
  const tried = new Set();
  for (let waited = 0; !target && waited < 60; waited++) {
    let u = await inspect(`#${marcher}`).catch(() => null);
    let cut = u ? /Cut off|Hungry/.test((await cmd('select', `#${marcher}`)).split('\n').find((l) => l.startsWith('panel:'))) : true;
    if (cut) {
      await cmd('select', `#${RED}`);
      const was = new Set((await rows('units')).map((x) => x.id));
      await cmd('stepper', 'Raise…', '1', 'warriors', 'go');
      const fresh = (await rows('units')).find((x) => !was.has(x.id) && /kind camp/.test(x.line))?.id;
      say(`  turn ${await turn()}: army ${marcher} is ${u ? 'cut off or hungry' : 'gone'}: Raise… 1 warriors at the capital gives army ${fresh}`);
      if (fresh != null) {
        marcher = fresh;
        u = await inspect(`#${marcher}`);
        cut = false;
      }
    }
    const from = u && !cut ? u.at : redCap;
    const units = await rows('units');
    const blueOn = new Set(units.filter((x) => / civ 454, kind camp/.test(x.line)).map((x) => `${x.q},${x.r}`));
    const near = [];
    for (const c of await rows('clans')) {
      if (tried.has(c.id) || blueOn.has(`${c.q},${c.r}`)) continue;
      const k = await inspect(`#${c.id}`);
      // `list clans` gives where a clan is; its home is `inspect`'s `at`.
      if (k.civ === BLUE && k.at.tile !== blueCap) near.push({ id: c.id, q: k.at.q, r: k.at.r, d: hexd(k.at, from) });
    }
    // Hex steps mislead across water: the army's Move to… gives the march in turns. The nearest 12 are asked.
    near.sort((x, y) => x.d - y.d || x.id - y.id);
    const who = u && !cut ? marcher : null;
    for (const c of near.slice(0, 12)) {
      if (who == null) break;
      await cmd('select', `#${who}`);
      await cmd('button', 'Move to…');
      const p = await cmd('click', `${c.q},${c.r}`);
      await cmd('key', 'Escape');
      c.turns = Number(/Marching to [^:]*: (\d+) turns?/.exec(p)?.[1] ?? 99);
    }
    if (waited % 10 === 0) say(`  t${await turn()} army ${marcher} ${u ? (cut ? "cut/hungry" : "ok") : "gone"}; Blue clans ${near.length}: ${near.slice(0, 6).map((c) => `${c.id} ${c.d}st ${c.turns ?? "-"}t`).join(", ")}`);
    if (who != null) {
      near.splice(0, near.length, ...near.filter((c) => c.turns <= 6).sort((x, y) => x.turns - y.turns || x.id - y.id));
    } else near.splice(0, near.length, ...near.filter((c) => c.d <= 9));
    if (who != null && !near.length) {
      // Nothing near: the army goes home and waits there.
      await cmd('select', `#${who}`);
      await cmd('button', 'Move to…');
      await cmd('click', `${redCap.q},${redCap.r}`);
      await cmd('key', 'Escape');
    }
    if (!near.length) {
      await cmd('end');
      continue;
    }
    const c = near[0];
    tried.add(c.id);
    say(`  turn ${await turn()}: Blue's clan ${c.id} at (${c.q}, ${c.r}), ${c.turns ?? '?'} turns' march (${c.d} steps) from army ${marcher}`);
    if (!(await march(marcher, `${c.q},${c.r}`, 12))) {
      say(`  army ${marcher} did not reach clan ${c.id}'s home`);
      continue;
    }
    const k = await inspect(`#${c.id}`).catch(() => null);
    if (!k) say(`  clan ${c.id} is gone (merged or divided away) by the time army ${marcher} stands there`);
    else if (k.civ === null && k.freed === RED) target = c;
    else if (k) say(`  on clan ${c.id}'s home: civ ${k.civ}, freed ${k.freed} (a Blue army there too, or it changed before we came)`);
  }
  need(target != null, `AC2: army ${marcher} frees a Blue clan (${target ? `clan ${target.id} at (${target.q}, ${target.r})` : 'none'})`);
  if (target) {
    const k1 = await inspect(`#${target.id}`);
    need(k1.civ === null && k1.freed === RED, `AC2, D7: after the first turn inspect gives clan ${target.id} civ ${k1.civ}, freed ${k1.freed}`);
    const p1 = await cmd('select', `#${target.id}`);
    need(line(p1, 'Civ') === 'None', `D7: the panel's Civ "${line(p1, 'Civ')}"`);
    need(line(p1, 'Freed') === 'Freed by you: one more turn with an army on its home makes it yours', `D7: the panel's Freed "${line(p1, 'Freed')}"`);
    const fl = await feed(`Clan ${target.id} is freed from Blue`);
    need(fl.some((t) => t.includes("by Red's army: one more turn makes it Red's")), `D7: the feed: "${fl[0]}"`);
    await cmd('shot', 'freed', '0.5');
    copyFileSync(join(dir, 'freed.png'), join(here, 'page-freed.png'));
    // The text view of the same game: the page's save, resumed by `sansfiat play`.
    await cmd('save', join(dir, 'freed.json'));
    const tv = spawnSync(cli, ['play', '--game', join(dir, 'freed.json')], { input: '', encoding: 'utf8' }).stdout;
    const tl = tv.split('\n').find((l) => l.includes(`clan ${target.id}`) && /freed by you/.test(l));
    need(!!tl, `D7: the text view's line: "${tl?.trim()}"`);
    const claimWords = tv.split('\n').filter((l) => /claim[^\n]*(brings|makes)[^\n]*clan|clan[^\n]*joins[^\n]*claim/i.test(l));
    need(claimWords.length === 0, `AC4: the text view has ${claimWords.length} lines with a claim bringing a clan`);
    // A clan may move its home (clanMoved): the army follows it, and the clan is Red's the turn it ends there alone.
    let ended = (await cmd('end')).split('\n')[0];
    for (let k = 0; k < 6; k++) {
      const c = await inspect(`#${target.id}`).catch(() => null);
      const a = await inspect(`#${marcher}`).catch(() => null);
      if (!c || !a || c.civ !== null || c.at.tile === a.at.tile) break;
      say(`  turn ${c.turn}: clan ${target.id} moved its home to (${c.at.q}, ${c.at.r}) (${c.notes.find((n) => /moved its home/.test(n.text))?.text ?? ''}); the army follows`);
      await march(marcher, `${c.at.q},${c.at.r}`, 4);
      ended = (await cmd('end')).split('\n')[0];
    }
    const m2 = await inspect(`#${marcher}`).catch(() => null);
    const there = (await rows('units')).filter((x) => x.q === target.q && x.r === target.r && /kind camp/.test(x.line)).map((x) => x.line);
    say(`  after the second turn: army ${marcher} at ${m2 ? `(${m2.at.q}, ${m2.at.r})` : 'gone'}; armies on the home: ${there.join('; ') || 'none'}`);
    const k2 = await inspect(`#${target.id}`);
    say(`  ${ended}; turn ${k2.turn}; clan ${target.id}'s home ${k2.state.home}, at tile ${k2.at.tile}; its latest events: ${k2.events.slice(0, 3).map((e) => `${e.turn} ${e.text}`).join(' | ')}`);
    need(k2.civ === RED && k2.freed === null, `AC2: after the second turn on its home inspect gives clan ${target.id} civ ${k2.civ}, freed ${k2.freed}`);
    const p2 = await cmd('select', `#${target.id}`);
    need(/^Red \(yours\): won by your army on turn \d+$/.test(line(p2, 'Civ') ?? '') && line(p2, 'Freed') == null, `AC2: the panel: Civ "${line(p2, 'Civ')}", no Freed line`);
    const jl = await feed(`Clan ${target.id} joins Red`);
    need(jl.some((t) => t.includes("won by Red's army")), `AC2: the feed: "${jl[0]}"`);
  }

  // AC3: the first clan, ten turns after the army left it.
  const left = await turn(); // `end N` stops at a new alert, so a turn at a time
  for (let k = left; k < tFirst + 10; k++) await cmd('end');
  const cf2 = await inspect(`#${first}`);
  need(cf2.civ === RED, `AC3: clan ${first} is Red's on turn ${await turn()}, ${(await turn()) - tFirst} turns after the army left it (civ ${cf2.civ})`);

  // AC6: Red's Standing is the people of its clans and units over everyone's.
  civ = await cmd('select', `#${RED}`);
  const chip = Number(/Red ([\d.]+)%/.exec(civ.split('\n')[0])[1]);
  let mine = 0;
  let all = 0;
  for (const c of await rows('clans')) {
    const k = await inspect(`#${c.id}`);
    const p = k.state.people;
    all += p;
    if (k.civ === RED) mine += p;
  }
  for (const u of await rows('units')) {
    const k = await inspect(`#${u.id}`);
    const p = Number(/people ([\d.]+)/.exec(u.line)[1]);
    all += p;
    if (k.state?.civ === RED || / civ 453,/.test(u.line)) mine += p;
  }
  const sum = (100 * mine) / all;
  need(Math.abs(sum - chip) < 0.1, `AC6: Red's clans and units ${mine.toFixed(1)} over everyone's ${all.toFixed(1)} is ${sum.toFixed(2)}%; the top bar says ${chip}%`);
  say(`Turn ${await turn()}, ${(await turn()) - pick} turns past the pick.`);
} catch (e) {
  need(false, `the script stopped: ${e.message.split('\n')[0]}`);
} finally {
  await cmd('stop').catch(() => {});
  child.kill();
}

if (watch) {
  // D6: small 2 watched, no civ led, 60 turns from the pick.
  child = await startPage('?size=small&seed=2&run=1');
  try {
    await lead('watch');
    await cmd('press', '#feedtoggle');
    const pick = await (async () => (await inspect(`#${RED}`)).turn)();
    say(`\n## D6: small 2 watched, no civ led, 60 turns from the pick (turn ${pick})\n`);
    const joined = new Set();
    const freed = new Set();
    for (let k = 0; k < 60; k++) {
      await cmd('end');
      for (const t of await feed("army standing on its home")) joined.add(t);
      for (const t of await feed('is freed from')) freed.add(t);
      if (k === 29 || k === 59) {
        await cmd('shot', `watch-${k + 1}`, '0.5');
      }
    }
    const per = (set, re) => {
      const c = {};
      for (const t of set) {
        const m = re.exec(t);
        if (m) c[m[1]] = (c[m[1]] ?? 0) + 1;
      }
      return c;
    };
    const j = per(joined, /joins (\w+): won by/);
    const f = per(freed, /by (\w+)'s army/);
    say(`Feed, ${pick + 1} to ${pick + 60}: clans joined by army ${JSON.stringify(j)}; freed by ${JSON.stringify(f)}`);
    for (const t of [...joined].slice(0, 4).concat([...freed].slice(0, 4))) say(`  ${t}`);
    for (const c of ['Red', 'Blue', 'Gold']) need((j[c] ?? 0) > 0, `D6: the feed shows ${c}'s armies winning clans (${j[c] ?? 0})`);
    // Each AI civ's armies: their panels' latest reason.
    for (const u of (await rows('units')).filter((u) => /kind camp/.test(u.line))) {
      const p = await cmd('select', `#${u.id}`);
      const why = p.split('\n').find((l) => l.trim().startsWith('because'));
      say(`  ${p.split('\n').find((l) => l.startsWith('panel:'))?.slice(7)}: ${why?.trim()}`);
    }
    copyFileSync(join(dir, 'watch-60.png'), join(here, 'page-watch-60.png'));
  } catch (e) {
    need(false, `the watch stopped: ${e.message.split('\n')[0]}`);
  } finally {
    await cmd('stop').catch(() => {});
    child.kill();
  }
}

const md = join(here, 'page.md');
writeFileSync(
  md,
  `# #638 page readings (build-5): \`page-small2.mjs\`${watch ? ' --watch' : ''}\n\nWhat the script saw, line by line (ok / MISS). Shots: \`page-won.png\` (clan won by the army), \`page-freed.png\` (a Blue clan freed)${watch ? ', `page-watch-60.png` (the watch at 60 turns)' : ''}.\n\n${seen.join('\n')}\n\n${failed ? `${failed} MISS` : 'All ok.'}\n`,
);
console.log(failed ? `${failed} miss(es)` : 'all ok');
process.exit(failed ? 1 : 0);
