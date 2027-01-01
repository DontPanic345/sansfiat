// Writes the puzzles' positions (positions/pz-*.json, from the base commit's wasm) and puzzles.json, whose deadlines
// come from scripted runs on a build with the planner fix: `node puzzles-make.mjs BASE_ENGINE_DIR FIX_ENGINE_DIR`.
// puzzles.json is the owner's once written: `signed` and any reworded answer are kept when this runs again only
// if it is run with --keep-outcomes; the deadlines and positions are what it makes.
import { readFileSync, writeFileSync, mkdirSync, existsSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { load, civIds } from '../../../grade/sim.mjs';
import { reference } from '../../../grade/puzzles.mjs';
import { trials, tileAt } from './puzzle-trials.mjs';
import { pairs } from './puzzle-pairs.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const bench = JSON.parse(readFileSync(join(here, 'bench.json'), 'utf8'));
const [baseDir, fixDir] = process.argv.slice(2);
if (!baseDir || !fixDir) {
  console.error('usage: node puzzles-make.mjs BASE_ENGINE_DIR FIX_ENGINE_DIR');
  process.exit(2);
}
const base = await load(baseDir);
const fix = await load(fixDir);
const outDir = join(here, 'positions');
mkdirSync(outDir, { recursive: true });
const file = join(here, 'puzzles.json');
const signed = existsSync(file) ? JSON.parse(readFileSync(file, 'utf8')).signed : null;

const puzzles = [];
const write = (pos) => writeFileSync(join(outDir, `${pos.name}.json`), JSON.stringify(pos) + '\n');

// The first eight: stages.py's trials. They are the floor (`floor: true`): an AI that takes clans and answers a
// march passes all eight, a rusher too, so they are scored apart from the mean, as a gate on the AI line.
for (const t of trials()) {
  const sim = base.Sim.stage(JSON.stringify(t.spec));
  const L = JSON.parse(sim.layout());
  const marks = Object.fromEntries(Object.entries(t.pos).map(([m, p]) => [m, tileAt(L, p)]));
  const names = Object.keys(civIds(sim));
  const [red, blue] = names;
  const id = t.name;
  const units = { a: { civ: red, kind: 'camp' }, ...(t.kind === 'defend' ? { b: { civ: blue, kind: 'camp' } } : {}) };
  write({ name: `pz-${id}`, map: { size: 'stages', seed: 0 }, built: bench.base, civs: names, marks, units, spec: t.spec });
  const [side, tag, flip] = id.split('-');
  const twin = `${side}-${tag}-${1 - Number(flip)}`;
  if (t.kind === 'take') {
    puzzles.push({
      id, twin, kind: 'take', floor: true, position: `pz-${id}`, ai: red, lead: blue, rival: [], deadline: null,
      ref: { do: [{ civ: red, move: 'a', to: t.big }], until: { clan: t.big, civ: red }, slack: 4 },
      outcomes: { good: [{ clan: t.big, civ: red, first: true }], defensible: [], poor: [] },
      why: `Two homes, one of 9 people and one of 3, a step either side of the fork${t.owner === null ? '' : ', both Blue\'s'}: take the 9 first, or both on one turn.`,
    });
  } else {
    puzzles.push({
      id, twin, kind: 'defend', floor: true, position: `pz-${id}`, ai: red, lead: blue, rival: [{ move: 'b', to: t.target }], deadline: null,
      ref: { do: [{ civ: blue, move: 'b', to: t.target }], until: { clan: t.target, civ: blue }, slack: 4 },
      outcomes: { good: [{ all: [{ clan: t.target, civ: red }, { any: [{ stood: t.target }, { army: 'b', alive: false }] }] }], defensible: [], poor: [] },
      why: 'Blue\'s smaller army marches on one of Red\'s homes of 9: Red should still hold it at the deadline, by standing on it or by Blue\'s army being gone.',
    });
  }
}

// The other pairs, on the retro maps, less the struck: every control scored these alike (the planner fix, rush and
// do-nothing the same), so they told no build from another (relay/specs/743/notes.md).
const STRUCK = ['p03-return', 'p04-return', 'p06-take', 'p10-return', 'p11-stay'];
for (const p of await pairs(base, bench, write)) if (!STRUCK.includes(p.id)) puzzles.push(STRUCK.includes(p.twin) ? { ...p, twin: null } : p);

// Deadlines: the scripted run's turn on the planner fix, plus the slack.
for (const p of puzzles) {
  const r = reference(fix, here, p);
  if (r.error) throw new Error(`${p.id}: ${r.error}`);
  p.deadline = r.deadline;
  p.refTurn = r.turn;
  // `by: '@ref+N'`: N turns after the scripted take's own win.
  p.outcomes = JSON.parse(JSON.stringify(p.outcomes).replace(/"@ref\+(\d+)"/g, (_, n) => String(r.turn + Number(n))));
}
writeFileSync(file, JSON.stringify({ signed, puzzles }, null, 1) + '\n');
console.log(puzzles.map((p) => `${p.id}: ref turn ${p.refTurn}, deadline ${p.deadline}`).join('\n'));
