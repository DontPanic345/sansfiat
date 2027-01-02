// Joins a run's parts into its results: `results.json` (the scripted scores, byte-for-byte the same for the same head, and
// the times and model scores apart) and `results.md`. `grade.mjs results` calls `buildResults`.
import { copyFileSync, existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { lineVerdicts } from './rules.mjs';

const readJson = (p) => JSON.parse(readFileSync(p, 'utf8'));
const maybe = (p) => (existsSync(p) ? readJson(p) : null);
const VERDICT = ['not met', 'partly', 'met'];

/** A part's folder under `parts`, as the workflow downloads it (`part-NAME`) or flat (`NAME`). */
export const partDir = (parts, name) => [join(parts, `part-${name}`), join(parts, name)].find((d) => existsSync(d)) ?? null;

/** The owner lines' verdicts from every check's result (decision 6), with the Goal as the weakest line and the AI line by decision 17. */
export function lineTable(bench, checks, puzzles, matches) {
  // A check whose game never reached its moment is "not reached", reported but not counted as not met (decision 15).
  const found = lineVerdicts(checks.filter((c) => !c.notReached));
  const lines = {};
  for (const id of Object.keys(bench.lines)) {
    const v = found[id];
    lines[id] = v ? { score: v.score, verdict: v.verdict, checks: v.checks } : { score: null, verdict: 'no check', checks: [] };
  }
  const floor = checks.find((c) => c.id === 'E10');
  const bar = bench.verdicts?.puzzles;
  if (lines.D6 && bar !== undefined) {
    const puz = puzzles?.summary?.mean;
    const gate = puzzles?.summary?.floor?.mean;
    const floorBar = bench.verdicts?.floor;
    const lo = matches?.matches?.lo;
    const holds = { puzzles: puz != null && puz >= bar && (floorBar === undefined || (gate != null && gate >= floorBar)), matches: lo != null && lo > 0.5 };
    const n = Number(holds.puzzles) + Number(holds.matches);
    const score = !floor?.met ? 0 : n === 2 ? 2 : n === 1 ? 1 : 0;
    lines.D6 = {
      score,
      verdict: VERDICT[score],
      checks: [`E10${floor?.met ? '' : ' (not met)'}`, `puzzles ${puz == null ? 'not played' : puz.toFixed(3)} against the bar ${bar}${floorBar === undefined ? '' : `, the floor ${gate == null ? 'not played' : gate.toFixed(3)} against ${floorBar}`}${holds.puzzles ? '' : ' (below)'}`, `matches interval low ${lo ?? 'not played'} against 0.5${holds.matches ? '' : ' (not above)'}`],
      rule: 'decision 17: E10 met, then both of the puzzle bar (with the staged floor) and the interval above 0.5 is met, one is partly, neither is not met',
    };
    const readings = matches?.readings?.lines?.D6;
    if (readings && VERDICT.indexOf(readings) < lines.D6.score) {
      lines.D6.score = VERDICT.indexOf(readings);
      lines.D6.verdict = readings;
      lines.D6.checks.push(`grade.py's D6 readings say ${readings}, which lowers it`);
    }
  }
  const others = Object.entries(lines).filter(([k, v]) => k !== 'Goal' && v.score !== null);
  if (lines.Goal && !found.Goal && others.length) {
    const weakest = Math.min(...others.map(([, v]) => v.score));
    lines.Goal = { score: weakest, verdict: VERDICT[weakest], checks: [`the weakest of the other lines: ${others.filter(([, v]) => v.score === weakest).map(([k]) => k).join(', ')}`] };
  }
  return lines;
}

/** The page checks' verdicts beside a page grade (AC5): `{rows, source}` or null where the bench has none for the head. */
export function agreement(agree, head, checks, byPage = true) {
  const key = Object.keys(agree?.heads ?? {}).find((k) => head.startsWith(k));
  if (!key) return null;
  const g = {};
  for (const r of checks) (g[r.group ?? r.id] ??= []).push(r);
  const entry = agree.heads[key];
  const rows = Object.entries(entry.verdicts).map(([p, graded]) => {
    const rs = g[p];
    const verdict = !rs ? (agree.replaced?.[p] ? 'replaced' : 'no check') : rs.every((r) => r.met) ? 'met' : rs.some((r) => r.met) ? 'partly' : 'not met';
    const agrees = verdict === 'replaced' ? 'replaced' : verdict === graded;
    return { p, graded, grader: verdict, agrees, reason: agrees === true || agrees === 'replaced' ? (agrees === 'replaced' ? agree.replaced[p] : '') : (entry.reasons?.[p] ?? 'no reason given') };
  });
  return { source: entry['page grade'], rows };
}

const mins = (ms) => Math.round((ms / 60000) * 100) / 100;

/** The jobs' minutes from the Actions API's job list. */
export function jobTimes(jobs) {
  const out = {};
  let first = Infinity;
  let last = 0;
  for (const j of jobs?.jobs ?? []) {
    if (!j.started_at) continue;
    const s = Date.parse(j.started_at);
    const e = j.completed_at ? Date.parse(j.completed_at) : Date.now();
    out[j.name] = { minutes: mins(e - s), result: j.conclusion ?? 'running' };
    first = Math.min(first, s);
    last = Math.max(last, e);
  }
  // The workflow runs the scripted jobs side by side after the build: its wall time is the build plus the longest of them.
  const par = ['rules', 'page', 'puzzles', 'cli', 'matches'].map((n) => out[n]?.minutes ?? 0);
  const critical = out.build ? Math.round((out.build.minutes + Math.max(...par)) * 100) / 100 : null;
  return { jobs: out, minutes: last ? mins(last - first) : null, critical, first: last ? new Date(first).toISOString() : null };
}

/** Builds the results from the parts: `{json, md}`. `o` is `{bench, parts, head, patch, decoy, run, jobs, models, agree}`. */
export function buildResults(o) {
  const bench = o.bench;
  const part = (n, f) => (partDir(o.parts, n) ? maybe(join(partDir(o.parts, n), f)) : null);
  const rules = part('rules', 'rules.json');
  const page = part('page', 'page.json');
  const cli = part('cli', 'cli.json');
  const puzzles = part('puzzles', 'puzzles.json');
  const matches = part('matches', 'matches.json');
  const reviewDir = partDir(o.parts, 'review');
  const lookDir = partDir(o.parts, 'look');
  const review = reviewDir && existsSync(join(reviewDir, 'review.md')) ? readFileSync(join(reviewDir, 'review.md'), 'utf8') : null;
  const lookRows = lookDir && existsSync(join(lookDir, 'look.jsonl')) ? readFileSync(join(lookDir, 'look.jsonl'), 'utf8').split('\n').filter(Boolean).map((l) => JSON.parse(l)) : null;
  const checks = [...(rules?.results ?? []), ...(page?.results ?? []), ...(cli?.results ?? [])];
  const missing = ['rules', 'page', 'puzzles', 'cli', 'matches'].filter((n) => !{ rules, page, puzzles, cli, matches }[n]);

  const lines = lineTable(bench, checks, puzzles, matches);
  const agree = !o.patch && (!o.decoy || o.decoy === 'none') ? agreement(o.agree, o.head, [...(page?.results ?? []), ...(cli?.results ?? [])]) : null;
  const { readings, minutes: matchMinutes, compileSeconds, failed, ...matchScores } = matches ?? {};
  const scores = { lines, checks: checks.map(({ id, met, looked, found, line, notReached }) => ({ id, line, met, looked, found, ...(notReached ? { notReached } : {}) })), puzzles, matches: matches ? { ...matchScores, failed } : null, readings: readings ?? null, agreement: agree, missing };
  const reviewScore = review ? ((review.match(/Score:\s*([\d.]+)\s*\/\s*6/i) ?? [])[1] ?? null) : null;
  const model = {
    ran: Boolean(review || lookRows),
    look: lookRows ? { score: lookRows.reduce((s, r) => s + r.rating, 0) / (lookRows.length || 1), ratings: lookRows } : null,
    review: review ? { score: reviewScore == null ? null : Math.round((Number(reviewScore) / 6) * 1000) / 1000, file: 'review.md' } : null,
  };
  const times = { ...jobTimes(o.jobs), matches: { minutes: matchMinutes ?? null, compileSeconds: compileSeconds ?? null } };
  const json = { head: o.head, base: bench.base, patch: o.patch || null, decoy: o.decoy || 'none', run: o.run ?? null, scores, model, times };
  return { json, md: render(json, { bench, review, lookRows, o }), review, lookRows };
}

const pct = (x) => (x == null ? 'n/a' : x.toFixed(3));

function render(j, { bench, review, lookRows, o }) {
  const s = j.scores;
  const md = [];
  const add = (...x) => md.push(...x);
  add(`# Grade of ${j.head.slice(0, 7)}${j.decoy !== 'none' ? ` with the ${j.decoy} decoy` : ''}${j.patch ? ` with ${j.patch}` : ''}`, '');
  add(`- Head: \`${j.head}\``, `- Base: \`${j.base}\``, `- Patch: ${j.patch ? `\`${j.patch}\`` : 'none'}`, `- Decoy: ${j.decoy}`);
  add(`- Run: ${j.run ?? 'run locally'}`, `- Minutes: ${j.times.minutes ?? 'n/a'} from the first job's start to the last job's end, ${j.times.critical ?? 'n/a'} on the critical path, the build then the longest scripted job (${Object.entries(j.times.jobs).map(([n, v]) => `${n} ${v.minutes}`).join(', ') || 'no job times'})`, '');
  if (s.missing.length) add(`**Not graded: ${s.missing.join(', ')} (the part's job gave nothing).**`, '');
  add('## The owner lines', '', '| Line | Verdict | Checks |', '|---|---|---|');
  for (const [id, l] of Object.entries(s.lines)) add(`| ${id} | ${l.verdict} | ${l.checks.join(', ')} |`);
  add('');
  const notMet = s.checks.filter((c) => !c.met && !c.notReached);
  const unreached = s.checks.filter((c) => c.notReached);
  if (notMet.length) {
    add('### Checks not met', '');
    for (const c of notMet) add(`- **${c.id}** (${[].concat(c.line).join(', ')}): looked for ${c.looked}. Found: ${c.found}`);
    add('');
  }
  if (unreached.length) add(`Not reached, so not counted: ${unreached.map((c) => `${c.id} (${c.found})`).join('; ')}`, '');
  if (s.agreement) {
    add(`## The page checks beside the page grade (${s.agreement.source})`, '', '| P | Page grade | Grader | Agree |', '|---|---|---|---|');
    for (const r of s.agreement.rows) add(`| ${r.p} | ${r.graded} | ${r.grader} | ${r.agrees === true ? 'yes' : r.agrees === 'replaced' ? `replaced: ${r.reason}` : `no: ${r.reason}`} |`);
    add('');
  }
  add('## The puzzles', '');
  const pz = s.puzzles;
  if (pz?.summary) {
    add(`Score ${pct(pz.summary.mean)} over ${pz.summary.n} puzzles (${Object.entries(pz.summary.byKind ?? {}).map(([k, v]) => `${k} ${pct(v.mean)} of ${v.n}`).join(', ')}).${pz.summary.signed ? ` Signed off ${pz.summary.signed}.` : ' **Puzzles not signed off.**'}`, '');
    add('Each score is where the AI\'s Standing lies between the worst option (0) and the best (1).', '');
    add('| Puzzle | Kind | Standing | The options | Score |', '|---|---|---|---|---|');
    for (const r of pz.results) add(`| ${r.id}${r.floor ? ' (floor)' : ''} | ${r.kind} | ${r.error ?? pct(r.standing)} | ${Object.entries(r.options ?? {}).map(([k, v]) => `${k} ${pct(v)}`).join(', ')} | ${r.score} |`);
  } else add('Not played.');
  add('', '## The matches', '');
  const m = s.matches;
  if (m?.matches) add(`Rating ${m.matches.rating} [${m.matches.lo}, ${m.matches.hi}] (90% interval), Elo ${m.matches.elo} [${m.matches.eloLo}, ${m.matches.eloHi}], ${m.matches.games} games, ${m.matches.ties} of ${m.matches.pairs} pairs tied.`);
  else add(m?.notPlayed ?? m?.error ?? 'Not played.');
  add('', '## D7 and the readings (supporting)', '');
  if (s.readings) {
    for (const c of s.readings.d7 ?? []) add(`- D7 ${c.check}: ${c.reads} = ${typeof c.value === 'number' ? c.value.toFixed(3) : c.value} (${c.verdict})`);
    add('', "`grade.py`'s readings:", '');
    for (const c of s.readings.checks ?? []) add(`- ${c.line} ${c.check}: ${c.reads} = ${typeof c.value === 'number' ? c.value.toFixed(3) : c.value} (${c.verdict})`);
  } else add('Not read.');
  add('', '## The two model steps (model, not counted)', '');
  if (!j.model.ran) add(o.models === 'true' || o.models === true ? 'Model steps ran but gave nothing.' : 'model steps not run: the run is not from main');
  if (j.model.look) add(`- The look at the screenshots: ${j.model.look.score.toFixed(3)} over ${j.model.look.ratings.length} checks (model, not counted). Ratings in \`look.jsonl\`.`);
  if (j.model.review) add(`- The code review: ${j.model.review.score ?? 'no score line'} (model, not counted). Read in \`review.md\`.`);
  if (o.localModels) add('', o.localModels);
  return md.join('\n') + '\n';
}

/** Writes a run's folder: results.json, results.md, shots/, review.md, look.jsonl. */
export function writeResults(out, built, parts) {
  mkdirSync(out, { recursive: true });
  writeFileSync(join(out, 'results.json'), JSON.stringify(built.json, null, 2) + '\n');
  writeFileSync(join(out, 'results.md'), built.md);
  const pg = partDir(parts, 'page');
  if (pg && existsSync(join(pg, 'shots'))) {
    mkdirSync(join(out, 'shots'), { recursive: true });
    for (const f of readdirSync(join(pg, 'shots'))) copyFileSync(join(pg, 'shots', f), join(out, 'shots', f));
  }
  if (built.review) writeFileSync(join(out, 'review.md'), built.review);
  if (built.lookRows) writeFileSync(join(out, 'look.jsonl'), built.lookRows.map((r) => JSON.stringify(r)).join('\n') + '\n');
}

export const loadAgreement = (benchDir) => maybe(join(benchDir, 'agreement.json'));
