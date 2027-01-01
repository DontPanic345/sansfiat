// The armed map clicks of the play screen: a unit's Move to… (`'move'`), a scout's route start (`'start'`) and its
// end (`'to'`), the right-click that moves the selected unit, the start mark on the map, and the tile tooltip's order
// lines. The screen hands each call its host: {view (MapView), v (Sim.view()), order (sends an order), panelDraw
// (redraws the panel), sites (where a signpost would draw a daughter, `[[tile, worth], …]`)}.

import { civOrder, f1, plural, routeWords, unitOrder } from '../panels.js';

/** The selected unit's armed click: `arm` is 'move', 'start', 'to' or null; `start` is a route's start tile (or
 *  null); `unit` is the unit they belong to. */
export const routing = { arm: null, start: null, unit: null, refusal: null };

/** Forgets the armed click and the route's start, and takes `unit` as the one they belong to. */
export function resetRouting(unit = null) {
  routing.arm = null;
  routing.refusal = null;
  routing.start = null;
  routing.unit = unit;
}

/** A route or a clear went through: the armed click and the start are done. */
export function routeDone() {
  routing.arm = null;
  routing.start = null;
}

/** The start mark a scout's route has begun from: `{tile, colour}` in its civ's colour, or null. */
export function startMark(v) {
  const u = routing.start != null && routing.unit != null ? v.units[routing.unit] : null;
  return u && u.kind === 'scout' ? { tile: routing.start, colour: v.civs[u.civ]?.color ?? '#fff' } : null;
}

/** Puts the start mark and an armed signpost's sites on the map, and the start in `body.dataset.routeStart` (the start's tile, or empty). */
export function markStart(h) {
  const mark = startMark(h.v);
  h.view.setRouteStart(mark);
  // While Signpost… is armed, the tiles where one would draw a daughter are lit.
  h.view.setSites(routing.arm === 'signpost' ? h.sites() : null);
  document.body.dataset.routeStart = mark ? mark.tile : '';
}

/** The armed click's state on the page: the crosshair cursor, and `body.dataset.armed`; and the start mark. */
export function syncArm(h) {
  document.body.dataset.armed = routing.arm ?? '';
  h.view.setArmed(routing.arm != null);
  markStart(h);
}

/** Arms a map click: 'move', 'start' or 'to'. A press arms and never disarms: a second press of the same button
 *  leaves it armed, and Escape disarms (as a click off the map and a finished order do). */
export function arm(kind, h) {
  routing.arm = kind;
  routing.refusal = null;
  syncArm(h);
  h.panelDraw();
}

/** Drops the route's start mark (Escape, once nothing is armed). */
export function clearStart(h) {
  routing.start = null;
  syncArm(h);
  h.panelDraw();
}

/** Disarms the armed click (Escape). */
export function disarm(h) {
  routing.arm = null;
  routing.refusal = null;
  syncArm(h);
  h.panelDraw();
}

/** The map click after an armed button: a start, a move, or a route's end, which sends `route` from the start (or
 *  the unit's tile). A click off the map only disarms. */
export function armedPick(i, h) {
  const kind = routing.arm;
  routing.arm = null;
  if (i < 0) {
    h.panelDraw();
    syncArm(h);
    return;
  }
  if (kind === 'start') {
    routing.start = i;
    h.panelDraw();
    syncArm(h);
    return;
  }
  if (kind === 'signpost') {
    if (h.v.player == null) return;
    const action = civOrder(h.v.player, { type: 'signpost', tile: i });
    // Refused, the click stays armed and the panel says why.
    routing.refusal = h.check(action) || null;
    if (routing.refusal) {
      routing.arm = kind;
      syncArm(h);
      h.panelDraw();
    } else {
      syncArm(h);
      h.order(action);
    }
    return;
  }
  const u = h.v.units[routing.unit];
  if (!u) return;
  if (kind === 'move') h.order(unitOrder(u, { type: 'move', to: i }));
  else h.order(unitOrder(u, { type: 'route', from: routing.start ?? u.tile, to: i }));
}

/** A right-click: the selected camp or scout of the player's goes to the tile. */
export function onCommand(i, h) {
  const u = routing.unit != null ? h.v.units[routing.unit] : null;
  if (i < 0 || !u || u.civ !== h.v.player || (u.kind !== 'camp' && u.kind !== 'scout')) return;
  h.order(unitOrder(u, { type: 'move', to: i }));
}

/** The order lines of the tile tooltip for tile `i` and the selected unit `u` (or null): "Move here" for the
 *  player's camp or scout. */
export function orderTip(sim, u, i, v) {
  if (!u || u.civ !== v.player || (u.kind !== 'camp' && u.kind !== 'scout')) return [];
  const lines = [];
  const r = JSON.parse(sim.path(u.tile, i, u.id));
  lines.push(r ? `Move here: ${routeWords(r)}` : 'No route');
  if (r && u.kind === 'camp') {
    const line = JSON.parse(sim.lineFrom(u.id, i));
    const carries = line?.carry == null ? 'without limit' : f1(line.carry);
    lines.push(line ? `Its line would carry ${carries} there against the ${f1(line.eats)} it eats` : 'No line would reach it there');
    lines.push(`Its pack lasts ${plural(Math.round(u.food_turns), 'turn')}`);
  }
  return lines;
}
