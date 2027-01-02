// The puzzle runner's scoring, and the shape of #547's puzzles.json.
import test from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { load } from './sim.mjs';
import { place, playPuzzle, summarise } from './puzzles.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const bench = join(here, '..', 'bench', '547', 'grade');

test('a score is the place between the worst and the best option, held to 0 and 1', () => {
  assert.equal(place(0.1, [0.1, 0.2, 0.3]), 0);
  assert.equal(place(0.3, [0.1, 0.2, 0.3]), 1);
  assert.ok(Math.abs(place(0.25, [0.1, 0.2, 0.3]) - 0.75) < 1e-9);
  assert.equal(place(0.5, [0.1, 0.3]), 1);
  assert.equal(place(0.05, [0.1, 0.3]), 0);
  assert.equal(place(0.1, [0.1, 0.1]), null);
});

test('the summary is the mean and the mean by kind, and says when unsigned', () => {
  const s = summarise([{ kind: 'take', score: 1 }, { kind: 'take', score: 0.5 }, { kind: 'restraint', score: 0 }], null);
  assert.equal(s.mean, 0.5);
  assert.equal(s.byKind.take.mean, 0.75);
  assert.equal(s.note, 'puzzles not signed off');
  assert.equal(summarise([{ kind: 'take', score: 1 }], '2026-12-22').note, undefined);
  const f = summarise([{ kind: 'take', score: 1, floor: true }, { kind: 'take', score: 0, floor: true }, { kind: 'restraint', score: 1 }], null);
  assert.equal(f.n, 1);
  assert.equal(f.mean, 1);
  assert.deepEqual(f.floor, { n: 2, mean: 0.5 });
});

test("#547's puzzles.json: twenty-eight, each twin its pair's, the first eight the trials of stages.py as the floor", () => {
  const { signed, turn, puzzles } = JSON.parse(readFileSync(join(bench, 'puzzles.json'), 'utf8'));
  assert.ok(signed === null || /^\d{4}-\d\d-\d\d$/.test(signed));
  assert.ok(turn > 0);
  assert.equal(puzzles.length, 28);
  for (const p of puzzles) {
    if (p.twin !== null) assert.equal(puzzles.find((q) => q.id === p.twin)?.twin, p.id);
    assert.ok(['take', 'defend', 'restraint'].includes(p.kind));
    assert.ok(p.why && existsSync(join(bench, 'positions', `${p.position}.json`)) && existsSync(join(bench, 'puzzles', `${p.id}.png`)), p.id);
  }
  assert.deepEqual(puzzles.filter((p) => p.floor).map((p) => p.id), ['take-neutral-0', 'take-neutral-1', 'take-rival-0', 'take-rival-1', 'defend-near-0', 'defend-near-1', 'defend-far-0', 'defend-far-1']);
});

// Needs a built wasm (engine/build-web.sh, or GRADE_ENGINE): skipped in CI's script job.
const engine = process.env.GRADE_ENGINE ?? join(here, '../../engine');
test('a puzzle plays its options and the AI to a Standing each, the same twice', { skip: !existsSync(join(engine, 'www/pkg/web_bg.wasm')) }, async () => {
  const mod = await load(engine);
  const { turn, puzzles } = JSON.parse(readFileSync(join(bench, 'puzzles.json'), 'utf8'));
  const pz = { ...puzzles.find((p) => p.id === 'take-neutral-0'), turn };
  const r = playPuzzle(mod, bench, pz);
  assert.equal(r.error, undefined);
  assert.ok(r.options['G and stay'] > r.options.hold, 'taking the home of 9 beats holding');
  assert.ok(r.score >= 0 && r.score <= 1);
  assert.deepEqual(playPuzzle(mod, bench, pz), r);
});
