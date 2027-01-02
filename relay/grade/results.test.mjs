// Tests of the results join and the two model steps' plumbing (a stand-in `claude`), and of the workflow file's shape.
import test from 'node:test';
import assert from 'node:assert/strict';
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { agreement, buildResults, jobTimes, lineTable, writeResults } from './results.mjs';
import { blind, lookInputs, parseLook, reviewScore } from './models.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const bench = { base: 'abc1234', lines: { Goal: 'g', AC1: 'one', D6: 'the AI', D7: 'shows' }, verdicts: { puzzles: 0.6 } };
const chk = (id, line, met) => ({ id, line, met, looked: `looked ${id}`, found: 'f' });

test('lines: met 2, partly 1, not met 0; the Goal is the weakest; D6 takes the AI line rule', () => {
  const checks = [chk('E1', ['AC1'], true), chk('P1', ['AC1'], false), chk('E10', ['D6'], true), chk('P7', ['D7'], true)];
  const l = lineTable(bench, checks, { summary: { mean: 0.7 } }, { matches: { lo: 0.55 } });
  assert.equal(l.AC1.verdict, 'partly');
  assert.equal(l.D7.verdict, 'met');
  assert.equal(l.D6.verdict, 'met');
  assert.equal(l.Goal.verdict, 'partly');
  const one = lineTable(bench, checks, { summary: { mean: 0.7 } }, { matches: { lo: 0.4 } });
  assert.equal(one.D6.verdict, 'partly');
  const none = lineTable(bench, [chk('E10', ['D6'], false)], { summary: { mean: 0.9 } }, { matches: { lo: 0.9 } });
  assert.equal(none.D6.verdict, 'not met', 'the floor decides first');
  const low = lineTable(bench, checks, { summary: { mean: 0.7 } }, { matches: { lo: 0.55, readings: {} } });
  assert.equal(low.D6.verdict, 'met');
  const lowered = lineTable(bench, checks, { summary: { mean: 0.7 } }, { matches: { lo: 0.55 }, readings: { lines: { D6: 'partly' } } });
  assert.equal(lowered.D6.verdict, 'partly', "grade.py's reading can lower it");
});

test('agreement sets the page checks beside the page grade and names a difference with no reason', () => {
  const agree = { heads: { abc1234: { 'page grade': 'x', verdicts: { P1: 'met', P2: 'partly', P3: 'met' }, reasons: { P2: 'because' } } }, replaced: {} };
  const a = agreement(agree, 'abc1234ffff', [chk('P1', 'AC1', true), chk('P2', 'AC2', true), { ...chk('P3x', 'AC3', true), group: 'P3' }, { ...chk('P3', 'AC3', false), group: 'P3' }]);
  assert.deepEqual(a.rows.map((r) => [r.p, r.grader, r.agrees, r.reason]), [['P1', 'met', true, ''], ['P2', 'met', false, 'because'], ['P3', 'partly', false, 'no reason given']]);
  assert.equal(agreement(agree, 'zzzzzzz', []), null);
});

test('the jobs times come from the API list', () => {
  const t = jobTimes({ jobs: [{ name: 'build', started_at: '2026-01-01T00:00:00Z', completed_at: '2026-01-01T00:03:00Z', conclusion: 'success' }, { name: 'page', started_at: '2026-01-01T00:03:00Z', completed_at: '2026-01-01T00:04:30Z', conclusion: 'success' }] });
  assert.equal(t.minutes, 4.5);
  assert.equal(t.jobs.build.minutes, 3);
});

function parts(dir, { models }) {
  const w = (p, o) => {
    mkdirSync(join(dir, dirname(p)), { recursive: true });
    writeFileSync(join(dir, p), typeof o === 'string' ? o : JSON.stringify(o));
  };
  w('part-rules/rules.json', { results: [chk('E10', ['D6'], true)] });
  w('part-page/page.json', { results: [{ ...chk('P1', ['AC1'], true), shot: 'shots/P1.png' }] });
  w('part-page/shots/P1.png', 'png');
  w('part-cli/cli.json', { results: [] });
  w('part-puzzles/puzzles.json', { results: [{ id: 'a', kind: 'take', standing: 0.2, options: { hold: 0.1, 'H and stay': 0.2 }, score: 1 }], summary: { n: 1, mean: 1, byKind: { take: { n: 1, mean: 1 } }, signed: null, note: 'puzzles not signed off' } });
  w('part-matches/matches.json', { matches: { rating: 0.6, lo: 0.55, hi: 0.65, elo: 70, eloLo: 30, eloHi: 110, games: 4, pairs: 2, ties: 0 }, minutes: 3.3, compileSeconds: 30, readings: { d7: [], checks: [], lines: {} } });
  if (models) {
    w('part-review/review.md', 'a review\nScore: 3/6\n');
    w('part-look/look.jsonl', '{"id":"P1","rating":0.5,"why":"small"}\n');
  }
}

test('results.json keeps the scripted scores apart from times and models; the page says when models did not run', () => {
  const dir = mkdtempSync(join(tmpdir(), 'res-'));
  parts(dir, { models: false });
  const a = buildResults({ bench, parts: dir, head: 'abc1234ff', patch: '', decoy: 'none', run: 'u', models: false, agree: null });
  assert.match(a.md, /model steps not run: the run is not from main/);
  assert.equal(a.json.scores.matches.rating, undefined);
  assert.equal(a.json.scores.matches.matches.rating, 0.6);
  assert.deepEqual(a.json.scores.missing, []);
  const b = buildResults({ bench, parts: dir, head: 'abc1234ff', patch: '', decoy: 'none', run: 'other', jobs: { jobs: [{ name: 'x', started_at: '2026-01-01T00:00:00Z', completed_at: '2026-01-01T00:01:00Z' }] }, models: false, agree: null });
  assert.equal(JSON.stringify(a.json.scores), JSON.stringify(b.json.scores), 'the same parts give the same scores whatever the run');
  assert.notEqual(a.json.times.minutes, b.json.times.minutes);
  assert.match(a.md, /Puzzles not signed off/);
  const out = join(dir, 'out');
  writeResults(out, a, dir);
  assert.ok(existsSync(join(out, 'shots/P1.png')) && existsSync(join(out, 'results.md')));
});

test('the model scores are printed apart and marked not counted', () => {
  const dir = mkdtempSync(join(tmpdir(), 'res-'));
  parts(dir, { models: true });
  const r = buildResults({ bench, parts: dir, head: 'abc1234ff', patch: '', decoy: 'none', run: 'u', models: true, agree: null });
  assert.equal(r.json.model.look.score, 0.5);
  assert.equal(r.json.model.review.score, 0.5);
  assert.match(r.md, /look at the screenshots: 0\.500 .*model, not counted/);
  assert.match(r.md, /code review: 0\.5 \(model, not counted\)/);
  assert.equal(r.json.scores.lines.AC1.verdict, 'met');
});

test('blind takes the benchmark number and branch paths out; the answer parsers are strict', () => {
  assert.equal(blind('You review one build of the #547 benchmark.'), 'You review one build of the benchmark.');
  assert.doesNotMatch(blind('see relay/bench/547/grade and issue/12 and #648'), /547|648|relay\/|issue\//);
  assert.equal(reviewScore('x\nScore: 4/6'), 0.667);
  assert.equal(reviewScore('no score'), null);
  const rows = parseLook('```json\n{"id":"P1","rating":1,"why":"y"}\n{"id":"P2","rating":0.7}\nnoise\n```', ['P1', 'P2', 'P3']);
  assert.deepEqual(rows.map((r) => r.rating), [1, 0, 0], 'a rating off the scale or missing is 0');
});

test('look and review run the stand-in claude with only the screenshots and the check lines, never a name', () => {
  const dir = mkdtempSync(join(tmpdir(), 'mdl-'));
  const bin = join(dir, 'claude');
  writeFileSync(bin, '#!/bin/sh\ncat > "$PWD/../prompt.txt" 2>/dev/null || cat >/dev/null\nls build base >&2\nprintf \'{"id":"P1","rating":1,"why":"ok"}\\n\'\n');
  chmodSync(bin, 0o755);
  process.env.CLAUDE_BIN = bin;
  parts(dir, { models: false });
  mkdirSync(join(dir, 'base/shots'), { recursive: true });
  writeFileSync(join(dir, 'base/shots/P1.png'), 'png');
  const benchDir = join(dir, 'b/grade');
  mkdirSync(benchDir, { recursive: true });
  writeFileSync(join(benchDir, 'bench.json'), JSON.stringify(bench));
  const inputs = lookInputs(benchDir, join(dir, 'part-page'), join(dir, 'base'));
  assert.equal(inputs[0].id, 'P1');
  assert.ok(inputs[0].build && inputs[0].base);
  assert.match(inputs[0].lines[0], /^AC1: one/);
  delete process.env.CLAUDE_BIN;
});

test('the workflow runs only the review and look jobs through claude, and they run from main only', () => {
  const y = readFileSync(join(here, '../../.github/workflows/grade.yml'), 'utf8');
  const jobs = y.split(/\n  (?=[a-z]+:\n    (?:needs|runs-on))/);
  const withClaude = jobs.filter((j) => /\bclaude\b|models\.mjs/.test(j.replace(/^#.*$/gm, ''))).map((j) => j.match(/^(\w+):/)?.[1]).filter(Boolean);
  assert.deepEqual(withClaude.sort(), ['look', 'review']);
  assert.match(y, /FROM_MAIN:.*workflow_dispatch.*refs\/heads\/main/);
  assert.doesNotMatch(y, /grade-page|judge-moments/);
});

test('a check whose game did not reach its moment is not counted as not met', () => {
  const l = lineTable(bench, [chk('P7', ['D7'], true), { ...chk('P7t', ['D7'], false), notReached: true }], null, null);
  assert.equal(l.D7.verdict, 'met');
});
