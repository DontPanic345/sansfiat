// Flow: the trading clans' routes from their festival tile to their second market, the goods their walkers carry
// moving along them in both directions, and a cut route left on its old path with a cross on the tile that bars it.
// The selected clan's (or festival's) routes are bright, the others faint. With a store's good picked, each lot of it
// in the store is drawn as its chain, from the source through the tile of each market it changed hands at to the
// store, its width by share, the source marked. `view.flowDrawn` records the routes and marks, for scripts.
import { clock, tick, PERIOD } from '../flow-anim.js';

export const name = 'flow';

const COLOUR = { salt: '#f4f7fa', obsidian: '#0a0a0c', beer: '#f2b01e' };
// A mark's colour by good, in goods()' order: game, grain, fruit, fish, shellfish, animals, salt, obsidian, beer.
const GOODS = ['#c4663a', '#f3d35b', '#e0527a', '#5fb8e0', '#e9a58c', '#a98b62', '#ffffff', '#141418', '#f2b01e'];

export function draw(ctx, model, view) {
  trade(ctx, model, view);
  chains(ctx, view);
}

/** The point `s` (0 to 1) along the polyline of `tiles`, and its unit normal. */
function along(view, tiles, s) {
  const n = tiles.length - 1;
  const i = Math.min(n - 1, Math.floor(s * n));
  const f = s * n - i;
  const [a, b] = [tiles[i], tiles[i + 1]];
  const [dx, dy] = [view.px[b] - view.px[a], view.py[b] - view.py[a]];
  const len = Math.hypot(dx, dy) || 1;
  return { x: view.px[a] + dx * f, y: view.py[a] + dy * f, nx: -dy / len, ny: dx / len };
}

function stroke(ctx, view, tiles, width, colour) {
  ctx.beginPath();
  tiles.forEach((i, n) => (n === 0 ? ctx.moveTo(view.px[i], view.py[i]) : ctx.lineTo(view.px[i], view.py[i])));
  ctx.lineWidth = width;
  ctx.strokeStyle = colour;
  ctx.stroke();
}

function cross(ctx, view, i, px, bright) {
  const [x, y] = [view.px[i], view.py[i]];
  const r = Math.max(px * 7, 0.3);
  for (const [w, c] of [[5.5, 'rgba(0,0,0,0.85)'], [3, bright ? '#ff7b72' : 'rgba(255,123,114,0.85)']]) {
    ctx.beginPath();
    ctx.moveTo(x - r, y - r);
    ctx.lineTo(x + r, y + r);
    ctx.moveTo(x + r, y - r);
    ctx.lineTo(x - r, y + r);
    ctx.lineWidth = Math.max(px * w, 0.08);
    ctx.strokeStyle = c;
    ctx.stroke();
  }
}

/** The goods of `load` as marks over `tiles` at time `t`: out from the festival (`dir` 1) or home (`dir` -1),
 *  each good a train of its own on its own side of the line. */
function marks(view, tiles, load, dir, t, bright) {
  const px = 1 / view.k;
  const goods = load.map((x, g) => ({ x, g })).filter(({ x }) => x > 0.005);
  const each = Math.max(1, Math.min(4, Math.round((tiles.length - 1) / 3)));
  const side = dir * Math.max(px * (bright ? 4 : 2.5), 0.1);
  const out = [];
  goods.forEach(({ x, g }, n) => {
    for (let k = 0; k < each; k++) {
      let s = (t / PERIOD + (k + n / goods.length) / each) % 1;
      if (dir < 0) s = 1 - s;
      const at = along(view, tiles, s);
      const r = Math.max(px * (bright ? 3.5 + Math.min(2.5, Math.sqrt(x)) : 2.2), 0.07);
      out.push({ good: g, dir, x: at.x + at.nx * side, y: at.y + at.ny * side, r, amount: x });
    }
  });
  return out;
}

/** Every clan's route, the goods on it, and the marks of the routes lately cut. */
function trade(ctx, model, view) {
  const px = 1 / view.k;
  const t = clock(view);
  const drawn = { routes: [], marks: [] };
  view.flowDrawn = drawn;
  const clans = Object.values(model.v.clans);
  const picked = (k) => k.id === view.focus || (view.focusMarket != null && [k.trading?.home, k.trading?.market].includes(view.focusMarket));
  const anyPicked = clans.some((k) => (k.trading || k.route_end) && picked(k));
  ctx.lineCap = 'round';
  ctx.lineJoin = 'round';
  // The bright routes last, over the faint ones.
  for (const k of [...clans].sort((a, b) => picked(a) - picked(b))) {
    const bright = picked(k);
    const route = k.trading;
    const end = k.route_end;
    const cut = end?.why === 'cut' && end.path.length > 1 && (bright || (!route && model.v.turn - end.turn <= model.rules.trade_rest));
    if (cut) {
      ctx.globalAlpha = bright ? 0.9 : 0.55;
      ctx.setLineDash([Math.max(px * 6, 0.2), Math.max(px * 5, 0.16)]);
      stroke(ctx, view, end.path, Math.max(px * (bright ? 3 : 1.8), 0.05), '#ff7b72');
      ctx.setLineDash([]);
      ctx.globalAlpha = 1;
      cross(ctx, view, end.tile, px, bright);
      drawn.routes.push({ clan: k.id, path: end.path, cut: end.tile, bright });
    }
    if (!route || route.path.length < 2) continue;
    ctx.globalAlpha = bright ? 1 : anyPicked ? 0.18 : 0.4;
    if (bright) stroke(ctx, view, route.path, Math.max(px * 5, 0.12), 'rgba(0,0,0,0.75)');
    stroke(ctx, view, route.path, Math.max(px * (bright ? 2.5 : 1.3), 0.04), '#8fe3c8');
    drawn.routes.push({ clan: k.id, path: route.path, cut: null, bright });
    ctx.globalAlpha = bright ? 1 : anyPicked ? 0.35 : 0.75;
    for (const m of [...marks(view, route.path, route.offer, 1, t, bright), ...marks(view, route.path, route.back, -1, t, bright)]) {
      ctx.beginPath();
      ctx.arc(m.x, m.y, m.r, 0, 2 * Math.PI);
      ctx.fillStyle = GOODS[m.good];
      ctx.fill();
      // Obsidian is nearly black: edged light; the others' marks dark.
      ctx.lineWidth = Math.max(px, 0.02);
      ctx.strokeStyle = m.good === 7 ? '#ffffff' : '#000000';
      ctx.stroke();
      drawn.marks.push({ clan: k.id, good: m.good, dir: m.dir, x: m.x, y: m.y });
    }
  }
  ctx.globalAlpha = 1;
  if (drawn.marks.length) tick(view);
}

function chains(ctx, view) {
  const flow = view.flow;
  if (!flow || !flow.chains.length) return;
  const px = 1 / view.k;
  const colour = COLOUR[flow.good] ?? '#ffffff';
  // Obsidian is nearly black: its chain is edged light; the others' are edged dark.
  const edge = flow.good === 'obsidian' ? 'rgba(255,255,255,0.75)' : 'rgba(0,0,0,0.8)';
  const path = (tiles) => {
    ctx.beginPath();
    tiles.forEach((i, n) => (n === 0 ? ctx.moveTo(view.px[i], view.py[i]) : ctx.lineTo(view.px[i], view.py[i])));
    ctx.stroke();
  };
  ctx.globalAlpha = 1;
  ctx.setLineDash([]);
  ctx.lineCap = 'round';
  ctx.lineJoin = 'round';
  for (const { share, path: tiles } of flow.chains) {
    const w = 2 + 8 * share;
    for (const [c, k] of [[edge, w + 2.5], [colour, w]]) {
      ctx.strokeStyle = c;
      ctx.lineWidth = Math.max(px * k, 0.1);
      path(tiles);
    }
  }
  // The source of each chain, ringed: the tile the good was dug at.
  for (const source of new Set(flow.chains.map((c) => c.path[0]))) {
    ctx.beginPath();
    ctx.arc(view.px[source], view.py[source], 0.3, 0, 2 * Math.PI);
    ctx.lineWidth = Math.max(px * 4, 0.1);
    ctx.strokeStyle = edge;
    ctx.stroke();
    ctx.lineWidth = Math.max(px * 2, 0.05);
    ctx.strokeStyle = colour;
    ctx.stroke();
  }
}
