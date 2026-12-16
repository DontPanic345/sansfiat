// #639 build-4: the clan front on the page, as a player and as a watcher. Three parts, each short:
//   capture  small 2, lead Red: raise one warrior, select its army, Move to the nearest unaligned non-capital clan home,
//            end until it arrives, read the clan each end (panel and inspect), hold one end, leave and read it twice more.
//            Saves the led game at the capture (front-capture.save.json).
//   release  small 6, lead Red (a guard stays at the capital): Move to the nearest aligned rival clan's home, read it at the
//            freeing and at the winning, saving both turns (front-release.save.json, front-won.save.json).
//   watch    small 2 and small 6 watched, every civ the planner's: each end reads every army's reasons (the panel's
//            `game.inspect('#ID').notes`), follows the first decision of each kind (goes to a home, stands on an own
//            home, stays one more end) and the clan it names until it is won, kept or lost.
// The saves are compared with the text view and `inspect` of the CLI (the `sansfiat` binary in engine/target/release).
// Prints each reading; exit 1 on a failed check.
//   node relay/specs/639/play-front.mjs [--out DIR] [--only capture|release|watch]
import { execFileSync } from 'node:child_process';
import { copyFileSync, mkdirSync, mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { open, lead, raiseArmy } from '../../../engine/www/play.mjs';

const args = process.argv.slice(2);
const flag = (name) => {
  const i = args.indexOf(name);
  return i >= 0 ? args.splice(i, 2)[1] : null;
};
const out = resolve(flag('--out') ?? mkdtempSync(join(tmpdir(), 'play-front-')));
const only = flag('--only');
mkdirSync(out, { recursive: true });
const bin = resolve(import.meta.dirname, '../../../engine/target/release/sansfiat');

let failed = false;
const need = (ok, msg) => {
  if (!ok) {
    console.error(`front: ${msg}`);
    failed = true;
  } else console.log(`ok      ${msg}`);
};
const say = (msg) => console.log(`        ${msg}`);
const frames = 'new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))';

/** The CLI's reading of a saved game: `inspect` of the clan, and the text view (`play --game` on a copy). */
const cli = (save, clan) => {
  const inspect = JSON.parse(execFileSync(bin, ['inspect', save, `#${clan}`], { encoding: 'utf8' }));
  const copy = join(out, `view-${Date.now()}.json`);
  copyFileSync(save, copy);
  const view = execFileSync(bin, ['play', '--game', copy], { input: 'view\n', encoding: 'utf8', maxBuffer: 1 << 26 });
  return { civ: inspect.civ ?? null, freedBy: inspect.freedBy ?? null, view };
};

/** Selects clan `id` on its home `tile` and reads its panel. */
const panelOf = async (page, id, tile) => {
  for (let n = 0; n < 8 && (await page.data()).selected !== `clan:${id}`; n++) {
    await page.click(tile);
    await page.eval(frames);
  }
  return page.panel();
};
const num = (p, label) => p?.numbers.find((n) => n.label === label)?.value ?? null;
const reading = async (page, id) => {
  const k = await page.eval(`game.inspect('#${id}')`);
  return { turn: await page.eval('game.view().turn'), civ: k.civ ?? null, freedBy: k.freedBy ?? null, people: k.people };
};
const aligned = (page, me) =>
  page.eval(`Object.values(game.view().clans).filter((k) => k.civ === ${me}).reduce((a, k) => a + k.people, 0)`);
const selectArmy = async (page, id) => {
  const tile = await page.eval(`game.view().units[${id}].tile`);
  for (let n = 0; n < 8 && (await page.data()).selected !== `unit:${id}`; n++) {
    await page.click(tile);
    await page.eval(frames);
  }
};
const moveTo = async (page, id, tile) => {
  await selectArmy(page, id);
  await page.button('Move to…');
  await page.click(tile);
  await page.eval(frames);
};

// ---- capture: small 2, the player's walk ---------------------------------------------------------------------------

const capturePart = async () => {
  const page = await open('');
  try {
    await lead(page, { seed: 2, civ: 'Red' });
    const me = await page.eval('game.view().player');
    const people = await raiseArmy(page, { warriors: 1 });
    say(`Red (${me}) raised ${people.toFixed(1)} person into an army on turn ${await page.eval('game.view().turn')}`);
    const t = await page.eval(`(() => { const v = game.view(), L = game.layout();
      const u = Object.values(v.units).find((x) => x.civ === ${me} && x.kind === 'camp');
      const cap = v.civs[${me}].capital;
      const d = (a, b) => { const dq = L.q[a] - L.q[b], dr = L.r[a] - L.r[b]; return (Math.abs(dq) + Math.abs(dr) + Math.abs(dq + dr)) / 2; };
      const ks = Object.values(v.clans).filter((k) => k.civ == null && k.home !== cap).sort((a, b) => d(u.tile, a.home) - d(u.tile, b.home) || a.id - b.id);
      return { army: u.id, from: u.tile, clan: ks[0].id, home: ks[0].home, steps: d(u.tile, ks[0].home) }; })()`);
    say(`target: unaligned clan ${t.clan} at tile ${t.home}, ${t.steps} steps from army ${t.army}`);
    const before = await reading(page, t.clan);
    const mine0 = await aligned(page, me);
    let p = await panelOf(page, t.clan, t.home);
    say(`before: ${JSON.stringify(before)}; panel Civ ${num(p, 'Civ')}, On its home ${num(p, 'On its home')}`);
    need(before.civ == null && before.freedBy == null && num(p, 'Civ') === 'Unaligned', `clan ${t.clan} is unaligned before the march and its panel says so`);

    await moveTo(page, t.army, t.home);
    need((await page.eval(`game.view().units[${t.army}].dest`)) === t.home, 'the army marches to the clan\'s home');
    let arrived = null;
    for (let n = 0; n < 16 && !arrived; n++) {
      await page.button('End turn');
      const k = await reading(page, t.clan);
      const at = await page.eval(`game.view().units[${t.army}]?.tile ?? null`);
      p = await panelOf(page, t.clan, t.home);
      say(`end → turn ${k.turn}: army at ${at}, clan civ ${k.civ} freedBy ${k.freedBy}; panel Civ ${num(p, 'Civ')}, On its home ${num(p, 'On its home')}`);
      if (at === t.home) arrived = k;
    }
    need(arrived?.civ === me, `the army ending alone on the home won clan ${t.clan} the end it arrived`);
    need(num(p, 'Civ') === 'Red (yours)' && !p.numbers.some((n) => n.label === 'Next end'), 'the panel says Red (yours) and offers no Next end');
    const mine1 = await aligned(page, me);
    say(`Red's clan people ${mine0.toFixed(1)} → ${mine1.toFixed(1)} (clan ${t.clan} has ${(await page.eval(`game.view().clans[${t.clan}].people`)).toFixed(1)}; the rest is the market's: leanings joined in the same turns)`);
    need(mine1 > mine0 + 1, 'the walk gained the clan\'s people for Red');
    await page.shot(join(out, 'front-capture.png'), 1);
    const save = join(out, 'front-capture.save.json');
    writeFileSync(save, JSON.stringify(await page.eval('game.save()')));
    const c = cli(save, t.clan);
    need(c.civ === me && c.freedBy == null, `the CLI's inspect of the capture save reads clan ${t.clan} as Red's`);
    need(new RegExp(`civ ${me} Red[^\\n]*\\b${t.clan}@`).test(c.view), 'the text view of the capture save lists the clan under Red in the roster');

    // Hold one end, then leave: the win is kept either way.
    await page.button('End turn');
    const held = await reading(page, t.clan);
    const away = await page.eval(`(() => { const L = game.layout(), T = game.terrain(), h = ${t.home};
      const d = (i) => { const dq = L.q[i] - L.q[h], dr = L.r[i] - L.r[h]; return (Math.abs(dq) + Math.abs(dr) + Math.abs(dq + dr)) / 2; };
      return L.q.map((q, i) => i).find((i) => d(i) === 1 && T[L.terrain[i]].land); })()`);
    await moveTo(page, t.army, away);
    await page.button('End turn');
    await page.button('End turn');
    const left = await reading(page, t.clan);
    say(`held one end: civ ${held.civ}; left for two ends: civ ${left.civ}`);
    need(held.civ === me && left.civ === me, 'holding or leaving afterwards changes nothing: a won clan stays won');
    need(page.errors().length === 0, `the page has no errors${page.errors().length ? `: ${page.errors().join('; ')}` : ''}`);
  } finally {
    await page.close();
  }
};

// ---- release: small 6, the freeing and the winning ------------------------------------------------------------------

const releasePart = async () => {
  const page = await open('');
  try {
    await lead(page, { seed: 6, civ: 'Red' });
    const me = await page.eval('game.view().player');
    await raiseArmy(page, { warriors: 3 });
    const cap = await page.eval(`game.view().civs[${me}].capital`);
    const marcher = await page.eval(`Object.values(game.view().units).find((u) => u.civ === ${me} && u.kind === 'camp').id`);
    const guard = () => page.eval(`Object.values(game.view().units).filter((u) => u.civ === ${me} && u.kind === 'camp' && u.id !== ${marcher}).reduce((a, u) => a + u.people, 0)`);
    for (let n = 0; n < 40 && (await guard()) < 3; n++) {
      for (let k = 0; k < 8 && (await page.data()).selected !== `civ:${me}`; k++) {
        await page.click(cap);
        await page.eval(frames);
      }
      if (!(await page.stepper('Raise…', { n: 1, option: 'warriors', go: true })).go) await page.button('End turn');
    }
    say(`a guard of ${(await guard()).toFixed(1)} people stays at the capital`);
    const t = await page.eval(`(() => { const v = game.view(), L = game.layout(); const u = Object.values(v.units).find((x) => x.id === ${marcher});
      const d = (a, b) => { const dq = L.q[a] - L.q[b], dr = L.r[a] - L.r[b]; return (Math.abs(dq) + Math.abs(dr) + Math.abs(dq + dr)) / 2; };
      const ks = Object.values(v.clans).filter((k) => k.civ != null && k.civ !== ${me}).sort((a, b) => d(u.tile, a.home) - d(u.tile, b.home) || a.id - b.id);
      return { army: u.id, clan: ks[0].id, home: ks[0].home, civ: ks[0].civ, steps: d(u.tile, ks[0].home) }; })()`);
    say(`target: clan ${t.clan} of civ ${t.civ} at tile ${t.home}, ${t.steps} steps from army ${t.army}`);
    await moveTo(page, t.army, t.home);
    let freed = null;
    for (let n = 0; n < 20 && !freed; n++) {
      await page.button('End turn');
      const k = await reading(page, t.clan);
      if (k.freedBy != null) freed = k;
      if (k.civ === me) break;
    }
    need(freed != null && freed.civ == null && freed.freedBy === me, `the first end alone on the home freed clan ${t.clan} (no civ, freed by Red)`);
    if (!freed) return;
    let p = await panelOf(page, t.clan, t.home);
    need(/^You win it if your army stays alone on its home another turn$/.test(num(p, 'Next end') ?? ''), 'the freed panel says another turn alone wins it for you');
    const release = join(out, 'front-release.save.json');
    writeFileSync(release, JSON.stringify(await page.eval('game.save()')));
    let c = cli(release, t.clan);
    need(c.civ == null && c.freedBy === me, 'the CLI\'s inspect of the release save reads the clan unaligned and freed by Red');
    need(/freed/.test(c.view) && new RegExp(`\\b${t.clan}@`).test(c.view), 'the text view of the release save names the clan in the freed list');
    await page.button('End turn');
    const won = await reading(page, t.clan);
    need(won.civ === me && won.freedBy == null, `one more end alone wins clan ${t.clan} and clears the hint`);
    p = await panelOf(page, t.clan, t.home);
    need(num(p, 'Civ') === 'Red (yours)', 'the panel says Red (yours)');
    const capture = join(out, 'front-won.save.json');
    writeFileSync(capture, JSON.stringify(await page.eval('game.save()')));
    c = cli(capture, t.clan);
    need(c.civ === me && c.freedBy == null, 'the CLI\'s inspect of the capture save reads the clan as Red\'s');
    need(page.errors().length === 0, `the page has no errors${page.errors().length ? `: ${page.errors().join('; ')}` : ''}`);
  } finally {
    await page.close();
  }
};

// ---- watch: the planner's decisions on small 2 and small 6 ----------------------------------------------------------

const KINDS = [
  ['goes', /^goes to clans? ([\d, ]+)'s home at/],
  ['defends', /^stands on clans? ([\d, ]+)'s home at/],
  ['finishes', /^stays on clans? ([\d, ]+)'s home at/],
];

const watchPart = async (seed, turns) => {
  const page = await open(`?size=small&seed=${seed}&run=1`);
  try {
    await page.until("document.body.dataset.phase === 'choose'");
    await page.button('Watch all three');
    await page.until("document.body.dataset.phase === 'main'");
    const counts = { goes: 0, defends: 0, finishes: 0, passes: 0, reasons: {} };
    const follows = [];
    for (let i = 0; i < turns; i++) {
      const turn = await page.eval('game.view().turn');
      await page.button('End turn');
      // What each army was told in the turn that ended: the planner gives its orders inside the end.
      const armies = await page.eval(`(() => { const v = game.view();
        return Object.values(v.units).filter((u) => u.kind === 'camp').map((u) => ({ id: u.id, civ: u.civ, tile: u.tile, dest: u.dest, people: u.people,
          notes: (game.inspect('#' + u.id).notes || []).filter((n) => n.turn === ${turn}).map((n) => n.text) })); })()`);
      for (const a of armies) {
        for (const text of a.notes) {
          for (const [kind, re] of KINDS) {
            const m = re.exec(text);
            if (!m) continue;
            counts[kind]++;
            for (const why of text.matchAll(/passes over [^;]*?: ([^;]+)/g)) {
              counts.passes++;
              const key = why[1].replace(/'s army is there in \d+ turns/, "'s army is there").replace(/ to [A-Z]\w+'s army/, '');
              counts.reasons[key] = (counts.reasons[key] ?? 0) + 1;
            }
            const first = m[1].split(',')[0].trim();
            if (follows.filter((f) => f.kind === kind).length < 2 && !follows.some((f) => f.army === a.id && f.kind === kind)) {
              const clan = (await page.eval(`(() => { try { return game.inspect('#${first}'); } catch { return null; } })()`)) ?? {};
              follows.push({ kind, army: a.id, civ: a.civ, turn, clan: Number(first), text, from: a.tile, dest: a.dest, home0: clan.at?.tile ?? null, civ0: clan.civ ?? null, trail: [] });
            }
          }
        }
      }
      for (const f of follows) {
        if (f.done || f.turn === turn) continue;
        const k = (await page.eval(`(() => { try { return game.inspect('#${f.clan}'); } catch { return null; } })()`)) ?? { gone: true };
        const at = await page.eval(`game.view().units[${f.army}]?.tile ?? null`);
        f.trail.push({ turn, army: at, civ: k.civ ?? null, freedBy: k.freedBy ?? null, gone: !!k.gone });
        if (f.trail.length >= 12) f.done = true;
      }
    }
    return { counts, follows, errors: page.errors() };
  } finally {
    await page.close();
  }
};

const watch = async () => {
  const all = [];
  for (const [seed, turns] of [[2, 80], [6, 200]]) {
    const r = await watchPart(seed, turns);
    all.push(...r.follows);
    say(`small ${seed}, ${turns} ends watched: ${r.counts.goes} decisions to a home, ${r.counts.defends} to stand on an own home, ${r.counts.finishes} to stay one more end; ${r.counts.passes} homes passed over`);
    say(`  reasons: ${JSON.stringify(r.counts.reasons)}`);
    for (const f of r.follows) {
      say(`  ${f.kind} turn ${f.turn}: civ ${f.civ} army ${f.army}: ${f.text.slice(0, 200)}`);
      say(`    follows clan ${f.clan} (civ ${f.civ0} at the decision): ${f.trail.slice(0, 8).map((t) => `${t.turn}:${t.gone ? 'gone' : (t.civ ?? '-')}${t.freedBy ? `(freed by ${t.freedBy})` : ''}@${t.army}`).join(' ')}`);
    }
    need(r.counts.goes > 0 && r.counts.passes > 0, `small ${seed}: the planner chose among feasible homes and named what it passed over`);
    need(r.follows.some((f) => f.kind === 'goes' && f.trail.some((t) => t.civ === f.civ)), `small ${seed}: an army that went to a home had its clan become its civ's`);
    need(r.errors.length === 0, `small ${seed}: no page errors`);
  }
  const of = (kind) => all.filter((f) => f.kind === kind);
  need(of('defends').length > 0, 'an army stood on an own home before a rival\'s arrival, and the clan was its civ\'s through the following ends');
  need(of('defends').every((f) => f.trail.slice(0, 6).every((t) => t.gone || t.civ === f.civ)), 'every clan stood on stayed its civ\'s for the ends after');
  need(of('finishes').length > 0 && of('finishes').every((f) => f.civ0 === f.civ), 'an army stayed one more end on a clan it freed, and the end won it');
};

if (only == null || only === 'capture') await capturePart();
if (only == null || only === 'release') await releasePart();
if (only == null || only === 'watch') await watch();
if (failed) process.exit(1);
console.log(`ok: files in ${out}`);
