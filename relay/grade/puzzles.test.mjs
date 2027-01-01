// The puzzle runner's facts and scoring, and the shape of #547's puzzles.json.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { holds, outcome, summarise, words } from './puzzles.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const snap = (turn, clans, units = {}, armies = [], held = { Red: true }) => ({ turn, clans, units, armies, held });
const run = { mark: (m) => ({ H: 7 })[m] };

test('a clan fact reads the owner at the deadline, by a turn, and first', () => {
  const H = [snap(0, { H: null, J: null }), snap(1, { H: 'Red', J: null }), snap(2, { H: 'Red', J: 'Red' })];
  assert.ok(holds({ clan: 'H', civ: 'Red' }, H, run, 'Red'));
  assert.ok(holds({ clan: 'H', civ: 'Red', by: 1 }, H, run, 'Red'));
  assert.ok(!holds({ clan: 'J', civ: 'Red', by: 1 }, H, run, 'Red'));
  assert.ok(holds({ clan: 'H', civ: 'Red', first: true }, H, run, 'Red'));
  assert.ok(!holds({ clan: 'J', civ: 'Red', first: true }, H, run, 'Red'));
});

test('a clan that moved off its home keeps the civ it had', () => {
  const H = [snap(0, { H: null }), snap(1, { H: 'Red' }), snap(2, { H: 'gone' })];
  assert.ok(holds({ clan: 'H', civ: 'Red' }, H, run, 'Red'));
  assert.ok(!holds({ clan: 'H', civ: null }, H, run, 'Red'));
});

test('army, capital and stood facts, with all, any and not', () => {
  const H = [snap(0, { H: null }, { a: { tile: 1, people: 8 } }), snap(1, { H: null }, { a: { tile: 7, people: 5 } }, [{ civ: 'Red', tile: 7, people: 5 }], { Red: false })];
  assert.ok(holds({ army: 'a', alive: true, warriors_at_least: 5 }, H, run, 'Red'));
  assert.ok(!holds({ army: 'a', warriors_at_least: 6 }, H, run, 'Red'));
  assert.ok(holds({ capital: 'Red', held: false }, H, run, 'Red'));
  assert.ok(holds({ stood: 'H' }, H, run, 'Red'));
  assert.ok(!holds({ stood: 'H' }, [H[0]], run, 'Red'));
  assert.ok(holds({ all: [{ stood: 'H' }, { not: { capital: 'Red', held: true } }] }, H, run, 'Red'));
  assert.ok(holds({ any: [{ army: 'a', warriors_at_least: 99 }, { stood: 'H' }] }, H, run, 'Red'));
  assert.match(words({ all: [{ clan: 'H', civ: 'Red' }, { army: 'a', alive: true }] }), /clan H is Red and army a is alive/);
});

test('an outcome is the first of good and defensible that holds, else poor', () => {
  const pz = { ai: 'Red', outcomes: { good: [{ clan: 'H', civ: 'Red' }], defensible: [{ army: 'a', alive: true }], poor: [] } };
  const live = [snap(0, { H: null }, { a: { tile: 1, people: 8 } }), snap(1, { H: null }, { a: { tile: 1, people: 8 } })];
  assert.equal(outcome(pz, live, run).outcome, 'defensible');
  assert.equal(outcome(pz, [...live, snap(2, { H: 'Red' }, { a: null })], run).outcome, 'good');
  assert.equal(outcome(pz, [snap(0, { H: null }, { a: null })], run).outcome, 'poor');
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

test("#547's puzzles.json: twenty-five, mirrored but for the struck pairs' twins, eight restraint, the first eight the trials of stages.py as the floor", () => {
  const { signed, puzzles } = JSON.parse(readFileSync(join(here, '..', 'bench', '547', 'grade', 'puzzles.json'), 'utf8'));
  assert.equal(signed, null);
  assert.equal(puzzles.length, 25);
  const ids = new Set(puzzles.map((p) => p.id));
  for (const p of puzzles) {
    if (p.twin !== null) {
      assert.ok(ids.has(p.twin), `${p.id} has a twin`);
      assert.equal(puzzles.find((q) => q.id === p.twin).twin, p.id);
    }
    assert.ok(['take', 'defend', 'restraint'].includes(p.kind));
    assert.ok(p.deadline > 0 && p.outcomes.good.length > 0 && p.why);
  }
  assert.ok(puzzles.filter((p) => p.kind === 'restraint').length >= 8);
  assert.deepEqual(puzzles.filter((p) => p.floor).map((p) => p.id), puzzles.slice(0, 8).map((p) => p.id));
  assert.deepEqual(puzzles.slice(0, 8).map((p) => p.id), ['take-neutral-0', 'take-neutral-1', 'take-rival-0', 'take-rival-1', 'defend-near-0', 'defend-near-1', 'defend-far-0', 'defend-far-1']);
});
