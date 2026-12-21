// Tests of the match rating, the graft and the decoys: `node --test relay/grade/matches.test.mjs`. No engine needed.
import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
import { rate, score, elo, graft } from './matches.mjs';
import { apply } from './decoys.mjs';

const rows = (pairs) =>
  pairs.flatMap(([map, salt, b, a], i) => [
    { map, seat: 1, salt, mode: 'build', share: b },
    { map, seat: 1, salt, mode: 'base', share: a },
  ]);

test('a twin scores 1, 0 or 0.5 by 0.005', () => {
  assert.equal(score(0.31, 0.3), 1);
  assert.equal(score(0.29, 0.3), 0);
  assert.equal(score(0.302, 0.3), 0.5);
});

test('identical twins rate exactly 0.5 with a zero-width interval', () => {
  const r = rate(rows([['small:2', 0, 0.4, 0.4], ['small:3', 1, 0.2, 0.2]]));
  assert.equal(r.rating, 0.5);
  assert.equal(r.lo, 0.5);
  assert.equal(r.hi, 0.5);
  assert.equal(r.elo, 0);
  assert.equal(r.ties, 2);
});

test('a clear gap excludes 0.5, and the rating is the same twice', () => {
  const ps = [];
  for (const m of ['a', 'b', 'c', 'd', 'e', 'f', 'g']) for (let s = 0; s < 4; s++) ps.push([m, s, 0.4, 0.3]);
  const a = rate(rows(ps));
  assert.equal(a.rating, 1);
  assert.deepEqual(rate(rows(ps)), a);
  const mixed = rate(rows(ps.map((p, i) => (i % 3 ? p : [p[0], p[1], 0.2, 0.3]))));
  assert.ok(mixed.rating < 1 && mixed.lo < mixed.rating && mixed.hi >= mixed.rating);
});

test('elo is capped at 800', () => {
  assert.equal(elo(1), 800);
  assert.equal(elo(0), -800);
  assert.equal(Math.round(elo(0.75)), 191);
});

function toyTree() {
  const dir = mkdtempSync(join(tmpdir(), 'graft-'));
  const run = (...a) => spawnSync('git', a, { cwd: dir, encoding: 'utf8' });
  run('init', '-q');
  mkdirSync(join(dir, 'engine/core/src/units'), { recursive: true });
  writeFileSync(join(dir, 'engine/core/src/units/ai.rs'), 'pub fn ai(w: &mut World) {\n    if !w.phase.playing() || !w.config.ai {\n        return;\n    }\n}\n\nfn plan_with(w: &mut World) {}\n');
  writeFileSync(join(dir, 'engine/core/src/units/mod.rs'), 'mod ai;\nmod camp;\n');
  run('add', '.');
  run('-c', 'user.name=t', '-c', 'user.email=t@t', 'commit', '-qm', 'base');
  const sha = run('rev-parse', 'HEAD').stdout.trim();
  return { dir, sha };
}

test('the graft copies the planner without its ai gate and adds the module', () => {
  const { dir, sha } = toyTree();
  const r = graft(join(dir, 'engine'), sha, dir);
  assert.equal(r.ok, true);
  const copy = readFileSync(join(dir, 'engine/core/src/units/ai_base.rs'), 'utf8');
  assert.ok(!copy.includes('config.ai'));
  assert.ok(copy.includes('w.phase.playing()'));
  assert.equal(readFileSync(join(dir, 'engine/core/src/units/mod.rs'), 'utf8'), 'mod ai;\npub mod ai_base;\nmod camp;\n');
  assert.equal(graft(join(dir, 'engine'), sha, dir).ok, true);
  assert.equal(readFileSync(join(dir, 'engine/core/src/units/mod.rs'), 'utf8').match(/ai_base/g).length, 1);
});

test('a decoy wraps plan_with and refuses a head without it', () => {
  const { dir } = toyTree();
  const engine = join(dir, 'engine');
  apply('rush', engine);
  const ai = readFileSync(join(engine, 'core/src/units/ai.rs'), 'utf8');
  assert.match(ai, /^fn plan_with_inner\(/m);
  assert.match(ai, /^fn plan_with\(w: &mut World, civ: u32, paths: &mut Paths, give: Give\)/m);
  const bare = mkdtempSync(join(tmpdir(), 'bare-'));
  mkdirSync(join(bare, 'core/src/units'), { recursive: true });
  writeFileSync(join(bare, 'core/src/units/ai.rs'), 'fn other() {}\n');
  assert.throws(() => apply('nothing', bare), /the decoy doesn't apply/);
});
