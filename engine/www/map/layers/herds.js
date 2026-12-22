// Herds: small side-on beasts on the grass of every clan that keeps a herd, one for every 3 animals, at least 1
// and at most 8. They are dealt round the clan's tiles with grazing, in tile order and its home last, up to three on a
// tile, in its lower half at places fixed by the tile's index, lower still where a clan lives, clear of its tent. Drawn over the territories and under the clans.
export const name = 'herds';

const HIDE = '#3a2314';
const EDGE = '#f6ecd2';
/** The animals one mark stands for, and the most marks a clan has. */
const PER = 3, MOST = 8;
/** A beast's body width in world units (about 0.3 of a tile, which is sqrt3 wide), and its least in css px. */
const BODY = 0.5, MIN_PX = 7;
/** The three places a tile has, from its centre in a pointy-top hex of circumradius 1: low on either side, then lowest. */
const PLACES = [[-0.42, 0.44], [0.36, 0.44], [-0.04, 0.74]];
/** The same on a clan's home: under its tent, whose foot is 0.4 below the centre. */
const HOME_PLACES = [[-0.3, 0.7], [0.3, 0.7], [0, 0.88]];

/** How many marks a herd of `animals` has. */
export const marksOf = (animals) => Math.min(MOST, Math.max(1, Math.round(animals / PER)));

/** Each clan's marks on the map, `[{clan, tile, x, y, flip}]` in world units, back to front. */
export function marks(model, view) {
  const taken = new Map(); // tile -> marks already on it
  const out = [];
  const homes = new Set(Object.values(model.v.clans).map((c) => c.home));
  for (const c of Object.values(model.v.clans)) {
    if (!c.herd || c.herd.animals <= 0) continue;
    const grass = c.territory.filter((i) => view.l.graze[i] > 0 && model.clanAt(i) === c.id).sort((a, b) => (a === c.home) - (b === c.home) || a - b);
    let left = marksOf(c.herd.animals);
    for (let j = 0; left > 0 && j < grass.length * PLACES.length; j++) {
      const i = grass[j % grass.length];
      const n = taken.get(i) ?? 0;
      if (n >= PLACES.length) continue;
      taken.set(i, n + 1);
      left--;
      const [dx, dy] = (homes.has(i) ? HOME_PLACES : PLACES)[n];
      // The tile's index mirrors its places and sets which way each beast faces.
      const side = i % 2 ? -1 : 1;
      out.push({ clan: c.id, tile: i, x: view.px[i] + side * dx, y: view.py[i] + dy, flip: (i + n) % 3 === 0 ? -1 : 1 });
    }
  }
  return out.sort((a, b) => a.y - b.y || a.x - b.x);
}

/** One beast `w` wide (its body), its middle at (x, y), its head to the right unless `flip` is -1: the pale edge
 *  first, then the dark over it. */
function beast(ctx, x, y, w, flip) {
  ctx.save();
  ctx.translate(x, y);
  ctx.scale(flip * w, w);
  const legs = () => {
    ctx.beginPath();
    for (const lx of [-0.36, -0.17, 0.15, 0.34]) {
      ctx.moveTo(lx, 0.05);
      ctx.lineTo(lx, 0.5);
    }
  };
  const shape = () => {
    ctx.beginPath();
    ctx.ellipse(-0.04, -0.02, 0.46, 0.25, 0, 0, 2 * Math.PI);
    ctx.moveTo(0.73, -0.27);
    ctx.ellipse(0.53, -0.27, 0.2, 0.16, 0.35, 0, 2 * Math.PI);
    ctx.moveTo(0.22, -0.16);
    ctx.lineTo(0.45, -0.38);
    ctx.lineTo(0.55, -0.2);
    ctx.lineTo(0.36, 0.02);
    ctx.closePath();
  };
  ctx.lineJoin = 'round';
  ctx.lineCap = 'round';
  ctx.strokeStyle = EDGE;
  ctx.lineWidth = 0.34;
  legs();
  ctx.stroke();
  shape();
  ctx.stroke();
  ctx.strokeStyle = HIDE;
  ctx.lineWidth = 0.13;
  legs();
  ctx.stroke();
  ctx.fillStyle = HIDE;
  shape();
  ctx.fill('nonzero');
  ctx.restore();
}

export function draw(ctx, model, view) {
  const w = Math.max(BODY, MIN_PX / view.k);
  for (const m of marks(model, view)) {
    if (view.onScreen(m.tile)) beast(ctx, m.x, m.y, w, m.flip);
  }
}
