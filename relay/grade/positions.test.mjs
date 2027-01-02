// #547's positions: rebuilt on the base they are byte-identical to the committed ones, and in each the
// army (or scout) its check needs stands one step from its clan with a full pack. Both need a built wasm:
// set BASE_ENGINE_DIR to the base commit's engine (for the rebuild) and GRADE_ENGINE_DIR to any build's.
import test from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, readdirSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { load } from './sim.mjs';
import { geo } from './geo.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const bench = join(here, '..', 'bench', '547', 'grade');
const base = process.env.BASE_ENGINE_DIR;
const any = process.env.GRADE_ENGINE_DIR ?? base;

test('positions rebuilt on the base are byte-identical to the committed ones', { skip: !base }, () => {
  const out = mkdtempSync(join(tmpdir(), 'positions-'));
  execFileSync('node', [join(bench, 'positions.mjs'), base, out]);
  const committed = readdirSync(join(bench, 'positions')).sort();
  assert.deepEqual(readdirSync(out).sort(), committed);
  for (const f of committed) assert.equal(readFileSync(join(out, f), 'utf8'), readFileSync(join(bench, 'positions', f), 'utf8'), f);
});

test('in each position the needed army stands one step from its clan with a full pack', { skip: !any }, async () => {
  const mod = await load(any);
  const target = { take: 'H', take2: 'H2', free: 'R', free2: 'R2', ai: 'H', scout: 'S' };
  for (const [name, mark] of Object.entries(target)) {
    const pos = JSON.parse(readFileSync(join(bench, 'positions', `${name}.json`), 'utf8'));
    const sim = mod.Sim.stage(JSON.stringify(pos.spec));
    const L = JSON.parse(sim.layout());
    const G = geo(L);
    const units = Object.values(JSON.parse(sim.view()).units);
    const red = units.find((u) => u.kind === 'scout' && u.tile === pos.marks.A) ?? units.find((u) => u.kind === 'camp' && u.tile === pos.marks.A);
    assert.ok(red, `${name}: a unit stands on A`);
    assert.equal(G.dist(red.tile, pos.marks[mark]), 1, `${name}: one step from ${mark}`);
    const pack = red.store.reduce((s, x) => s + x, 0);
    assert.ok(Math.abs(pack - red.pack_cap) < 1e-6, `${name}: a full pack (${pack} of ${red.pack_cap})`);
  }
});
