// What a painted tile makes of an army's zone or a civ's claim, and the lines the map draws for the
// selected unit. Pure: the play screen
// (`play.js`) holds the mode, sends the orders and draws.

/** The tiles of `zone` (a Set holding `home`) still connected to `home` through each other; `nb` is each tile's six
 *  neighbours in a row, -1 off the map. */
function connected(nb, zone, home) {
  const keep = new Set([home]);
  const todo = [home];
  while (todo.length) {
    const i = todo.pop();
    for (let d = 0; d < 6; d++) {
      const j = nb[i * 6 + d];
      if (j >= 0 && zone.has(j) && !keep.has(j)) {
        keep.add(j);
        todo.push(j);
      }
    }
  }
  return keep;
}

/** `tiles` round `home` with `i` added, or taken out with whatever is then no longer connected to `home`, as an order
 *  gives them: sorted, without `home`; null when nothing changes. */
function painted(nb, tiles, home, i, add) {
  let set = new Set(tiles);
  if (i === home || set.has(i) === add) return null;
  if (add) set.add(i);
  else {
    set.delete(i);
    set = connected(nb, set.add(home), home);
  }
  return [...set].filter((t) => t !== home).sort((a, b) => a - b);
}

/** Army `u`'s zone with tile `i` painted or unpainted (`mode`), or null when nothing changes. */
export const paintedZone = (nb, u, i, mode) => painted(nb, u.territory, u.tile, i, mode === 'paint');

/** Civ `c`'s claim with tile `i` claimed or unclaimed (`mode`), or null when nothing changes: only land is claimed (the
 *  engine says why not for the rest). */
export function paintedClaim(nb, c, i, mode, isLand) {
  if (!c || (mode === 'claim' && !isLand(i))) return null;
  return painted(nb, c.claim, c.capital, i, mode === 'claim');
}

/** A camp's line home, coloured by how much of its labour the line takes to feed it (`unitFood` a person a turn): green
 *  where a turn's food is cheap to carry, amber halfway, red when it is cut off. The thresholds are the page's to tune. */
function lineColour(u, unitFood) {
  const t = u.cut_off ? 1 : u.line.carry == null ? 0 : Math.min(1, (u.people * unitFood) / u.line.carry);
  // Green (120) at 0, amber (40) at a half, red (0) at 1.
  const hue = t < 0.5 ? 120 - (80 * t) / 0.5 : 40 - (40 * (t - 0.5)) / 0.5;
  return `hsl(${hue} 85% 55%)`;
}

/** The line the map draws for the selected unit `u` (null for none): an army's to its store, stopped where held ground cuts
 *  it; a scout's walk to its store. */
export function lineOf(u, unitFood) {
  if (u?.kind === 'scout') return u.store_walk?.path.length ? { tiles: [u.tile, ...u.store_walk.path], colour: '#f2dca4' } : null;
  if (u?.cut_at) {
    const stop = u.cut_at.path.indexOf(u.cut_at.at);
    return { tiles: [u.tile, ...u.cut_at.path.slice(0, stop + 1)], colour: lineColour(u, unitFood), cut: u.cut_at.at };
  }
  return u?.line?.path.length ? { tiles: [u.tile, ...u.line.path], colour: lineColour(u, unitFood) } : null;
}

/** The selected scout's route from where its search starts, as tile lists: known and possible; null without one. */
export function planOf(u) {
  if (!u?.plan) return null;
  const tiles = (p) => (p ? [u.route[0], ...p.path] : null);
  return { known: tiles(u.plan.known), possible: tiles(u.plan.possible) };
}
