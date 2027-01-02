// Builds #547's positions from the base commit's wasm: a copy of a retro pick (relay/grade/pick.mjs)
// plus what each check needs. Usage: node positions.mjs BASE_ENGINE_DIR [OUT_DIR]
// Each position is {name, map, built, spec, marks, units, civs}: `marks` name tiles, `units` the
// armies and scouts the checks order, `civs` the page's names for the spec's civs.
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { load } from '../../../grade/sim.mjs';
import { copyPickWith } from '../../../grade/pick.mjs';
import { geo } from '../../../grade/geo.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const bench = JSON.parse(readFileSync(join(here, 'bench.json'), 'utf8'));
const [engineDir, outDir = join(here, 'positions')] = process.argv.slice(2);
if (!engineDir) {
  console.error('usage: node positions.mjs BASE_ENGINE_DIR [OUT_DIR]');
  process.exit(2);
}

const PLAINS = 2;
const ARMY = 8; // people in an army of a position: a full pack and a march of days
const tile = (n) => ({ tile: n });

const mod = await load(engineDir);
const picked = copyPickWith(mod, 'small', 2);
if (picked.error) throw new Error(picked.error);
const base = picked.spec;
const names = picked.civNames; // the page's names, in the spec's civ order
const sim0 = mod.Sim.stage(JSON.stringify({ ...base, lead: 0 }));
const L = JSON.parse(sim0.layout());
const G = geo(L);
const view = JSON.parse(sim0.view());
const civs = Object.values(view.civs).sort((a, b) => a.id - b.id);
const caps = civs.map((c) => c.capital);
// A clan a check follows stays on its home: it is on it after ten turns of the copy with no orders and the AI off.
const stable = new Set();
{
  const t = mod.Sim.stage_test(JSON.stringify({ name: 'stable', claim: 'stable', turns: 100, holds: [], orders: [], ...base, lead: 0 }));
  const at = () => Object.fromEntries(Object.values(JSON.parse(t.state()).clans).map((c) => [c.id, c.home]));
  const start = at();
  const keep = new Set(Object.keys(start));
  for (let i = 0; i < 12; i++) {
    t.test_step();
    const now = at();
    for (const id of keep) if (now[id] !== start[id]) keep.delete(id);
  }
  for (const id of keep) stable.add(Number(id));
}
const clans = Object.values(view.clans).filter((c) => stable.has(c.id)).sort((a, b) => a.id - b.id);
const RED = 0;
const BLUE = 1;
const rival = (i) => Math.min(...caps.slice(1).map((c) => G.dist(i, c)));
const civIndex = (id) => (id == null ? null : civs.findIndex((c) => c.id === id));
const unaligned = clans.filter((c) => c.civ == null);
// A site: unaligned, off every civ's land, six or more steps from every rival capital.
const sites = unaligned.filter((c) => rival(c.home) >= 6 && G.dist(c.home, caps[RED]) >= 6);
const plainsBeside = (t, not = []) => G.around(t).filter((i) => L.terrain[i] === PLAINS && !not.includes(i));
const homes = new Set(clans.map((c) => c.home));

function clone() {
  return JSON.parse(JSON.stringify(base));
}
function clanSpec(spec, home) {
  const k = spec.clans.find((c) => c.home.tile === home);
  if (!k) throw new Error(`no clan lives on ${home}`);
  return k;
}
const army = (civ, at, people = ARMY) => ({ civ, at: tile(at), people });

const positions = {};
function add(name, spec, marks, units = {}) {
  positions[name] = { name, map: { size: 'small', seed: 2 }, built: bench.base, civs: names, marks, units, spec: { ...spec, lead: spec.lead ?? RED } };
}
const camp = (civ) => ({ civ: names[civ], kind: 'camp' });
const scout = (civ) => ({ civ: names[civ], kind: 'scout' });

// take: an army one step from an unaligned home H, a second unaligned home Z beside H (E1, E5, E8).
{
  const pair = sites.flatMap((a) => sites.filter((b) => b.id > a.id && G.dist(a.home, b.home) === 1).map((b) => [a, b]))[0];
  const [h, z] = pair;
  const x = plainsBeside(h.home, [z.home, ...homes])[0];
  const spec = clone();
  spec.armies = [army(RED, x)];
  add('take', spec, { A: x, H: h.home, Z: z.home }, { a: camp(RED) });
}

// take2: two Red armies beside an unaligned home: the first placed, the second raised at a settlement of Red's (E2).
{
  const h = sites.find((c) => plainsBeside(c.home, [...homes]).length >= 2 && c.home !== positions.take.marks.H && c.home !== positions.take.marks.Z);
  const [x, s] = plainsBeside(h.home, [...homes]);
  const spec = clone();
  spec.armies = [army(RED, x)];
  spec.settlements = [{ civ: RED, at: tile(s), people: 6, food: 40 }];
  add('take2', spec, { A: x, S: s, H2: h.home }, { a: camp(RED) });
}

// Blue's homes on Blue's land, one step from its capital, and an army of Red's one step out from one.
const blueLand = clans.filter((c) => !caps.includes(c.home) && civIndex(c.civ) === BLUE && c.land === civs[BLUE].id).sort((a, b) => a.id - b.id);
function free(name, clan, marksOf) {
  const spec = clone();
  clanSpec(spec, clan.home).market = null; // so Blue's market doesn't lean the freed clan back inside the check
  const out = G.around(clan.home).filter((i) => G.land(i) && L.terrain[i] !== 5 && G.dist(i, caps[BLUE]) >= 2 && !homes.has(i));
  out.sort((a, b) => (L.terrain[a] !== PLAINS) - (L.terrain[b] !== PLAINS) || a - b);
  const [x] = out;
  spec.armies = [army(RED, x)];
  add(name, spec, { A: x, [marksOf]: clan.home }, { a: camp(RED) });
}
free('free', blueLand[0], 'R');
free('free2', blueLand[1], 'R2');

// land: a clan on Blue's land that is no one's, and a home Red claims out to with no army near (E6).
{
  const spec = clone();
  const lc = blueLand[2] ?? blueLand[1];
  const l = clanSpec(spec, lc.home);
  l.civ = null;
  l.market = null;
  const near = clans.filter((c) => civIndex(c.civ) === RED && G.dist(c.home, caps[RED]) === 3 && G.path(caps[RED], c.home)?.length === 4 && c.land == null).sort((a, b) => a.id - b.id)[0];
  const c = clanSpec(spec, near.home);
  c.civ = null;
  c.market = null;
  const path = G.path(caps[RED], near.home).slice(1);
  const marks = { L: lc.home, C: near.home };
  path.forEach((t, k) => (marks[`P${k + 1}`] = t));
  add('land', spec, marks, {});
}

// scout: a scout of Red's one step from an unaligned home (E7).
{
  const withRoom = sites.filter((c) => plainsBeside(c.home, [...homes]).length > 0);
  const s = withRoom[withRoom.length >> 1];
  const x = plainsBeside(s.home, [...homes])[0];
  const spec = clone();
  const full = Object.values(view.units).find((u) => u.kind === 'scout' && u.civ === civs[RED].id).pack_cap;
  spec.scouts = [{ civ: RED, at: tile(x), pack: full }];
  add('scout', spec, { A: x, S: s.home }, { s: scout(RED) });
}

// shared: Red's and Blue's armies on one unaligned home (E7).
{
  const t = sites[sites.length - 1];
  const spec = clone();
  spec.armies = [army(RED, t.home), army(BLUE, t.home)];
  add('shared', spec, { T: t.home }, {});
}

// lean: an unaligned clan two steps from Red's capital that trades at Red's market, Red's store kept full (E9).
{
  const near = clans.filter((c) => civIndex(c.civ) === RED && G.dist(c.home, caps[RED]) === 2 && c.land == null).sort((a, b) => a.id - b.id)[0];
  const spec = clone();
  const m = clanSpec(spec, near.home);
  m.civ = null;
  m.market = RED;
  spec.stores = spec.stores.map((s) => (s.civ === RED ? { ...s, food: 100, everyTurn: true } : s));
  add('lean', spec, { M: near.home }, {});
}

// ai: Blue is led; Red's army, on the AI, one step from an unaligned home of 9 no rival's army is near (E10).
{
  const h = sites.filter((c) => rival(c.home) >= 8).sort((a, b) => G.dist(a.home, caps[RED]) - G.dist(b.home, caps[RED]) || a.id - b.id)[0];
  const x = plainsBeside(h.home, [...homes])[0];
  const spec = clone();
  clanSpec(spec, h.home).people = 9;
  // No rival's clan stands to be freed, so the clans the army can win are the unaligned ones and H is the biggest
  // and nearest: the check reads whether the AI goes for a clan at all, not which of two it picks.
  spec.clans = spec.clans.filter((k) => k.civ == null || k.civ === RED);
  spec.clans = spec.clans.filter((k) => k.home.tile === h.home || k.civ === RED || G.dist(k.home.tile, x) > 6);
  spec.armies = [army(RED, x)];
  spec.lead = BLUE;
  add('ai', spec, { A: x, H: h.home }, { a: camp(RED) });
}

mkdirSync(outDir, { recursive: true });
for (const p of Object.values(positions)) {
  writeFileSync(join(outDir, `${p.name}.json`), JSON.stringify(p) + '\n');
}
console.log(Object.values(positions).map((p) => `${p.name}: ${JSON.stringify(p.marks)}`).join('\n'));
