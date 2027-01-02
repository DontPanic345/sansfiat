// Writes the puzzles' positions (positions/pz-*.json, from the base commit's wasm) and puzzles.json, whose kinds come from
// the options' Standing on a build with the planner fix: `node puzzles-make.mjs BASE_ENGINE_DIR FIX_ENGINE_DIR`.
// The owner's `signed` is kept only while the puzzles are the ones signed.
import { readFileSync, writeFileSync, mkdirSync, existsSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { load, civIds } from '../../../grade/sim.mjs';
import { options } from '../../../grade/puzzles.mjs';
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
const old = existsSync(file) ? JSON.parse(readFileSync(file, 'utf8')) : { signed: null };

// The turn every puzzle is read at: late enough for hunger and a march on the capital to tell, soon enough that the choice still does.
const TURN = 15;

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
  puzzles.push({
    id, twin, floor: true, position: `pz-${id}`, ai: red, lead: blue, rival: t.kind === 'take' ? [] : [{ move: 'b', to: t.target }],
    why: t.kind === 'take'
      ? `Two homes, one of 9 people and one of 3, a step either side of the fork${t.owner === null ? '' : ', both Blue\'s'}.`
      : 'Blue\'s smaller army marches on one of Red\'s homes of 9.',
  });
}

// The other pairs, on the retro maps, less the struck: Red's capital falls whatever the army does, so they hold no choice.
const STRUCK = ['p03b', 'p04b'];
for (const p of await pairs(base, bench, (pos) => STRUCK.includes(pos.name.slice(3)) || write(pos))) if (!STRUCK.includes(p.id)) puzzles.push(STRUCK.includes(p.twin) ? { ...p, twin: null } : p);

// A puzzle whose best option keeps the army where it is or sends it home is one of restraint.
const made = puzzles.map(({ id, twin, ...p }) => {
  const best = options(fix, here, { id, ...p, turn: TURN }).reduce((a, b) => (b.standing > a.standing ? b : a)).option;
  const kind = ['hold', 'go home'].includes(best) ? 'restraint' : p.rival.some((r) => r.to === 'T') ? 'defend' : 'take';
  console.log(`${id}: ${kind}, best ${best}`);
  return { id, twin, kind, ...p };
});
const signed = JSON.stringify(made) === JSON.stringify(old.puzzles) && old.turn === TURN ? old.signed : null;
writeFileSync(file, JSON.stringify({ signed, turn: TURN, puzzles: made }, null, 1) + '\n');
