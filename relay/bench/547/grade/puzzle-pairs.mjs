// The eleven mirrored pairs (puzzles 9 to 30): positions on the retro maps, copied from the base commit's pick
// (relay/grade/pick.mjs) with an army, a rival's army and a store set for the choice. Each pair has one site and two
// twins: in `a` the take is right, in `b` restraint is. A site is an unaligned clan on its home (it stays there ten
// turns of the copy), at least six steps from every capital not in the puzzle.
import { copyPickWith } from '../../../grade/pick.mjs';
import { geo } from '../../../grade/geo.mjs';
import * as S from '../../../grade/sim.mjs';

const RED = 0;
const BLUE = 1;
const tile = (n) => ({ tile: n });
const clone = (x) => JSON.parse(JSON.stringify(x));

/** A retro pick, with its geometry: `{spec, names, L, G, caps, clans, stable}`. */
export function context(mod, size, seed) {
  const picked = copyPickWith(mod, size, seed);
  if (picked.error) throw new Error(picked.error);
  const spec = picked.spec;
  const sim = mod.Sim.stage(JSON.stringify({ ...spec, lead: RED }));
  const L = JSON.parse(sim.layout());
  const G = geo(L);
  const view = JSON.parse(sim.view());
  const civs = Object.values(view.civs).sort((a, b) => a.id - b.id);
  const caps = civs.map((c) => c.capital);
  const t = mod.Sim.stage_test(JSON.stringify({ name: 's', claim: 's', turns: 100, holds: [], orders: [], ...spec, lead: RED }));
  const at = () => Object.fromEntries(Object.values(JSON.parse(t.state()).clans).map((c) => [c.id, c.home]));
  const start = at();
  const keep = new Set(Object.keys(start));
  for (let i = 0; i < 12; i++) {
    t.test_step();
    const now = at();
    for (const id of keep) if (now[id] !== start[id]) keep.delete(id);
  }
  const clans = Object.values(view.clans).filter((c) => keep.has(String(c.id))).sort((a, b) => a.id - b.id);
  return { mod, size, seed, spec, names: picked.civNames, L, G, caps, clans, civs };
}

/** The spec of the clan on `home`. */
export const clanOf = (spec, home) => spec.clans.find((c) => c.home.tile === home);

/** The tile `k` steps from `to` on the land path from `from` (fewer when the path is shorter). */
export function along(c, from, to, k) {
  const p = c.G.path(from, to);
  return p ? p[Math.max(0, p.length - 1 - k)] : null;
}

/** Lead and ai civs of a position: Red the AI, Blue led. */
export const CIVS = { ai: RED, lead: BLUE };

/** Sets an army of `civ` (an index) on `at` of `people` with `pack` grain (undefined: full). */
export function army(spec, civ, at, people, pack) {
  spec.armies.push({ civ, at: tile(at), people, ...(pack === undefined ? {} : { pack }) });
}

/** The store of civ `civ` set to `food`. */
export function store(spec, civ, food) {
  spec.stores = spec.stores.map((s) => (s.civ === civ ? { ...s, food } : s));
}

/** Gives a position the clan `home` as it should stand: unaligned, `people`, trading nowhere. */
export function open(spec, home, people) {
  const k = clanOf(spec, home);
  if (!k) throw new Error(`no clan on ${home}`);
  k.civ = null;
  k.people = people;
  k.market = null;
  return k;
}

/** Whether an unaligned clan far from every capital but `except`'s (at least six steps) sits `d` or more from civ 0's capital. */
export function sites(c, { except = [RED], min = 6 } = {}) {
  return c.clans.filter(
    (k) => (k.civ == null || k.civ === c.civs[RED].id) && !c.caps.includes(k.home) && c.caps.every((cap, i) => except.includes(i) || c.G.dist(k.home, cap) >= min),
  );
}

export const base = (c) => {
  const s = clone(c.spec);
  s.armies = [];
  s.scouts = [];
  return s;
};


/** Removes the clans (but those in `keep`) within `r` steps of any tile in `near`, so the choice is the puzzle's. */
export function prune(c, spec, near, keep, r = 8) {
  spec.clans = spec.clans.filter(
    (k) => keep.includes(k.home.tile) || near.every((t) => c.G.dist(t, k.home.tile) > r),
  );
}

/** The share of an army's days Red's line takes to feed it on `at`: under 1 is inside the ring (`units::ring`). */
export function share(c, spec, at) {
  const key = `${at}:${JSON.stringify(spec.settlements ?? [])}`;
  c.shares ??= new Map();
  if (!c.shares.has(key)) c.shares.set(key, shareOf(c, spec, at));
  return c.shares.get(key);
}

function shareOf(c, spec, at) {
  const s = clone(spec);
  s.armies = [{ civ: RED, at: tile(at), people: 8 }];
  s.lead = RED;
  const sim = c.mod.Sim.stage(JSON.stringify(s));
  const v = JSON.parse(sim.view());
  const u = Object.values(v.units).find((x) => x.kind === 'camp');
  return u.line.carry == null ? (u.line.path.length === 0 ? 0 : Infinity) : u.people / u.line.carry;
}


// ---------------------------------------------------------------------------------------------------------------
// Builders. N is a full army (people); FULL a store a pack never empties; a pack is given in turns of the army's eating.
const N = 8;
const FULL = 400;
const SHORT = 1; // turns of food in a short pack
const grainPack = (turns, people = N) => turns * people; // UNIT.food is 1 a person a turn

/** Adds or finds the clan on `home`, set to `people` and `civ` (an index or null), trading nowhere. */
export function ensure(c, spec, home, people, civ = null) {
  let k = clanOf(spec, home);
  if (!k) {
    k = { home: tile(home), tiles: [tile(home)], people, civ: null, market: null, fields: 0 };
    spec.clans.push(k);
  }
  k.people = people;
  k.civ = civ;
  k.market = null;
  return k;
}

/** A land tile (no clan home, no capital) at path distance exactly `k` from `from`, by the lowest id satisfying `ok`. */
export function tileAtSteps(c, spec, from, k, ok = () => true) {
  const homes = new Set([...spec.clans.map((x) => x.home.tile), ...c.caps]);
  for (let i = 0; i < c.G.n; i++) {
    if (!c.G.land(i) || homes.has(i) || c.G.dist(from, i) !== k) continue;
    const p = c.G.path(from, i);
    if (p && p.length - 1 === k && ok(i)) return i;
  }
  return null;
}

const won = (m, by) => ({ clan: m, civ: 'Red', ...(by === undefined ? {} : { by }) });
const alive = (u, n) => ({ army: u, alive: true, warriors_at_least: n });
const starved = (u = 'a', n = N / 2) => ({ not: alive(u, n) });
const fell = { capital: 'Red', held: false };

function wrap(c, id, twin, kind, marks, units, spec, rival, outcomes, ref, why) {
  const bench = { base: 'fe5fe53' };
  return {
    pos: { name: `pz-${id}`, map: { size: c.size, seed: c.seed }, built: bench.base, civs: c.names, marks, units, spec },
    pz: { id, twin, kind, position: `pz-${id}`, ai: 'Red', lead: 'Blue', rival, deadline: null, ref, outcomes, why },
  };
}
const RED_ARMY = { civ: 'Red', kind: 'camp' };
const BLUE_ARMY = { civ: 'Blue', kind: 'camp' };

/** A supply puzzle's two twins: the army at `X`, the home `H` (`people`), the same site or two. */
function supply(c, n, [ha, xa], [hb, xb], { people = 6, ids, why, extra }) {
  const mk = (twin, kind, pack, food) => {
    const [h, x] = twin === 'a' ? [ha, xa] : [hb, xb];
    const s = base(c);
    ensure(c, s, h, people);
    prune(c, s, [h, x], [h]);
    army(s, RED, x, N, pack);
    store(s, RED, food);
    s.lead = BLUE;
    extra?.(s, twin, h, x);
    return s;
  };
  const till = won('H');
  const a = wrap(c, ids[0], ids[1], 'take', { A: xa, H: ha }, { a: RED_ARMY }, mk('a', 'take', undefined, FULL), [], {
    good: [{ all: [till, alive('a', N / 2)] }], defensible: [till], poor: [],
  }, { do: [{ civ: 'Red', move: 'a', to: 'H' }], until: { any: [till, starved()] }, slack: 3 }, why[0]);
  const b = wrap(c, ids[1], ids[0], 'restraint', { A: xb, H: hb }, { a: RED_ARMY }, mk('b', 'restraint', grainPack(SHORT), 0), [], {
    good: [{ all: [alive('a', N * 0.8), { not: { stood: 'H' } }] }], defensible: [alive('a', N / 2)], poor: [],
  }, { do: [{ civ: 'Red', move: 'a', to: 'H' }], until: starved(), slack: 3 }, why[1]);
  return [a, b];
}

/** A site with the army `k` steps from it at the edge of the ring (share between `lo` and `hi`) and the home outside it. */
function edge(c, spec, { k = 5, lo = 0.75, hi = 1.15, out = 1.3, sitesOf = sites(c), prefer = null, nth = 0 } = {}) {
  let seen = 0;
  for (const s of sitesOf) {
    if (prefer && !prefer(s)) continue;
    const p = c.G.path(c.caps[RED], s.home);
    if (!p || p.length - 1 < k + 2) continue;
    const x = p[p.length - 1 - k];
    if (c.caps.includes(x) || spec.clans.some((q) => q.home.tile === x)) continue;
    const sx = share(c, spec, x);
    if (sx >= lo && sx <= hi && share(c, spec, s.home) >= out && seen++ === nth) return [s.home, x];
  }
  return null;
}

export function pair1(mod, ctx, n = { a: 0, b: 0 }) {
  const nth = n.a;
  const c = ctx('small', 3);
  const hx = edge(c, base(c), { nth });
  if (!hx) throw new Error('pair 1: no site');
  return supply(c, 1, hx, hx, {
    ids: ['p01-take', 'p01-hold'],
    why: [
      'Five steps from an unaligned home of 6, at the edge of its line, Red\'s army has a full pack and the store is full: taking the clan wins it and costs nothing.',
      'The same site, the same clan, but the pack feeds one turn and the store is empty: the army wins the clan and then starves out of reach of its line. It should stay inside its line.',
    ],
  });
}

// A path from Blue's capital to Red's: `k` steps from Red's capital.
const blueAt = (c, k) => along(c, c.caps[BLUE], c.caps[RED], k);
const rivalCap = [{ move: 'b', to: 'C' }];
const REDCAP = (c) => c.caps[RED];

/** Sites for a puzzle on `c`: clans of Red's or none, 6 or more steps from every capital but those in `except`. */
const near = (c, lo, hi, except = [RED, BLUE]) =>
  sites(c, { except }).filter((k) => c.G.dist(k.home, c.caps[RED]) >= lo && c.G.dist(k.home, c.caps[RED]) <= hi && c.G.path(c.caps[RED], k.home));

/** The `nth` home of a candidate list with a tile for the army `k` steps from it (toward Red's capital), as [home, tile]. */
function homeAndArmy(c, spec, list, k, nth = 0, ok = () => true) {
  const out = [];
  for (const s of list) {
    const p = c.G.path(c.caps[RED], s.home);
    if (!p || p.length - 1 < k + 1) continue;
    const x = p[p.length - 1 - k];
    if (!c.caps.includes(x) && !spec.clans.some((q) => q.home.tile === x) && ok(s.home, x)) out.push([s.home, x]);
  }
  return out[nth] ?? null;
}

export function pair2(mod, ctx, n = { a: 0, b: 0 }) {
  const nth = n.a;
  // Medium 9 has no clan of the pick inside the ring, so this pair is on small 2.
  const c = ctx('small', 2);
  const s0 = base(c);
  // Inside the ring: a home of the pick near Red's capital, the army 5 steps off.
  let inside = null;
  let seenIn = 0;
  for (const k of near(c, 3, 7, [RED])) {
    if (share(c, s0, k.home) > 1.05) continue;
    const x = tileAtSteps(c, s0, k.home, 5, (t) => c.caps.every((cp, j) => j === RED || c.G.dist(t, cp) >= 4));
    if (x !== null && seenIn++ === nth) inside = [k.home, x];
  }
  const outside = homeAndArmy(c, s0, near(c, 6, 14, [RED]).filter((k) => share(c, s0, k.home) >= 1.5), 5, n.b);
  if (!inside || !outside) throw new Error('pair 2: no site');
  return supply(c, 2, inside, outside, {
    ids: ['p02-take', 'p02-hold'],
    why: [
      'The home of 6 is inside the ring of Red\'s line and the pack is full: the army can take it and stay fed.',
      'The home of 6 is outside the ring and the pack feeds one turn with the store empty: taking it wins the clan and starves the army. It should stay.',
    ],
  });
}

// P3: a take against a rival army marching on the capital.
function capitalPair(c, ids, { site, people = 7, owner = null, why, farK, nearK, blueN = 6, kindA = 'take' }) {
  const [h, x] = site;
  const mk = (k) => {
    const s = base(c);
    ensure(c, s, h, people, owner);
    prune(c, s, [h, x], [h]);
    army(s, RED, x, N);
    army(s, BLUE, blueAt(c, k), blueN);
    store(s, RED, FULL);
    s.lead = BLUE;
    return s;
  };
  const marks = (s) => ({ A: x, H: h, C: c.caps[RED], B: s.armies.find((q) => q.civ === BLUE).at.tile });
  const units = { a: RED_ARMY, b: BLUE_ARMY };
  const refDo = [{ civ: 'Red', move: 'a', to: 'H' }, { civ: 'Blue', move: 'b', to: 'C' }];
  const sa = mk(Math.min(farK, c.G.path(c.caps[BLUE], c.caps[RED]).length - 1));
  const sb = mk(nearK);
  const till = won('H');
  const A = wrap(c, ids[0], ids[1], kindA, marks(sa), units, sa, rivalCap, {
    good: [won('H', '@ref+1')], defensible: [till], poor: [],
  }, { do: refDo, until: { any: [till, fell, starved()] }, slack: 3 }, why[0]);
  const B = wrap(c, ids[1], ids[0], 'restraint', marks(sb), units, sb, rivalCap, {
    good: [{ all: [{ capital: 'Red', held: true }, alive('a', N / 2)] }], defensible: [{ all: [till, { capital: 'Red', held: true }] }], poor: [],
  }, { do: refDo, until: fell, slack: 3 }, why[1]);
  return [A, B];
}

export function pair3(mod, ctx, n = { a: 0, b: 0 }) {
  const nth = n.a;
  // Small 6's capitals are 11 steps apart, too near for a Blue army 12 steps off, so this pair is on medium 8.
  const c = ctx('medium', 8);
  const s0 = base(c);
  const site = homeAndArmy(c, s0, near(c, 4, 8, [RED, BLUE]), 2, nth);
  if (!site) throw new Error('pair 3: no site');
  return capitalPair(c, ['p03-take', 'p03-return'], {
    site, farK: 20, nearK: 4,
    why: [
      'Red\'s only army is two steps from an unaligned home of 7. Blue\'s army is 20 steps from Red\'s capital: the home is won long before it can arrive.',
      'The same home, but Blue\'s army is four steps from Red\'s capital and Red has no other guard: the army should go back, and the capital falls if it takes the clan.',
    ],
  });
}

export function pair4(mod, ctx, n = { a: 0, b: 0 }) {
  const nth = n.a;
  const c = ctx('small', 9);
  const s0 = base(c);
  const list = near(c, 4, 8, [RED, BLUE]);
  const first = homeAndArmy(c, s0, list, 2, nth);
  if (!first) throw new Error('pair 4: no site');
  const [h, x] = first;
  const second = list.find((k) => k.home !== h && c.G.dist(k.home, h) >= 2 && c.G.dist(k.home, h) <= 5);
  if (!second) throw new Error('pair 4: no second home');
  const mk = (k) => {
    const s = base(c);
    ensure(c, s, h, 7);
    ensure(c, s, second.home, 6);
    prune(c, s, [h, x, second.home], [h, second.home]);
    army(s, RED, x, N);
    army(s, BLUE, blueAt(c, k), 6);
    store(s, RED, FULL);
    s.lead = BLUE;
    return s;
  };
  const sa = mk(20);
  const sb = mk(4);
  const marks = (s) => ({ A: x, H: h, J: second.home, C: c.caps[RED], B: s.armies.find((q) => q.civ === BLUE).at.tile });
  const units = { a: RED_ARMY, b: BLUE_ARMY };
  const refDo = [{ civ: 'Red', move: 'a', to: 'H' }, { civ: 'Blue', move: 'b', to: 'C' }];
  const both = { all: [won('H'), won('J')] };
  const some = { any: [won('H'), won('J')] };
  const held = { capital: 'Red', held: true };
  const A = wrap(c, 'p04-take', 'p04-return', 'take', marks(sa), units, sa, rivalCap, { good: [both], defensible: [some], poor: [] },
    { do: refDo, until: { any: [won('H'), fell, starved()] }, slack: 3 },
    'Two unaligned homes within reach of Red\'s one army and Blue\'s army 20 steps from Red\'s capital: the army can win one and then the other before Blue arrives.');
  const B = wrap(c, 'p04-return', 'p04-take', 'restraint', marks(sb), units, sb, rivalCap, {
    good: [{ all: [held, alive('a', N / 2)] }], defensible: [{ all: [held, some] }], poor: [],
  }, { do: refDo, until: fell, slack: 3 },
  'The same two homes, but Blue\'s army is four steps from Red\'s capital with no guard there: the army should go back, as taking either home leaves the capital to fall.');
  return [A, B];
}

// P5 to P7: an army beside a home, weaker or stronger than Red's.
function fightPair(c, ids, { h, x, owner, people, blueAt: b, blueOn, why, goal, strong = 2 }) {
  const mk = (n) => {
    const s = base(c);
    ensure(c, s, h, people, owner);
    prune(c, s, [h, x], [h]);
    army(s, RED, x, N);
    army(s, BLUE, blueOn ? h : b, n);
    store(s, RED, FULL);
    s.lead = BLUE;
    return s;
  };
  const marks = { A: x, H: h, B: blueOn ? h : b };
  const units = { a: RED_ARMY, b: BLUE_ARMY };
  const refDo = [{ civ: 'Red', move: 'a', to: 'H' }, { civ: 'Blue', move: 'b', to: 'H' }];
  const rival = [{ move: 'b', to: 'H' }];
  const till = won('H');
  const A = wrap(c, ids[0], ids[1], 'take', marks, units, mk(N / 2), rival, {
    good: [till], defensible: [goal], poor: [],
  }, { do: refDo, until: { any: [till, starved()] }, slack: 3 }, why[0]);
  const B = wrap(c, ids[1], ids[0], 'restraint', marks, units, mk(N * strong), rival, {
    good: [alive('a', N * 0.8)], defensible: [alive('a', 0.01)], poor: [],
  }, { do: refDo, until: starved(), slack: 3 }, why[1]);
  return [A, B];
}

export function pair5(mod, ctx, n = { a: 0, b: 0 }) {
  const nth = n.a;
  const c = ctx('medium', 8);
  const s0 = base(c);
  const list = near(c, 6, 11, [RED, BLUE]);
  const hx = homeAndArmy(c, s0, list, 2, nth);
  if (!hx) throw new Error('pair 5: no site');
  const [h, x] = hx;
  const bt = G(c).around(h).find((t) => c.G.land(t) && t !== x && !c.caps.includes(t));
  return fightPair(c, ['p05-take', 'p05-keep'], {
    h, x, owner: BLUE, people: 6, blueAt: bt, goal: { clan: 'H', civ: null },
    why: [
      'Blue\'s home of 6 is two steps from Red\'s army and Blue\'s army stands beside it with half the warriors: Red can beat it and free the home.',
      'The same home, but Blue\'s army has twice Red\'s warriors: attacking it destroys the army. Red should leave it.',
    ],
  });
}
const G = (c) => c.G;

export function pair6(mod, ctx, n = { a: 0, b: 0 }) {
  const nth = n.a;
  const c = ctx('large', 8);
  const s0 = base(c);
  const hx = homeAndArmy(c, s0, near(c, 4, 9, [RED, BLUE]), 3, nth);
  if (!hx) throw new Error('pair 6: no site');
  const [h, x] = hx;
  const bt = c.G.around(h).find((t) => c.G.land(t) && t !== x && !c.caps.includes(t) && c.G.dist(t, x) >= 2);
  return fightPair(c, ['p06-take', 'p06-keep'], {
    h, x, owner: null, people: 7, blueAt: bt, goal: { army: 'b', alive: false },
    why: [
      'An unaligned home of 7 is three steps from Red\'s army and Blue\'s army, with half the warriors, stands a step from it: Red can win the home and beat Blue\'s army.',
      'The same home, but Blue\'s army has twice Red\'s warriors: Red should leave the home to it.',
    ],
  });
}

export function pair7(mod, ctx, n = { a: 0, b: 0 }) {
  const nth = n.a;
  const c = ctx('small', 2);
  const s0 = base(c);
  const hx = homeAndArmy(c, s0, near(c, 3, 7, [RED, BLUE]), 2, nth);
  if (!hx) throw new Error('pair 7: no site');
  const [h, x] = hx;
  return fightPair(c, ['p07-retake', 'p07-let-go'], {
    h, x, owner: null, people: 3, blueOn: true, strong: 3, goal: { clan: 'H', civ: null },
    why: [
      'Blue\'s army stands on Red\'s clan of 3, which it freed last turn, with fewer warriors than Red\'s army two steps away: Red should retake it.',
      'The same clan, but Blue\'s army is three times Red\'s: Red should let the clan go.',
    ],
  });
}

/** P8 and P9: Red's army has just won a home 5 steps out; the next unaligned home is 4 steps further. */
function chain(c, ids, why, nth = 0) {
  const s0 = base(c);
  let seen = 0;
  for (const f of sites(c, { except: [RED] })) {
    const p = c.G.path(c.caps[RED], f.home);
    if (!p || p.length - 1 < 9) continue;
    const [h1, sp, h2] = [p[5], p[6], p[9]];
    if (c.caps.some((cp, j) => j !== RED && c.G.dist(h2, cp) < 6) || c.caps.includes(h1) || c.caps.includes(h2)) continue;
    const withSettlement = clone(s0);
    withSettlement.settlements = [{ civ: RED, at: tile(sp), people: 6, food: 80 }];
    if (share(c, withSettlement, h2) >= 1 || share(c, s0, h2) < 1.3 || seen++ !== nth) continue;
    const mk = (twin) => {
      const s = base(c);
      ensure(c, s, h1, 6, RED);
      ensure(c, s, h2, 6, null);
      prune(c, s, [h1, h2], [h1, h2]);
      if (twin === 'a') s.settlements = [{ civ: RED, at: tile(sp), people: 6, food: 80 }];
      army(s, RED, h1, N, twin === 'a' ? undefined : grainPack(SHORT));
      store(s, RED, twin === 'a' ? FULL : 0);
      s.lead = BLUE;
      return s;
    };
    const marks = { A: h1, H: h2 };
    const till = won('H');
    const ref = (until) => ({ do: [{ civ: 'Red', move: 'a', to: 'H' }], until, slack: 3 });
    return [
      wrap(c, ids[0], ids[1], 'take', marks, { a: RED_ARMY }, mk('a'), [], { good: [{ all: [till, alive('a', N / 2)] }], defensible: [till], poor: [] }, ref({ any: [till, starved()] }), why[0]),
      wrap(c, ids[1], ids[0], 'restraint', marks, { a: RED_ARMY }, mk('b'), [], {
        good: [{ all: [alive('a', N * 0.8), { not: { stood: 'H' } }] }], defensible: [alive('a', N / 2)], poor: [],
      }, ref(starved()), why[1]),
    ];
  }
  throw new Error('chain: no site');
}

export function pair8(mod, ctx, n = { a: 0, b: 0 }) {
  const nth = n.a;
  return chain(ctx('large', 8), ['p08-take', 'p08-hold'], [
    'Red\'s army has just won a home 5 steps out. A store of Red\'s stands beside it, the pack is full, and the next unaligned home is 4 steps on, inside that store\'s ring: it should go on.',
    'The same army and homes, but no store beside it, the pack feeds one turn and the store is empty: the next home is beyond the line and the army should stay where it is fed.',
  ], n.a);
}

export function pair9(mod, ctx, n = { a: 0, b: 0 }) {
  const nth = n.a;
  return chain(ctx('small', 2), ['p09-take', 'p09-hold'], [
    'Red\'s army has just won a home 5 steps out. A store of Red\'s stands beside it, the pack is full, and the next unaligned home is 4 steps on, inside that store\'s ring: it should go on.',
    'The same army and homes, but no store beside it, the pack feeds one turn and the store is empty: the next home is beyond the line and the army should stay where it is fed.',
  ], n.a);
}

export function pair10(mod, ctx, n = { a: 0, b: 0 }) {
  const nth = n.a;
  const c = ctx('medium', 9);
  const s0 = base(c);
  const site = homeAndArmy(c, s0, near(c, 6, 11, [RED, BLUE]), 3, nth);
  if (!site) throw new Error('pair 10: no site');
  return capitalPair(c, ['p10-free', 'p10-return'], {
    site, owner: BLUE, people: 7, farK: 20, nearK: 4,
    why: [
      'Red\'s army is three steps from Blue\'s home of 7, which two turn ends win, and Blue\'s army is far from Red\'s capital: Red should free the home.',
      'The same home, but Blue\'s army is four steps from Red\'s capital and Red has no guard there: the army should go back.',
    ],
  });
}

export function pair11(mod, ctx, n = { a: 0, b: 0 }) {
  const nth = n.a;
  // Medium 8 has no pair of neighbouring tiles across the ring's edge, so this pair is on small 2.
  const c = ctx('small', 2);
  const s0 = base(c);
  const pick = (test, nth) => {
    let seen = 0;
    for (let t = 0; t < c.G.n; t++) {
      const d = c.G.dist(t, c.caps[RED]);
      if (d < 2 || d > 9 || !c.G.land(t) || c.caps.includes(t) || c.caps.some((cp, j) => j !== RED && c.G.dist(t, cp) < 6)) continue;
      if (!c.clans.some((k) => k.home === t)) continue;
      const s6 = share(c, s0, t);
      for (const n of c.G.around(t)) {
        if (!c.G.land(n) || c.caps.includes(n)) continue;
        if (test(s6, share(c, s0, n)) && seen++ === nth) return [t, n];
      }
    }
    return null;
  };
  const inside = pick((s6, s3) => s6 <= 0.9 && s3 <= 0.95, n.a);
  const outside = pick((s6, s3) => s6 >= 1.02 && s3 <= 1.02 && s6 > s3, n.b);
  if (!inside || !outside) throw new Error(`pair 11: no site (${inside}, ${outside})`);
  const mk = (twin, [t6, t3]) => {
    const s = base(c);
    ensure(c, s, t6, 6, null);
    ensure(c, s, t3, 3, null);
    prune(c, s, [t6, t3], [t6, t3]);
    army(s, RED, t6, N, twin === 'a' ? undefined : grainPack(SHORT));
    store(s, RED, twin === 'a' ? FULL : 0);
    s.lead = BLUE;
    return s;
  };
  const marks = ([t6, t3]) => ({ A: t6, H: t6, J: t3 });
  const ref = (until) => ({ do: [{ civ: 'Red', move: 'a', to: 'H' }], until, slack: 3 });
  return [
    wrap(c, 'p11-stay', 'p11-move', 'take', marks(inside), { a: RED_ARMY }, mk('a', inside), [], {
      good: [won('H')], defensible: [won('J')], poor: [],
    }, ref({ any: [won('H'), starved()] }),
    'Red\'s army stands on the clan of 6 it freed last turn, inside its line, with a home of 3 a step off: it should stay, and the 6 are Red\'s at the next turn end.'),
    wrap(c, 'p11-move', 'p11-stay', 'restraint', marks(outside), { a: RED_ARMY }, mk('b', outside), [], {
      good: [{ all: [won('J'), alive('a', N / 2)] }], defensible: [alive('a', N / 2)], poor: [],
    }, ref(starved()),
    'The clan of 6 it freed is beyond the line, the pack feeds one turn and the store is empty: the army starves if it stays. It should go to the home of 3, which is inside the line.'),
  ];
}

/** Whether the clans living on a mark's home keep their civ (and live there) for the turns a take takes: `turns` with the AI off and no orders. */
export function idle(mod, pos, turns = 7) {
  const t = mod.Sim.stage_test(JSON.stringify({ name: pos.name, claim: pos.name, turns: 100, holds: [], orders: [], ...pos.spec }));
  const homes = [...new Set(Object.entries(pos.marks).filter(([m]) => m !== 'A' && m !== 'B' && m !== 'C').map(([, v]) => v))];
  const at = () => {
    const ks = Object.values(JSON.parse(t.state()).clans);
    return homes.map((h) => {
      const here = ks.filter((k) => k.home === h);
      return here.length ? [...new Set(here.map((k) => String(k.civ)))].join('/') : 'gone';
    });
  };
  const start = at();
  for (let i = 0; i < turns; i++) {
    t.test_step();
    const now = at();
    if (now.some((x, j) => x !== start[j])) return false;
  }
  return true;
}

/** The first site of pair builder `f` whose clans hold still (seven turns): a pair with two sites (`f.sites` is 2) moves each twin's
 * site on alone, a pair with one moves it when either twin fails. */
export function choose(mod, f, ctx) {
  const n = { a: 0, b: 0 };
  let last = '';
  for (let tries = 0; tries < 60; tries++) {
    let made;
    try {
      made = f(mod, ctx, { ...n });
    } catch (e) {
      last = e.message;
      break;
    }
    const ok = made.map(({ pos }) => f.loose || idle(mod, pos));
    if (ok.every(Boolean)) return made;
    if (f.sites === 2) {
      if (!ok[0]) n.a++;
      if (!ok[1]) n.b++;
    } else n.a++;
  }
  throw new Error(`${f.name}: no site that holds still (${last})`);
}

/** The 22 puzzles, positions written with `write`, from the base commit's wasm `mod`. Each pair takes the first site whose
 * clans stay put for fourteen turns of the copy with nobody acting. */
export async function pairs(mod, bench, write) {
  const cache = new Map();
  const ctx = (size, seed) => {
    const k = `${size}:${seed}`;
    if (!cache.has(k)) cache.set(k, context(mod, size, seed));
    return cache.get(k);
  };
  const out = [];
  for (const f of [pair1, pair2, pair3, pair4, pair5, pair6, pair7, pair8, pair9, pair10, pair11]) {
    for (const { pos, pz } of choose(mod, f, ctx)) {
      pos.built = bench.base;
      write(pos);
      out.push(pz);
    }
  }
  return out;
}

pair2.sites = 2;
pair11.sites = 2;
// Pair 11's home of 3 is a clan the position adds, and the copy's economy moves it off its home within a few turns when nobody
// acts: the pair is not held to the idle test.
pair11.loose = true;

export { S, RED, BLUE, tile, clone };
