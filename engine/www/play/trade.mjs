// Trading on the page (#554), on the trading stages. A clan that gives every working day to its route is a
// trader: its panel reads its days, its sale and no harvest, as `inspect` does at the same turn, and both
// festivals list it once. The flow layer draws the route between the two festival tiles and the goods move out
// and back along it, and stop with Flow off. The led civ's claim across the walk cuts it: the feed item centres
// on the barred tile, the old path stays marked and nothing moves on it; with a way round, the goods take it.
//   node www/play/trade.mjs [--out DIR]
import { mkdirSync, mkdtempSync, readFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { open } from '../play.mjs';
import { stage } from '../play-stage.mjs';

const args = process.argv.slice(2);
const at = args.indexOf('--out');
const out = resolve(at >= 0 ? args[at + 1] : mkdtempSync(join(tmpdir(), 'play-trade-')));
mkdirSync(out, { recursive: true });

let failed = false;
const need = (ok, msg) => {
  if (!ok) {
    console.error(`trade: ${msg}`);
    failed = true;
  } else console.log(`ok      ${msg}`);
};
const frames = 'new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))';
const spec = (name, lead) => ({ ...JSON.parse(readFileSync(fileURLToPath(new URL(`../../core/stage/${name}.json`, import.meta.url)), 'utf8')), lead });

const page = await open('');
const inspect = (t) => page.eval(`game.inspect(${JSON.stringify(t)})`);
const panel = () => page.panel();
const number = (p, label) => p.numbers.find((n) => n.label === label)?.value ?? null;
const endTurn = async () => {
  const turn = (await inspect('#1').catch(() => null))?.turn ?? (await page.eval('game.view().turn'));
  await page.key('Space');
  await page.until(`game.view().turn > ${turn}`);
  await page.eval(frames);
};
const choose = async (id) => {
  const v = await inspect(`#${id}`);
  const key = `${v.kind === 'market' ? 'festival' : v.kind}:${id}`;
  await page.eval(`game.map.centreOn(${v.at.tile}, { minK: 30, smooth: false })`);
  for (let n = 0; n < 12 && (await page.data()).selected !== key; n++) await page.click(v.at.tile);
  need((await page.data()).selected === key, `${key} is selected`);
  await page.eval(frames);
};
/** The drawn routes and marks at clock `t`. */
const drawnAt = (t) => page.eval(`(() => { game.map.flowClock = ${t}; game.map.drawNow(); return JSON.parse(JSON.stringify(game.map.flowDrawn)); })()`);
const routed = async () => {
  for (const c of await page.eval("game.list('clans')")) if ((await inspect(`#${c.id}`)).state.trading) return c.id;
  return null;
};
const centre = (i) => page.eval(`({ x: game.map.px[${i}], y: game.map.py[${i}] })`);
const gap = (a, b) => Math.hypot(a.x - b.x, a.y - b.y);

try {
  // ---- the full-share trader ----------------------------------------------------------------------------
  await stage(page, spec('trading-makes-no-goods', 0));
  const id = await routed();
  await endTurn();
  await choose(id);
  const seen = await inspect(`#${id}`);
  const k = seen.state;
  const t = k.trading;
  const p = await panel();
  need(seen.trader && number(p, 'Trader') != null && number(p, 'Lives by') === 'trading', 'its panel reads Trader');
  need(/^trading [\d.]+$/.test(number(p, 'Days')), `every day worked is trading: "${number(p, 'Days')}"`);
  need(k.harvest.every((x) => x === 0) && (seen.worked.gather ?? 0) === 0, 'it harvested nothing');
  need(number(p, 'Trades').includes('100% of its working days') && number(p, 'Trades').includes(`${t.home} → ${t.market}`), `the route and its share: "${number(p, 'Trades')}"`);
  const far = seen.rows.find((r) => r.role === 'visitor');
  need(far && far.market === t.market && far.net.some((x) => x > 0.01), 'inspect has its row at the second market, with a purchase');
  const goods = await page.eval("['game','grain','fruit','fish','shellfish','animals','salt','obsidian','beer']");
  const words = (net, sign) => goods.map((g, f) => (sign * net[f] > 0.005 ? `${g} ${Math.round(sign * net[f] * 100) / 100}` : null)).filter(Boolean).join(', ') || 'nothing';
  need(number(p, 'Sale') === `sold ${words(far.net, -1)} · bought ${words(far.net, 1)}`, `the panel's sale is inspect's: "${number(p, 'Sale')}"`);
  for (const m of [t.home, t.market]) {
    await choose(m);
    const rows = await page.eval(`[...document.querySelectorAll('#detail .listrow')].map((r) => r.textContent).filter((r) => r.startsWith('Clan ${id} '))`);
    need(rows.length === 1 && rows[0].includes(m === t.home ? 'its festival' : `trading from festival ${t.home}`), `festival ${m} lists it once with its role: ${rows}`);
  }

  // ---- the route and its goods, at a fixed camera -------------------------------------------------------
  await choose(id);
  await page.eval('game.map.fit()');
  const tiles = { home: (await inspect(`#${t.home}`)).at.tile, far: (await inspect(`#${t.market}`)).at.tile };
  const a = await drawnAt(1000);
  const b = await drawnAt(1400);
  const route = a.routes.find((r) => r.clan === id);
  need(route && route.path[0] === tiles.home && route.path.at(-1) === tiles.far && route.bright, 'the selected route runs from its festival tile to the second market’s, bright');
  const [from, to] = [await centre(tiles.home), await centre(tiles.far)];
  for (const [dir, end, carried] of [[1, to, t.offer], [-1, from, t.back]]) {
    const ma = a.marks.filter((m) => m.dir === dir);
    const mb = b.marks.filter((m) => m.dir === dir);
    const want = carried.map((x, g) => (x > 0.005 ? g : null)).filter((g) => g != null);
    need(ma.length > 0 && want.every((g) => ma.some((m) => m.good === g)) && ma.every((m) => want.includes(m.good)), `the marks ${dir > 0 ? 'out' : 'back'} are the goods it carried (${want})`);
    const nearer = ma.filter((m, i) => gap(mb[i], end) < gap(m, end)).length;
    need(nearer > ma.length / 2, `and they move ${dir > 0 ? 'out to the second market' : 'home'} (${nearer} of ${ma.length})`);
  }
  // A mark can pass under a tent or an army: on its way out it must be seen.
  const lit = await page.eval(`[1000, 1100, 1200, 1300, 1400].flatMap((t) => {
    game.map.flowClock = t; game.map.drawNow();
    const c = game.map.canvas, s = game.map.k * game.map.dpr;
    return game.map.flowDrawn.marks.filter((m) => m.good === 6 && m.dir === 1).map((m) => {
      const x = Math.round((m.x - game.map.cx) * s + c.width / 2), y = Math.round((m.y - game.map.cy) * s + c.height / 2);
      return Array.from(c.getContext('2d').getImageData(x, y, 1, 1).data.slice(0, 3));
    });
  })`);
  await page.eval('game.map.flowClock = 1000; game.map.drawNow();');
  need(lit.some((rgb) => rgb.every((v) => v > 200)), `a salt mark is painted on the canvas: ${lit.join(' / ')}`);
  await page.shot(join(out, 'trade.png'), 1);
  const flowBox = () => page.eval("(() => { const d = document.getElementById('v-flow'); d.click(); return d.checked; })()");
  need((await flowBox()) === false, 'View’s Flow of trade goes off');
  await page.eval("game.map.flowDrawn = { routes: [], marks: [] }");
  const off = await drawnAt(1000);
  need(off.marks.length === 0 && off.routes.length === 0, 'with Flow off no route and no load is drawn');
  need((await flowBox()) === true && (await drawnAt(1000)).marks.length > 0, 'and they come back with it');

  // ---- a claim across the walk --------------------------------------------------------------------------
  for (const [name, cut] of [['rival-land-cuts-a-route', true], ['route-walks-round-rival-land', false]]) {
    const s = spec(name, 1);
    await page.eval('game.map.flowClock = null');
    await stage(page, s);
    const id = await routed();
    // The claim goes in before the first turn: led, Blue loses its own clan to Red on the second.
    const before = (await inspect(`#${id}`)).state.trading;
    const claim = s.orders[0].order.tiles;
    const tile = async (mark) => {
      const rows = s.marks.map((r) => r.replaceAll(' ', ''));
      return page.eval(`(() => { const R = 7, rows = ${JSON.stringify(rows)}; for (let r = 0; r < rows.length; r++) { const i = rows[r].indexOf(${JSON.stringify(mark)}); if (i >= 0) return game.map.at(Math.max(-R, -(r - R) - R) + i, r - R); } })()`);
    };
    const v = await page.eval('game.view()');
    const capital = v.civs[v.player].capital;
    for (let n = 0; n < 12 && (await page.data()).selected !== `civ:${v.player}`; n++) await page.click(capital);
    await page.press('[data-action="claim-p"]');
    const painted = [];
    for (const m of [claim[1].mark, claim[0].mark, claim[2].mark]) {
      const i = await tile(m);
      await page.click(i);
      painted.push(i);
    }
    await page.key('Escape');
    const held = (await page.eval('game.view()')).civs[v.player].claim;
    need(painted.every((i) => held.includes(i)), `${name}: the led civ claims the three tiles with its claim control`);
    const x = painted[2];
    await endTurn();
    const after = (await inspect(`#${id}`)).state;
    if (cut) {
      need(!after.trading && after.route_end?.why === 'cut' && after.route_end.tile === x, `the route is cut at tile ${x}`);
      await page.eval("[...document.querySelectorAll('#feed li')].find((l) => l.textContent.includes('trading route is cut'))?.click()");
      await page.until('!game.map.anim');
      const mid = await page.eval('({ cx: game.map.cx, cy: game.map.cy })');
      const barred = await centre(x);
      need((await page.data()).selected === `clan:${id}` && Math.hypot(mid.cx - barred.x, mid.cy - barred.y) < 0.1, 'the feed’s cut selects the clan and centres on the barred tile');
      const p = await panel();
      need(number(p, 'Last cut')?.includes(`turn ${after.route_end.turn}`) && number(p, 'Last cut').includes(v.civs[v.player].name) && number(p, 'Trades') == null, `its panel names the cut, and no route: "${number(p, 'Last cut')}"`);
      const d = await drawnAt(1000);
      need(d.routes.some((r) => r.clan === id && r.cut === x && r.path.join() === before.path.join()) && !d.marks.some((m) => m.clan === id), 'the old path stays marked at the tile, with no load on it');
      await page.shot(join(out, 'trade-cut.png'), 1);
    } else {
      need(after.trading && !after.trading.path.includes(x) && before.path.includes(x), 'the route takes the way round');
      await choose(id);
      const d = await drawnAt(1000);
      need(d.routes.find((r) => r.clan === id)?.path.join() === after.trading.path.join() && d.marks.some((m) => m.clan === id), 'and the goods are drawn on it');
    }
  }
  // ---- the same stages on the Tests page ----------------------------------------------------------------
  for (const [name, turns] of [['trading-makes-no-goods', 1], ['route-walks-round-rival-land', 2]]) {
    await page.goto('?tests&pace=20');
    await page.until("document.body.dataset.screen === 'tests'");
    await page.eval(`document.querySelector('[data-test="${name}"]').click()`);
    for (let n = 0; n < turns; n++) await page.button('Step');
    await page.eval(frames);
    const d = await page.eval('(() => { game.testsMap.flowClock = 1000; game.testsMap.drawNow(); return JSON.parse(JSON.stringify(game.testsMap.flowDrawn)); })()');
    const barred = await page.eval('game.testsMap.at(-1, 0)');
    need(d.routes.length === 1 && d.marks.length > 0, `Tests page, ${name}: the route with its goods`);
    if (turns === 2) need(!d.routes[0].path.includes(barred), 'and it takes the way round the claimed tile');
    need((await page.eval("[...document.querySelectorAll('#tests-holds li')].every((l) => l.dataset.state === 'held')")) === true, 'every hold is held');
  }
  need(page.errors().length === 0, `no page errors ${page.errors().join('; ')}`);
} finally {
  await page.close();
}
if (failed) process.exit(1);
