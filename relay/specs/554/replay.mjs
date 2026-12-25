// The real-map checks of #554 (checks.md) on small 2, through the page: the led Gold claim that cuts a route and
// the same turn without it, and a watched game with a traced resale, a share decision and the +200 stores. Writes
// its readings and shots to relay/specs/554/page/. Build the page first (engine/build-web.sh), then
//   node relay/specs/554/replay.mjs [--to N]     (--to: the watched game's last turn past the pick, 200)
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { open } from '../../../engine/www/play.mjs';

const args = process.argv.slice(2);
const to = Number(args[args.indexOf('--to') + 1] || 0) || 200;
const out = fileURLToPath(new URL('page/', import.meta.url));
mkdirSync(out, { recursive: true });

// Turns past the pick, ids and tiles, found on this engine.
const CUT = { turn: 56, clan: 682, claim: [161, 186, 212, 239, 267, 296, 325, 355, 386, 418] };
const SALE = { turn: 4, seller: 292, home: 33, far: 34, buyer: 10 };
const SHARE = { clan: 175, turns: [15, 16, 17, 18, 19] };
const DRAWN = { turn: 4, clan: 134 };
const GOODS = ['game', 'grain', 'fruit', 'fish', 'shellfish', 'animals', 'salt', 'obsidian', 'beer'];

const log = [];
let failed = false;
const note = (key, value) => {
  log.push([key, value]);
  console.log(`${key}: ${JSON.stringify(value)}`);
};
const need = (ok, msg) => {
  note(ok ? 'ok' : 'FAIL', msg);
  if (!ok) failed = true;
};
const r2 = (x) => Math.round(x * 1000) / 1000;
const basket = (b) => Object.fromEntries(b.map((x, g) => [GOODS[g], r2(x)]).filter(([, x]) => Math.abs(x) > 0.0005));

const page = await open('?size=small&seed=2&run=1');
const frames = 'new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))';
const inspect = (t) => page.eval(`game.inspect(${JSON.stringify(t)})`);
const turnNow = () => page.eval('game.view().turn');
const pick = async (name) => {
  await page.until("document.body.dataset.phase === 'choose'");
  await page.button(name);
  await page.until("document.body.dataset.phase === 'main'");
  await page.until('!game.map.anim');
};
let past = 0;
const to_ = async (n) => {
  for (; past < n; past++) {
    const t = await turnNow();
    await page.key('Space');
    await page.until(`game.view().turn > ${t}`);
  }
  await page.eval(frames);
};
const choose = async (id) => {
  const v = await inspect(`#${id}`);
  const key = `${v.kind === 'market' ? 'festival' : v.kind}:${id}`;
  await page.eval(`game.map.centreOn(${v.at.tile}, { minK: 26, smooth: false })`);
  for (let n = 0; n < 16 && (await page.data()).selected !== key; n++) await page.click(v.at.tile);
  need((await page.data()).selected === key, `selected ${key}`);
  await page.eval(frames);
  const p = await page.panel();
  note(`panel ${key} at turn ${await turnNow()}`, { numbers: Object.fromEntries(p.numbers.map((n) => [n.label, n.value])), lists: p.lists });
};
const trade = async (id) => {
  const c = await inspect(`#${id}`);
  const t = c.state.trading;
  const row = {
    turn: c.turn, clan: id, civ: c.civ, festival: c.state.market ?? null, share: r2(c.state.trade ?? 0), worked: c.worked,
    route: t && { home: t.home, far: t.market, path: t.path, days: r2(t.days), daysThereAndBack: r2(t.cost), offered: basket(t.offer), back: basket(t.back), foodThisTurn: r2(t.realised), foodADay: r2(t.rate), expected: r2(t.estimate), learned: t.learned },
    rows: c.rows.map((r) => ({ market: r.market, role: r.role, net: basket(r.net), brought: basket(r.brought), kept: basket(r.kept), crossed: basket(r.crossed) })),
    cut: c.state.route_end ?? null,
  };
  note(`clan ${id}`, row);
  return row;
};
const drawn = (t) => page.eval(`(() => { game.map.flowClock = ${t}; game.map.drawNow(); return JSON.parse(JSON.stringify(game.map.flowDrawn)); })()`);
const shot = async (name) => {
  await page.eval(frames);
  await page.shot(join(out, `${name}.png`));
};

try {
  // ---- led Gold: the claim, then the same turn without it -----------------------------------------------
  for (const claimed of [true, false]) {
    if (!claimed) {
      await page.goto('?size=small&seed=2&run=1');
      past = 0;
    }
    await pick('Lead Gold');
    const v = await page.eval('game.view()');
    note('led', { civ: v.player, capital: v.civs[v.player].capital, pickTurn: v.turn, claimed });
    await to_(CUT.turn);
    await choose(CUT.clan);
    const before = await trade(CUT.clan);
    await drawn(1000);
    if (claimed) await shot('cut-before');
    if (claimed) {
      const capital = v.civs[v.player].capital;
      await page.eval(`game.map.centreOn(${capital}, { minK: 26, smooth: false })`);
      for (let n = 0; n < 16 && (await page.data()).selected !== `civ:${v.player}`; n++) await page.click(capital);
      await page.press('[data-action="claim-p"]');
      for (const i of CUT.claim) await page.click(i);
      await page.key('Escape');
      const held = (await page.eval('game.view()')).civs[v.player].claim;
      need(CUT.claim.every((i) => held.includes(i)), `Gold claims ${CUT.claim} at turn ${await turnNow()} with the claim control`);
    }
    await to_(CUT.turn + 1);
    await choose(CUT.clan);
    const after = await trade(CUT.clan);
    const far = (await inspect(`#${before.route.far}`)).at.tile;
    note('far market tile and holder', { far, civ: (await inspect(String(far))).civ });
    need(after.civ === before.civ && after.festival === before.festival, 'same civ and festival');
    const own = (await inspect(`#${CUT.clan}`)).state.territory;
    need(!CUT.claim.some((i) => own.includes(i)), `none of the claimed tiles is the clan's own ground (${own})`);
    if (claimed) {
      need(!after.route && after.cut?.why === 'cut' && after.cut.to === before.route.far, `the route is cut at tile ${after.cut?.tile}`);
      const d = await drawn(1000);
      need(d.routes.some((r) => r.clan === CUT.clan && r.cut === after.cut.tile) && !d.marks.some((m) => m.clan === CUT.clan), 'the old path marked, no load on it');
      await page.eval("[...document.querySelectorAll('#feed li')].find((l) => l.textContent.includes('trading route is cut'))?.click()");
      await page.until('!game.map.anim');
      await page.eval(frames);
      await page.shot(join(out, 'cut-feed.png'), 1);
    } else {
      need(after.route && after.route.far === before.route.far && Object.keys(after.route.back).length > 0, 'without the claim it delivers');
      await shot('open-after');
    }
  }

  // ---- watched ------------------------------------------------------------------------------------------
  await page.goto('?size=small&seed=2&run=1');
  past = 0;
  await pick('Watch');
  note('watched', { pickTurn: await turnNow() });
  await to_(SALE.turn);
  await choose(SALE.seller);
  const seller = await trade(SALE.seller);
  need(seller.route?.far === SALE.far && (seller.rows.find((r) => r.market === SALE.far)?.crossed.salt ?? 0) > 0.2, `clan ${SALE.seller} resells salt at ${SALE.far}`);
  await choose(SALE.far);
  const rows = (await inspect(`#${SALE.far}`)).cleared.flatMap((c) => c.rows);
  note(`clearing at ${SALE.far}`, rows.map((r) => ({ owner: r.owner, from: r.from, net: basket(r.net), crossed: basket(r.crossed) })));
  const off = GOODS.map((_, g) => rows.reduce((a, r) => a + r.net[g], 0));
  need(off.every((x) => Math.abs(x) < 1e-6), 'the rows balance good by good: what one bought another sold');
  await choose(SALE.home);
  await choose(SALE.buyer);
  note(`clan ${SALE.buyer} salt lots`, ((await inspect(`#${SALE.buyer}`)).state.lots ?? []).filter((l) => l.good === 6));

  await choose(DRAWN.clan);
  await trade(DRAWN.clan);
  const a = await drawn(1000);
  await shot('flow-t1000');
  const b = await drawn(1400);
  await shot('flow-t1400');
  note(`drawn routes of ${DRAWN.clan}`, a.routes.filter((r) => r.clan === DRAWN.clan));
  const marks = (d) => d.marks.filter((m) => m.clan === DRAWN.clan).map((m) => ({ good: GOODS[m.good], dir: m.dir, x: r2(m.x), y: r2(m.y) }));
  note('marks at 1000 and 1400', [marks(a), marks(b)]);
  need(marks(a).length > 0 && JSON.stringify(marks(a)) !== JSON.stringify(marks(b)), 'the marks move');
  await page.eval("document.getElementById('v-flow').click()");
  need((await drawn(1000)).routes.length === 0 || (await page.eval('game.map.on.flow')) === false, 'Flow off');
  await shot('flow-off');
  await page.eval("document.getElementById('v-flow').click()");
  await page.press('[data-role="panel-close"]');
  await page.eval('game.map.fit()');
  note('overview', { routes: (await drawn(1000)).routes.length });
  await shot('overview');

  for (const n of SHARE.turns) {
    await to_(n);
    await trade(SHARE.clan);
  }
  await choose(SHARE.clan);
  await shot('share');

  await to_(to);
  // The game ends at its limit, +200: its end screen's Play on shows the map again.
  if ((await page.data()).screen === 'end') await page.button('Play on');
  await page.until("document.body.dataset.screen === 'play'");
  const v = await page.eval('game.view()');
  const stores = [...Object.values(v.civs).map((c) => ({ id: c.id, kind: 'civ', tile: c.capital, lots: c.lots })), ...(v.settlements ?? []).map((s) => ({ id: s.id, kind: 'settlement', tile: s.tile, lots: s.lots, store: s.store })), ...Object.values(v.clans).map((c) => ({ id: c.id, kind: 'clan', tile: c.home, lots: c.lots, store: c.store }))];
  for (const s of stores) s.store ??= v.civs[s.id]?.store;
  const traced = stores
    .flatMap((s) => (s.lots ?? []).filter((l) => (l.good === 6 || l.good === 7) && l.markets.length > 0).map((l) => ({ kind: s.kind, id: s.id, tile: s.tile, good: GOODS[l.good], amount: (s.store?.[l.good] ?? 0) * l.share, source: l.source, markets: l.markets })))
    .filter((l) => l.amount > 0.05 && l.tile !== l.source && new Set(l.markets).size > 1)
    .sort((x, y) => (x.kind === 'clan') - (y.kind === 'clan') || y.amount - x.amount);
  note(`traced lots at +${to}`, traced.slice(0, 5));
  if (traced[0]) {
    await choose(traced[0].id);
    await shot('store-200');
    note('its source tile', await inspect(String(traced[0].source)));
  }
  need(page.errors().length === 0, `no page errors ${page.errors().join('; ')}`);
} finally {
  writeFileSync(join(out, 'readings.json'), `${JSON.stringify(log, null, 1)}\n`);
  await page.close();
}
if (failed) process.exit(1);
