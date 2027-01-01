// Feasts: a jar with foam on a dark disc, above a feast's festival ring and to the right of the town mark, clear
// of the capital, larger the fuller the feast.

export const name = 'feasts';

/** The feast under which no jar is drawn. */
const LEAST = 0.02;

export function draw(ctx, model, view) {
  const px = 1 / view.k;
  for (const m of Object.values(model.v.markets)) {
    if (!(m.feast >= LEAST) || !view.onScreen(m.tile)) continue;
    // Half the jar's height: a share of a hex, and no smaller than shows zoomed out.
    const s = Math.max(0.42, px * 12) * (0.8 + 0.5 * m.feast);
    jar(ctx, view.px[m.tile] + 0.8, view.py[m.tile] - 1.1, s, px);
  }
}

function jar(ctx, x, y, s, px) {
  ctx.save();
  ctx.translate(x, y);
  ctx.scale(s, s);
  ctx.lineWidth = Math.max((1.5 * px) / s, 0.1);
  ctx.beginPath();
  ctx.arc(0, -0.05, 1.3, 0, 2 * Math.PI);
  ctx.fillStyle = 'rgba(20,10,4,0.82)';
  ctx.fill();
  ctx.strokeStyle = '#ffd479';
  ctx.stroke();
  ctx.strokeStyle = '#1d0f05';
  // The jar: a narrow neck over a round belly.
  ctx.beginPath();
  ctx.moveTo(-0.45, -0.45);
  ctx.lineTo(0.45, -0.45);
  ctx.bezierCurveTo(0.35, -0.15, 0.85, 0, 0.75, 0.45);
  ctx.quadraticCurveTo(0.65, 1, 0, 1);
  ctx.quadraticCurveTo(-0.65, 1, -0.75, 0.45);
  ctx.bezierCurveTo(-0.85, 0, -0.35, -0.15, -0.45, -0.45);
  ctx.closePath();
  ctx.fillStyle = '#e08a2c';
  ctx.fill();
  ctx.stroke();
  // Its foam: three heads over the lip.
  ctx.beginPath();
  for (const [fx, fy, r] of [[-0.35, -0.6, 0.32], [0.35, -0.6, 0.32], [0, -0.8, 0.38]]) {
    ctx.moveTo(fx + r, fy);
    ctx.arc(fx, fy, r, 0, 2 * Math.PI);
  }
  ctx.stroke();
  ctx.fillStyle = '#fffbea';
  ctx.fill();
  ctx.restore();
}
