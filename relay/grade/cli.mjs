// CLI checks: what only the text view and the sweep can show, read from a build's `sansfiat` binary.
//
// A `kind: "cli"` check is one of
//   {text: {...}}   a game played through `sansfiat play` (lines on stdin, the view after each) and read:
//     game: {seed, size, civ, noFight}   the new game's arguments
//     raise: N                           warriors raised into one army at the led civ's capital
//     march: TILE                        the army first marches toward the nearest rival home its supply reaches on the base, then on the nearest rival clan within four steps
//     turns: N                           the most turns to play
//   and expects, each by value:
//     {listedClansNamed: true}           every clan the view lists (a `clan N at` line) names its civ: the civ's name or id,
//                                        `yours` for the led civ, `unaligned` or `freed` for none
//     {freedClan: "one more turn"}       the clan the army freed has a line in the view with `turn` beside the led civ's name
//                                        or a synonym of the bench's, where the view says one more turn makes it the army's
//   {sweep: {...}}  `sansfiat sweep --judge --json`: each map's led civ has a row whose key names reach, with a Standing and a rank
//                   (the binary is built with the sweep's maps cut to the small ones, by `smallSweep`)
//
// A game where the clan is never freed gives "not reached", not "not met".
import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { turnBeside } from './page.mjs';
import { findField, findValue } from './facts.mjs';
import { readJson } from './rules.mjs';

const run = (cli, args, input = '') => {
  const r = spawnSync(cli, args, { input, encoding: 'utf8', maxBuffer: 256 * 1024 * 1024 });
  return { out: (r.stdout ?? '') + (r.stderr ?? ''), status: r.status };
};

/** The view's lines grouped under the unindented line before them: `{header, line}` for each indented line. */
export function viewLines(text) {
  const out = [];
  let header = '';
  for (const l of text.split('\n')) {
    if (!l.trim()) continue;
    if (/^\s/.test(l)) out.push({ header, line: l });
    else header = l;
  }
  return out;
}

/** The ids of the clans a view lists (`  clan N at …`), in order, once each. */
export function listedClans(text) {
  const ids = [];
  for (const { line } of viewLines(text)) {
    const m = /^\s+clan (\d+) at /.exec(line);
    if (m && !ids.includes(Number(m[1]))) ids.push(Number(m[1]));
  }
  return ids;
}

/** Whether `context` (a clan's line with its header) names the clan's civ: by name, by `civ ID`, `yours` for the led civ,
 *  `unaligned` / `none` for no civ. `civs` is `{name: id}`. */
export function namesCiv(context, civ, civs, lead) {
  const low = context.toLowerCase();
  if (civ === null) return /\b(unaligned|none|nobody|no civ|freed)\b/.test(low);
  if (/\bunaligned\b/.test(low)) return false;
  const name = Object.keys(civs).find((n) => civs[n] === civ);
  const byName = name && new RegExp(`\\b${name.toLowerCase()}\\b`).test(low);
  const byId = new RegExp(`\\bcivs? ${civ}\\b`).test(low);
  const mine = civ === lead && /\byour(s)?\b/.test(low);
  return Boolean(byName || byId || mine);
}

/** The last view in a call's output (a call prints the game's view as it resumes, then one after each line). */
export function lastView(text) {
  const at = text.lastIndexOf('\nturn ');
  return at >= 0 ? text.slice(at + 1) : text;
}

/** A clan's civ from its inspect: the top-level `civ`, or the state's (a build may give either). */
export const civOf = (c) => (c && 'civ' in c ? c.civ : c?.state?.civ);

const inspect = (cli, game, target) => {
  const r = run(cli, ['inspect', game, target, '--compact']);
  try {
    return JSON.parse(r.out);
  } catch {
    return { error: r.out.trim().slice(0, 200) };
  }
};

/** Plays the check's game. `{reached, view, clan, civs, lead, turns, why}`: `view` is the text view the turn the army
 *  has stood on a rival's clan home for one turn, which is when the clan is freed. */
export function playGame(cli, spec, work) {
  const game = join(work, 'game.json');
  const g = spec.game;
  const args = ['play', '--game', game, '--seed', String(g.seed), '--size', g.size, '--civ', String(g.civ)];
  if (g.noFight) args.push('--no-fight');
  const first = run(cli, args, `${JSON.stringify({ type: 'raise', n: spec.raise })}\n`);
  const armyMatch = [...first.out.matchAll(/army (\d+) at/g)].pop();
  if (!armyMatch) return { reached: false, why: `no army after the raise: ${first.out.trim().slice(-200)}` };
  const unit = Number(armyMatch[1]);
  const lead = Number(/leading civ (\d+)/.exec(first.out)?.[1]);
  const civs = Object.fromEntries([...first.out.matchAll(/civ (\d+) (\w+) \d/g)].map((m) => [m[2], Number(m[1])]));
  const send = (line) => lastView(run(cli, ['play', '--game', game], `${line}\n`).out);
  let out = send(JSON.stringify({ type: 'move', unit, to: spec.march }));
  if (/^refused/m.test(out)) return { reached: false, why: `the march was refused: ${/^refused.*$/m.exec(out)[0]}` };
  const clans = JSON.parse(run(cli, ['inspect', game, '--list', 'clans', '--compact']).out).rows;
  const steps = (a, b) => Math.max(Math.abs(a.q - b.q), Math.abs(a.r - b.r), Math.abs(a.q + a.r - b.q - b.r));
  let target = null;
  let aimed = spec.march;
  for (let t = 0; t < spec.turns; t++) {
    out = send('end');
    if (/^refused/m.test(out)) return { reached: false, why: `ending the turn was refused: ${/^refused.*$/m.exec(out)[0]}` };
    const army = inspect(cli, game, `#${unit}`);
    if (process.env.GRADE_TRACE) console.error(`turn ${t}: army ${army.error ?? army.at.tile} target ${target} aimed ${aimed}`);
    if (army.error) return { reached: false, why: `the army is gone: ${army.error}` };
    if (target !== null) {
      const c = inspect(cli, game, `#${target}`);
      if (process.env.GRADE_TRACE) console.error(`  clan ${target}: ${c.error ?? `civ ${civOf(c)} at ${c.at.tile} freed ${JSON.stringify(c.freed ?? c.state?.freed)}`}; army ${army.state?.people ?? ''} ${army.doing ?? ''}`);
      if (c.error) {
        target = null;
      } else {
        // Freed: no civ, and a field other than the civ's holds the led civ's id (the civ that freed it).
        const freed = civOf(c) === null && findValue({ ...c, events: undefined }, lead).some((p) => !/(^|\.)(civ|landCiv)$/.test(p));
        if (freed) return { reached: true, view: out, clan: target, civs, lead, turns: t + 1, game };
        if (civOf(c) === lead) return { reached: false, why: `clan ${target} was already the led civ's when the view was read` };
        if (c.at.tile !== aimed) {
          aimed = c.at.tile;
          send(JSON.stringify({ type: 'move', unit, to: aimed }));
        }
      }
    }
    if (target === null) {
      // The nearest rival's clan within four steps of the army: a clan with a civ that is not the led civ's.
      const near = clans.map((r) => ({ ...r, d: steps(r.at, army.at) })).filter((r) => r.d <= 4).sort((x, y) => x.d - y.d || x.id - y.id);
      for (const r of near.slice(0, 10)) {
        const c = inspect(cli, game, `#${r.id}`);
        if (c.error || civOf(c) === null || civOf(c) === undefined || civOf(c) === lead) continue;
        target = r.id;
        aimed = c.at.tile;
        send(JSON.stringify({ type: 'move', unit, to: aimed }));
        break;
      }
    }
  }
  return { reached: false, why: target === null ? "no rival clan came within four steps of the army" : `the army did not free clan ${target} within ${spec.turns} turns` };
}

/** The words around the first synonym or `turn` in a line. */
const snippet = (line, syn) => {
  const low = line.toLowerCase();
  const at = Math.max(0, ...[...syn, 'turn'].map((w) => low.indexOf(w.toLowerCase())).filter((i) => i >= 0).slice(0, 1));
  return line.slice(Math.max(0, at - 40), at + 100).trim();
};

/** Evaluates a text check's expects on a played game: `[{met, looked, found}]`. */
export function textExpects(cli, spec, played, bench) {
  const out = [];
  for (const e of spec.expect ?? []) {
    if (e.listedClansNamed) {
      const ids = listedClans(played.view);
      const rows = viewLines(played.view);
      const bad = [];
      for (const id of ids) {
        const c = inspect(cli, played.game, `#${id}`);
        if (c.error) {
          bad.push(`clan ${id}: ${c.error}`);
          continue;
        }
        const ctx = rows.filter((r) => new RegExp(`^\\s+clan ${id} at `).test(r.line)).map((r) => `${r.header} ${r.line}`);
        if (!ctx.some((x) => namesCiv(x, civOf(c), played.civs, played.lead))) bad.push(`clan ${id} (civ ${civOf(c) ?? 'none'}): "${(rows.find((r) => new RegExp(`^\\s+clan ${id} at `).test(r.line))?.line ?? '').trim().slice(0, 90)}"`);
      }
      out.push({
        met: ids.length > 0 && bad.length === 0,
        looked: `each clan the text view lists (${ids.length}) names its civ: the name, \`civ ID\`, \`yours\` for the led civ, \`unaligned\` for none`,
        found: ids.length === 0 ? 'the view lists no clans' : bad.length ? `no civ named for ${bad.join('; ')}` : 'every listed clan names its civ',
      });
    } else if (e.freedClan) {
      const id = played.clan;
      const syn = bench.synonyms?.[e.freedClan] ?? [];
      const lines = played.view.split('\n').filter((l) => new RegExp(`\\bclan ${id}\\b`, 'i').test(l));
      const hit = lines.find((l) => turnBeside(l, spec.ledName ?? 'Red', syn, 120));
      out.push({
        met: Boolean(hit),
        looked: `a line naming clan ${id} with "turn" beside ${spec.ledName ?? 'Red'} or ${syn.map((s) => `"${s}"`).join(', ')}`,
        found: hit ? snippet(hit, syn) : `${lines.length} line(s) name clan ${id}: ${lines.map((l) => l.trim().slice(0, 100)).join(' | ')}`,
      });
    }
  }
  return out;
}

/** For each led civ of each map in a `sweep --judge --json` report: its row whose key names reach (`row` is null when it
 *  has none), at `maps[i].led[j].<key>`. */
export function reachRows(report) {
  const out = [];
  (report.maps ?? []).forEach((m, i) =>
    (m.led ?? []).forEach((l, j) => {
      const key = Object.keys(l).find((k) => /reach/i.test(k) && l[k] && typeof l[k] === 'object');
      out.push({ path: `maps[${i}].led[${j}]${key ? `.${key}` : ''}`, row: key ? l[key] : null });
    }),
  );
  return out;
}

const finite = (x) => typeof x === 'number' && Number.isFinite(x);

/** Whether a `reach` row has a Standing and a rank (fields named by value: a standing is a number in 0..1, a rank an
 *  integer ≥ 1, found by their names). */
export function reachOk(row) {
  const standing = findField(row, 'standing').some((h) => finite(h.value)) || Object.keys(row).some((k) => /standing|share/i.test(k) && finite(row[k]));
  const rank = findField(row, 'rank').some((h) => Number.isInteger(h.value) && h.value >= 1) || Object.keys(row).some((k) => /rank|place/i.test(k) && Number.isInteger(row[k]));
  return { standing, rank };
}

const RETRO = /pub const RETRO: \[\(&str, &\[u32\]\); \d+\] = \[(\("small", &\[[\d, ]+\]\)).*\];/;

/** Cuts the retro maps a build's sweep plays to the small ones, in `engineDir`'s source, before its CLI is built: the
 *  sweep check reads each row's shape, which the medium and large maps only repeat. False, and no change, when the
 *  list isn't where it was. */
export function smallSweep(engineDir) {
  const file = join(engineDir, 'core/src/stage.rs');
  const src = readFileSync(file, 'utf8');
  if (!RETRO.test(src)) return false;
  writeFileSync(file, src.replace(RETRO, 'pub const RETRO: [(&str, &[u32]); 1] = [$1];'));
  return true;
}

/** Runs a benchmark's `kind: "cli"` checks on the build whose binary is `cli`. `only` lists check ids. */
export function runCli(cli, benchDir, outDir, only = null, sweepFile = null) {
  const rules = readJson(join(benchDir, 'rules.json'));
  const bench = readJson(join(benchDir, 'bench.json'));
  const results = [];
  const games = new Map();
  for (const c of rules.filter((x) => x.kind === 'cli' && (!only || only.includes(x.id)))) {
    const r = { id: c.id, line: c.line, group: c.group ?? c.id };
    try {
      if (c.text) {
        const key = JSON.stringify([c.text.game, c.text.raise, c.text.march, c.text.turns]);
        if (!games.has(key)) {
          const work = mkdtempSync(join(tmpdir(), 'grade-cli-'));
          games.set(key, playGame(cli, c.text, work));
        }
        const played = games.get(key);
        if (!played.reached) {
          Object.assign(r, { met: false, notReached: true, looked: 'a game where the army frees a rival clan', found: `not reached: ${played.why}` });
        } else {
          const ex = textExpects(cli, c.text, played, bench);
          Object.assign(r, { met: ex.length > 0 && ex.every((e) => e.met), looked: ex.map((e) => e.looked).join('; '), found: ex.map((e) => `${e.met ? 'ok' : 'not'}: ${e.found}`).join('; ') });
        }
        if (played.view && outDir) {
          mkdirSync(join(outDir, 'text'), { recursive: true });
          writeFileSync(join(outDir, 'text', `${c.id}.txt`), played.view);
          r.view = `text/${c.id}.txt`;
        }
      } else if (c.sweep) {
        let text;
        if (sweepFile && existsSync(sweepFile)) text = readFileSync(sweepFile, 'utf8');
        else {
          const s = run(cli, ['sweep', '--judge', '--json']);
          text = s.out;
          if (outDir) {
            mkdirSync(outDir, { recursive: true });
            writeFileSync(join(outDir, 'sweep.json'), text);
          }
        }
        const report = JSON.parse(text);
        const rows = reachRows(report);
        const ok = rows.map((x) => ({ ...x, ...(x.row ? reachOk(x.row) : { standing: false, rank: false }) }));
        const good = ok.filter((x) => x.standing && x.rank);
        Object.assign(r, {
          met: rows.length > 0 && good.length === rows.length,
          looked: 'a row whose key names reach, with a Standing and a rank, for each led civ of each map',
          found: rows.length === 0 ? 'the report has no led civs' : `${good.length} of ${rows.length} led civs have a reach row with a Standing and a rank${good.length < rows.length ? `; lacking: ${ok.filter((x) => !(x.standing && x.rank)).slice(0, 3).map((x) => x.path).join(', ')}` : ''}`,
        });
      }
    } catch (err) {
      Object.assign(r, { met: false, looked: 'the check runs', found: String(err.message ?? err), error: String(err.message ?? err) });
    }
    results.push(r);
  }
  return results;
}
