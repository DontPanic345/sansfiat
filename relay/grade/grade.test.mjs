// The grader's own tests: `node --test relay/grade/*.test.mjs`. No wasm needed except where a test says so.
import test from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readdirSync, readFileSync, statSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { findValue, findField, findWords, resolve } from './facts.mjs';
import { ascii, glyph } from './pick.mjs';
import { geo } from './geo.mjs';
import { runRules, runCheck, lineVerdicts, readJson, standingFromState } from './rules.mjs';
import { toyModule } from './test/mock.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const toy = join(here, 'test', 'toy');

test('findValue gives every path holding the value', () => {
  const json = { civ: 10, freed: { by: 10 }, list: [{ a: 3 }, { a: 10 }], other: null };
  assert.deepEqual(findValue(json, 10), ['civ', 'freed.by', 'list[1].a']);
  assert.deepEqual(findValue(json, 99), []);
  assert.deepEqual(findField(json, 'by'), [{ path: 'freed.by', value: 10 }]);
  assert.equal(findField(json, 'a').length, 2);
});

test('findWords is case-folded and wants each word', () => {
  assert.equal(findWords('One more turn there makes it Red\'s', ['one more turn', 'RED']), true);
  assert.equal(findWords('one more turn', ['red']), false);
});

test('a fact reworded or missing is not met and says what it looked for', () => {
  const inspect = { civ: null, freed: { by: 10 } };
  const hit = resolve({ value: 10, in: 'inspect' }, { inspect }, 'the clan');
  assert.equal(hit.met, true);
  assert.match(hit.found, /freed\.by/);
  // the fact reworded: the same value under another field name is still found
  assert.equal(resolve({ value: 10, in: 'inspect' }, { inspect: { liberator: 10 } }).met, true);
  // the fact missing: not met, and the results say what was looked for and where
  const miss = resolve({ value: 10, in: 'inspect' }, { inspect: { civ: null } }, 'the clan');
  assert.equal(miss.met, false);
  assert.match(miss.looked, /the value 10 in any field in the clan's inspect/);
  assert.equal(resolve({ value: 'Red', in: 'panel' }, { panel: 'Clan 17 joins Red' }).met, true);
  assert.equal(resolve({ value: 'Red', in: 'panel' }, { panel: 'Clan 17 joins Gold' }).met, false);
  const none = resolve({ value: 1, in: 'feed' }, {});
  assert.equal(none.met, false);
  assert.match(none.found, /no feed to read/);
});

test('a field reads only that field, words only those words, neither any field', () => {
  const inspect = { state: { civ: null }, freed: { by: 10 }, id: 10 };
  // field + value: only the field `civ` is read, so the value under `freed.by` doesn't count
  assert.equal(resolve({ field: 'civ', value: 10, in: 'inspect' }, { inspect }).met, false);
  assert.equal(resolve({ field: 'by', value: 10, in: 'inspect' }, { inspect }).met, true);
  assert.equal(resolve({ field: 'civ', in: 'inspect' }, { inspect }).met, false, 'a null field is not found');
  assert.equal(resolve({ field: 'id', in: 'inspect' }, { inspect }).met, true);
  assert.equal(resolve({ field: 'nope', in: 'inspect' }, { inspect }).found, 'no field nope');
  // words: only those words are read, in a text, never a JSON
  assert.equal(resolve({ words: ['one more turn'], in: 'panel' }, { panel: 'Freed. One more turn here makes it yours.' }).met, true);
  const w = resolve({ words: ['one more turn', 'yours'], in: 'panel' }, { panel: 'one more turn' });
  assert.equal(w.met, false);
  assert.match(w.found, /missing \["yours"\]/);
  assert.equal(resolve({ words: ['x'], in: 'inspect' }, { inspect }).met, false);
  // neither: any field holding the value
  assert.equal(resolve({ value: 10, in: 'inspect' }, { inspect }).met, true);
});

test('the map text is rebuilt from the layout as map::ascii prints it', () => {
  // radius 1: seven tiles in rows of 2, 3, 2 (q from -1..0 at r=-1, -1..1 at r=0, 0..1 at r=1)
  const tiles = [
    [0, -1, 0], [1, -1, 2], // r = -1: sea, plains
    [-1, 0, 3], [0, 0, 2], [1, 0, 5], // r = 0: forest, plains, mountain
    [-1, 1, 7], [0, 1, 1], // r = 1: marsh, coast
  ];
  const L = {
    radius: 1,
    q: tiles.map((t) => t[0]),
    r: tiles.map((t) => t[1]),
    terrain: tiles.map((t) => t[2]),
    river: tiles.map((_, i) => (i === 3 ? 1 : 0)),
    lake: tiles.map(() => 0),
    flood: tiles.map(() => 0),
    pass: tiles.map(() => 0),
    zone: tiles.map(() => 0),
  };
  assert.deepEqual(ascii(L), [' ~ .', 'f r ^', ' % ,']);
  assert.equal(glyph({ ...L, lake: [1], terrain: [0], river: [0], flood: [0], pass: [0], zone: [0] }, 0), '=');
});

test('geometry: distance, neighbours and land', () => {
  const L = { q: [0, 1, 0, -1], r: [0, 0, 1, 1], terrain: [2, 2, 5, 0] };
  const g = geo(L);
  assert.equal(g.dist(0, 1), 1);
  assert.deepEqual(g.around(0).sort(), [1, 2, 3]);
  assert.equal(g.land(2), false, 'a mountain is not land');
  assert.equal(g.land(3), false, 'the sea is not land');
  assert.deepEqual(g.path(0, 1), [0, 1]);
  assert.equal(g.path(0, 3), null);
});

test('rules.mjs runs a toy benchmark under test/toy', () => {
  const mod = toyModule();
  const { results, lines } = runRules(mod, toy);
  assert.deepEqual(results.map((r) => [r.id, r.met]), [['T1', true], ['T2', true], ['T3', true], ['T4', true]]);
  assert.deepEqual(lines.G1, { score: 2, verdict: 'met', checks: ['T1', 'T4'] });
  assert.equal(lines.G2.score, 2);
  assert.ok(results.every((r) => r.looked && r.found), 'each result says what it looked for');
});

test('grading the same head twice gives the same scores', () => {
  const a = JSON.stringify(runRules(toyModule(), toy));
  const b = JSON.stringify(runRules(toyModule(), toy));
  assert.equal(a, b);
});

test('a check that cannot be met says what it looked for', () => {
  const mod = toyModule();
  const bench = readJson(join(toy, 'bench.json'));
  const run = (check) => runCheck(mod, toy, { kind: 'engine', line: 'G1', position: 'p', ...check }, bench);
  const wrong = run({ id: 'W', do: [{ move: 'a', to: 'H' }, { end: 1 }], expect: [{ clan: 'H', civ: 'Blue' }] });
  assert.equal(wrong.met, false);
  assert.match(wrong.looked, /belongs to Blue/);
  assert.match(wrong.found, /its civ is Red/);
  const refused = run({ id: 'X', do: [{ move: 'ghost', to: 'H' }], expect: [] });
  assert.equal(refused.met, false);
  assert.match(refused.error, /no unit ghost/);
  assert.equal(run({ id: 'N', position: 'none', do: [], expect: [] }).error, 'no such position');
  const broken = runCheck({ Sim: { stage_test: () => { throw new Error('boom'); } } }, toy, { id: 'B', line: 'G1', kind: 'engine', position: 'p', do: [], expect: [] }, bench);
  assert.equal(broken.met, false);
  assert.match(broken.found, /position didn't stage: boom/);
});

test('a line is met 2 when every check is, partly 1 when some, not met 0', () => {
  const r = (id, line, met) => ({ id, line, met });
  const lines = lineVerdicts([r('a', ['L1', 'L2'], true), r('b', 'L1', false), r('c', 'L3', false), r('d', 'L2', true)]);
  assert.deepEqual(Object.fromEntries(Object.entries(lines).map(([k, v]) => [k, v.score])), { L1: 1, L2: 2, L3: 0 });
});

test('standing is the aligned clans and the units over everyone', () => {
  const st = { clans: { 1: { civ: 10, people: 6 }, 2: { civ: null, people: 4 } }, units: { 3: { civ: 10, people: 2 }, 4: { civ: 11, people: 8 } } };
  assert.equal(standingFromState(st, 10), 8 / 20);
});

test('nothing in the grader names a benchmark', () => {
  const walk = (d) =>
    readdirSync(d).flatMap((f) => {
      const p = join(d, f);
      return statSync(p).isDirectory() ? (f === 'test' ? [] : walk(p)) : [p];
    });
  for (const f of walk(here).filter((p) => !p.endsWith('.test.mjs') && !p.endsWith('README.md'))) {
    assert.ok(!readFileSync(f, 'utf8').includes('547'), `${f} names a benchmark`);
  }
});

// Needs a built wasm (engine/build-web.sh): skipped in CI's script job.
const pkg = join(here, '..', '..', 'engine', 'www', 'pkg', 'web.js');
const real = existsSync(pkg);

test('a copy of a retro pick stages and the real engine runs the toy-free checks', { skip: !real }, async () => {
  const { load } = await import('./sim.mjs');
  const { copyPickWith } = await import('./pick.mjs');
  const mod = await load(join(here, '..', '..', 'engine'));
  const r = copyPickWith(mod, 'small', 2);
  assert.ok(!r.error);
  assert.deepEqual(r.civNames, ['Red', 'Blue', 'Gold']);
  const staged = mod.Sim.stage(JSON.stringify(r.spec));
  assert.equal(staged.phase(), 'choose');
  assert.equal(JSON.parse(staged.state()).tiles.length, JSON.parse(r.sim.state()).tiles.length);
});
