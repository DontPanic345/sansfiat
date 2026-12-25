// The clock the goods on a trading route move by (layers/flow.js). `view.flowClock` is null while it runs, or a
// number of milliseconds that freezes it, for a script's two samples and a shot. It stands still when the page is
// hidden or the reader asks for less motion, and nothing asks for a frame unless the flow layer drew a moving load.

/** Milliseconds a load takes along its route. */
export const PERIOD = 4000;
/** Milliseconds between frames while goods move. */
const FRAME = 50;

const calm = typeof matchMedia === 'function' ? matchMedia('(prefers-reduced-motion: reduce)') : null;
const wired = new WeakSet();
const waiting = new WeakSet();

const still = (view) => view.flowClock != null || !!calm?.matches || document.hidden;

/** The time the marks are drawn at. */
export function clock(view) {
  if (view.flowClock != null) return view.flowClock;
  return calm?.matches ? 0 : performance.now();
}

/** After a draw with moving goods: asks for the next frame, unless they stand still. */
export function tick(view) {
  if (!wired.has(view)) {
    wired.add(view);
    document.addEventListener('visibilitychange', () => view.requestDraw());
    calm?.addEventListener('change', () => view.requestDraw());
  }
  if (still(view) || waiting.has(view) || !view.canvas.offsetParent) return;
  waiting.add(view);
  setTimeout(() => {
    waiting.delete(view);
    view.requestDraw();
  }, FRAME);
}
