// Hex geometry over a build's `layout()`: distances, neighbours and land.
export function geo(L) {
  const n = L.q.length;
  const key = new Map(L.q.map((q, i) => [`${q},${L.r[i]}`, i]));
  const DIRS = [[1, 0], [1, -1], [0, -1], [-1, 0], [-1, 1], [0, 1]];
  const around = (i) =>
    DIRS.map(([dq, dr]) => key.get(`${L.q[i] + dq},${L.r[i] + dr}`)).filter((j) => j !== undefined);
  const dist = (a, b) =>
    (Math.abs(L.q[a] - L.q[b]) + Math.abs(L.r[a] - L.r[b]) + Math.abs(L.q[a] + L.r[a] - L.q[b] - L.r[b])) / 2;
  const land = (i) => L.terrain[i] !== 0 && L.terrain[i] !== 5; // sea and mountain are not land
  /** A shortest path over land from `a` to `b`, both included (BFS), or null. */
  const path = (a, b) => {
    const from = new Map([[a, null]]);
    const todo = [a];
    for (let k = 0; k < todo.length; k++) {
      const i = todo[k];
      if (i === b) break;
      for (const j of around(i)) {
        if (!from.has(j) && land(j)) {
          from.set(j, i);
          todo.push(j);
        }
      }
    }
    if (!from.has(b)) return null;
    const out = [];
    for (let i = b; i !== null; i = from.get(i)) out.push(i);
    return out.reverse();
  };
  return { n, around, dist, land, path };
}
