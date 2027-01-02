// Copies a retro pick into a `StageSpec`: the pre-game of a map is run on a build's wasm and its
// ground, clans, civs and stores are read back as a stage the engine builds. A retro `StageSpec`
// can't give a pick civ an army (spec armies index only the civs the spec founds), so a position is
// this copy plus the armies, scouts and stores its checks need.
import { load, civIds } from './sim.mjs';

// `map::glyph`, from the layout's columns (the same precedence).
const TERRAIN = { SEA: 0, COAST: 1, PLAINS: 2, FOREST: 3, HILLS: 4, MOUNTAIN: 5, DESERT: 6, MARSH: 7 };
const LAND_GLYPH = ['~', ',', '.', 'f', 'h', '^', ':', '%'];
const ZONE_GLYPH = ['', 'V', 'S', 'N'];

export function glyph(L, i) {
  const t = L.terrain[i];
  if (L.pass[i]) return 'P';
  if (t !== TERRAIN.SEA && L.zone[i]) return ZONE_GLYPH[L.zone[i]];
  if (t === TERRAIN.SEA) return L.lake[i] ? '=' : '~';
  if (t === TERRAIN.MARSH) return '%';
  if (L.river[i] > 0) return 'r';
  if (L.flood[i]) return 'z';
  return LAND_GLYPH[t];
}

/** The map as text, as `map::ascii` prints it. */
export function ascii(L) {
  const R = L.radius;
  const at = new Map(L.q.map((q, i) => [`${q},${L.r[i]}`, i]));
  const rows = [];
  for (let r = -R; r <= R; r++) {
    const lo = Math.max(-R, -r - R);
    const hi = Math.min(R, -r + R);
    const row = [];
    for (let q = lo; q <= hi; q++) row.push(glyph(L, at.get(`${q},${r}`)));
    rows.push(' '.repeat(2 * lo + r + 2 * R) + row.join(' '));
  }
  return rows;
}

/** Runs the pre-game of map (`radius`, `seed`) to the pick; the sim, or `{error}`. */
export function pickSim(mod, seed, radius) {
  const sim = new mod.Sim(seed, radius);
  for (let n = 0; sim.phase() === 'pregame'; n++) {
    if (n > 2000) return { error: 'the pre-game did not end' };
    sim.act('{"type":"endTurn"}');
  }
  return { sim };
}

const tile = (n) => ({ tile: n });

/** The `StageSpec` copy of the pick of `sim`. */
export function copySpec(sim, { food = 1, nearest = false } = {}) {
  const L = JSON.parse(sim.layout());
  const st = JSON.parse(sim.state());
  const civs = Object.values(st.civs).sort((a, b) => a.id - b.id);
  const index = new Map(civs.map((c, k) => [c.id, k]));
  const byMarket = new Map(civs.map((c, k) => [c.market, k]));
  const own = new Set(civs.map((c) => c.clan));
  const hexd = (a, b) => (Math.abs(L.q[a] - L.q[b]) + Math.abs(L.r[a] - L.r[b]) + Math.abs(L.q[a] + L.r[a] - L.q[b] - L.r[b])) / 2;
  const near = (h) => civs.map((c, k) => [hexd(h, c.capital), k]).sort((x, y) => x[0] - y[0])[0][1];
  const spec = {
    map: ascii(L),
    food: [],
    rivers: [],
    sources: [],
    trails: [],
    tame: [],
    civs: civs.map((c) => tile(c.capital)),
    people: civs.reduce((s, c) => s + st.clans[c.clan].people, 0) / civs.length,
    clans: [],
    stores: [],
  };
  st.tiles.forEach((t, i) => {
    t.cap.forEach((cap, good) => {
      const amount = t.stock[good] + food * (cap - t.stock[good]);
      if (amount > 0) spec.food.push({ at: tile(i), good, amount });
    });
    if (L.river[i] > 0 && L.flow[i] >= 0 && L.terrain[i] !== TERRAIN.MARSH) {
      spec.rivers.push({ at: tile(i), flow: tile(L.flow[i]) });
    }
    if (L.source[i]) spec.sources.push({ at: tile(i), good: L.source[i] });
    if (t.trail) spec.trails.push({ at: tile(i), walks: t.traffic });
    if (t.tame > 0) spec.tame.push({ at: tile(i), tame: t.tame });
  });
  for (const c of Object.values(st.clans).sort((a, b) => a.id - b.id)) {
    if (own.has(c.id)) continue;
    const k = {
      home: tile(c.home),
      tiles: c.territory.map(tile),
      people: c.people,
      civ: c.civ == null ? null : index.get(c.civ),
      market: c.market == null ? null : (byMarket.get(c.market) ?? (nearest ? near(c.home) : null)),
      fields: c.fields ?? 0,
    };
    spec.clans.push(k);
  }
  for (const [k, c] of civs.entries()) {
    spec.stores.push({ civ: k, food: c.store.reduce((s, x) => s + x, 0) });
  }
  return spec;
}

/** `copyPick(engineDir, size, seed)`: the copy of a retro pick as a `StageSpec`, or `{error}`. */
export async function copyPick(engineDir, size, seed) {
  const mod = await load(engineDir);
  return copyPickWith(mod, size, seed);
}

export function copyPickWith(mod, size, seed) {
  const s = JSON.parse(mod.sizes()).find((x) => x.name === size);
  if (!s) return { error: `no size ${size}` };
  const p = pickSim(mod, seed, s.radius);
  if (p.error) return p;
  return { spec: copySpec(p.sim), civNames: Object.keys(civIds(p.sim)), sim: p.sim };
}
