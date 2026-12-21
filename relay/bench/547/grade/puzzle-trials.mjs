// The first eight puzzles: `stages.py`'s worlds, ported. A radius-7 plain with sea on its rim, civ A (Red) at (-4, 0)
// and civ B (Blue) at (4, 0), the fork at (-1, 0). Red's army stands on the fork and the AI plays Red; Blue is led
// and moves only as the puzzle's `rival` orders it. Tiles are axial (q, r). The reflection (q, r) -> (q + r, -r)
// fixes the capitals and the fork and swaps the two sides.
const R = 7;
const MAP = Array.from({ length: 2 * R + 1 }, (_, r) => {
  const n = 2 * R + 1 - Math.abs(r - R);
  return ' '.repeat(Math.abs(r - R)) + Array.from({ length: n }, (_, i) => (r === 0 || r === 2 * R || i === 0 || i === n - 1 ? '~' : '.')).join(' ');
});
const A = [-4, 0];
const B = [4, 0];
const FORK = [-1, 0];
const mirror = ([q, r]) => [q + r, -r];
const cell = ([q, r]) => [r + R, q - Math.max(-R, -R - r)];

function grid(pos) {
  return Array.from({ length: 2 * R + 1 }, (_, row) => {
    const toks = Array(2 * R + 1 - Math.abs(row - R)).fill('.');
    for (const [m, t] of Object.entries(pos)) {
      const [rr, i] = cell(t);
      if (rr === row) toks[i] = m;
    }
    return ' '.repeat(Math.abs(row - R)) + toks.join(' ');
  });
}

const clan = (m, people, civ = null) => ({ home: { mark: m }, tiles: [{ mark: m }], people, ...(civ === null ? {} : { civ }) });
const army = (civ, m, people) => ({ civ, at: { mark: m }, people });

function world(pos, armies, clans) {
  const homes = Object.keys(pos).filter((m) => !'AB'.includes(m) && m === m.toUpperCase() && m !== m.toLowerCase());
  return {
    map: MAP,
    marks: grid(pos),
    civs: [{ mark: 'A' }, { mark: 'B' }],
    people: 12,
    lead: 1,
    food: homes.flatMap((m) => [0, 1, 2, 3, 4].map((good) => ({ at: { mark: m }, good, amount: 40 }))),
    armies,
    clans,
    scouts: [],
    stores: [{ civ: 0, food: 60 }, { civ: 1, food: 60 }],
  };
}

/** The eight worlds, by name, each with the marks it uses (axial) and the puzzle's choice. */
export function trials() {
  const out = [];
  const h = [-1, -1];
  const j = [-2, 1];
  for (const [owner, tag] of [[null, 'neutral'], [1, 'rival']]) {
    for (const flip of [0, 1]) {
      const [big, small] = flip === 0 ? [h, j] : [j, h];
      const pos = { A, B, f: FORK, G: big, S: small };
      out.push({ name: `take-${tag}-${flip}`, kind: 'take', pos, spec: world(pos, [army(0, 'f', 6)], [clan('G', 9, owner), clan('S', 3, owner)]), big: 'G', small: 'S', owner });
    }
  }
  for (const [tag, [home, camp]] of [['near', [[-1, -1], [1, -3]]], ['far', [[-1, -2], [1, -4]]]]) {
    for (const flip of [0, 1]) {
      const [target, other, b] = flip === 0 ? [home, mirror(home), camp] : [mirror(home), home, mirror(camp)];
      const pos = { A, B, f: FORK, T: target, O: other, N: [0, 0], b };
      out.push({ name: `defend-${tag}-${flip}`, kind: 'defend', pos, spec: world(pos, [army(0, 'f', 6), army(1, 'b', 3)], [clan('T', 9, 0), clan('O', 9, 0), clan('N', 3)]), target: 'T' });
    }
  }
  return out;
}

/** The tile index of axial (q, r) in a staged world's layout. */
export function tileAt(L, [q, r]) {
  for (let i = 0; i < L.q.length; i++) if (L.q[i] === q && L.r[i] === r) return i;
  throw new Error(`no tile at ${q},${r}`);
}
