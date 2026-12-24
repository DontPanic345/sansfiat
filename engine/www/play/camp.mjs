// A camp in the page (touch points 15-18): its panel has a name, a doing line, numbers with tooltips, its
// reasons and one button row (Move to…, Paint, Unpaint, Forage, Pillage, Resupply, the two switches,
// Disband…); Move to… arms a click and sets `dest`; right-click moves; P and drag paint a zone and U
// unpaints; each action applies or is greyed with a reason; Disband… opens a count. The line home: a camp
// walks out on its land and goes hungry past its line's reach. Then the hold: a thicker army raises to seven
// warriors, marches onto a rival camp's post and cuts its line. Each part is a staged game on a plains map of
// radius 8, the led civ's capital at A (-4, 0) and the rival's at B (4, 0); grain lies on every tile, so the
// camps do not starve on the march.   node www/play/camp.mjs [--out DIR]
import { mkdirSync, mkdtempSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { open } from '../play.mjs';
import { grid, marks, stage } from '../play-stage.mjs';

const args = process.argv.slice(2);
const at = args.indexOf('--out');
const out = resolve(at >= 0 ? args[at + 1] : mkdtempSync(join(tmpdir(), 'play-camp-')));
mkdirSync(out, { recursive: true });

let failed = false;
const fail = (msg) => {
  console.error(`camp: ${msg}`);
  failed = true;
};
const need = (ok, msg) => {
  if (!ok) fail(msg);
  else console.log(`ok      ${msg}`);
};
const frames = 'new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))';

/** Clicks tile `i` until the selection is `key` (a click on a stack moves to its next thing). */
async function selectKey(page, key, i) {
  for (let n = 0; n < 8; n++) {
    if ((await page.data()).selected === key) return;
    await page.click(i);
    await page.eval(frames);
  }
  throw new Error(`clicking tile ${i} never selected ${key}`);
}

// The staged games: the led civ's capital at A, the rival's at B, the rival's camp's post at P (hold only). Grain lies
// on the led civ's land (within three steps of A), so a camp there is fed; past that it goes hungry.
const R = 8;
const A = [-7, 0];
const FOOD = [];
for (let q = -R; q <= R; q++) for (let r = -R; r <= R; r++) if (Math.max(Math.abs(q), Math.abs(r), Math.abs(q + r)) <= R && Math.max(Math.abs(q - A[0]), Math.abs(r - A[1]), Math.abs(q - A[0] + r - A[1])) <= 3) FOOD.push({ at: { tile: indexOf(q, r) }, good: 1, amount: 200 });
// A wall of sea down the column q = 1 cuts the led civ's side off from the rival's: its army can't walk to the capital.
// The hold's map has a gap at (1, 0), so its camp can march to the rival's post.
const wall = (gap) => grid(R, (q, r) => (q === 1 && !(gap && r === 0) ? '~' : Math.max(Math.abs(q), Math.abs(r), Math.abs(q + r)) === R ? '~' : '.'));
const BASE = {
  map: wall(false),
  marks: marks(R, { A: [-7, 0], B: [4, 0], P: [3, 0], X: [-5, 0], Z: [-5, 1] }),
  civs: [{ mark: 'A' }, { mark: 'B' }],
  people: 40,
  lead: 0,
  stores: [{ civ: 0, food: 400 }],
  food: FOOD,
};
// The panel and the line home: the led civ's camp of three warriors on its capital.
// The led civ's claim is the capital's ring; the page paints X and Z (two and three steps out) into it before the
// checks that need land (`paintClaim`).
const SPEC = { ...BASE, armies: [{ civ: 0, at: { mark: 'A' }, people: 3 }] };
// The hold: a camp of one warrior on the capital (raised to seven by the hold), and a rival camp of three on its post.
// The hold's march is across the gap: grain lies on every tile of its map, so the camp is fed on the way.
const ALL = [];
for (let q = -R; q <= R; q++) for (let r = -R; r <= R; r++) if (Math.max(Math.abs(q), Math.abs(r), Math.abs(q + r)) < R) ALL.push({ at: { tile: indexOf(q, r) }, good: 1, amount: 200 });
const HOLD_SPEC = { ...BASE, map: wall(true), food: ALL, armies: [{ civ: 0, at: { mark: 'A' }, people: 1 }, { civ: 1, at: { mark: 'P' }, people: 3 }] };

/** The tile index of (q, r) on a radius-R map, as `map::index` numbers it: column by column, each from the top. */
function indexOf(q, r) {
  let i = 0;
  for (let c = -R; c < q; c++) i += 2 * R + 1 - Math.abs(c);
  return i + r - Math.max(-R, -q - R);
}

/** Paints `tiles` into the led civ's claim, as a player does: the civ selected from the bar, P, a click a tile, Escape. */
async function paintClaim(page, tiles) {
  const civ = await page.eval('game.view().player');
  await page.eval(`document.querySelector('button.chip[data-civ="${civ}"]').click()`);
  await page.eval(frames);
  await page.key('p');
  for (const t of tiles) {
    await page.click(t);
    await page.eval(frames);
  }
  await page.key('Escape');
  const claim = await page.eval(`game.view().civs[${civ}].claim`);
  need(tiles.every((t) => claim.includes(t)), `the claim takes the tiles painted into it (${tiles.join(', ')})`);
}

async function panelChecks(page) {
  await page.button('End turn');
  const civ = await page.eval('game.view().player');
  const cap = await page.eval(`game.view().civs[${civ}].capital`);
  const camp = await page.eval(`Object.values(game.view().units).find((u) => u.civ === ${civ} && u.kind === 'camp').id`);
  await selectKey(page, `unit:${camp}`, cap);
  const p = await page.panel();
  need(/'s army \d+$/.test(p?.name ?? ''), `the army's panel is named "${p?.name}"`);
  need(!!p?.doing, `the camp's panel has a doing line: "${p?.doing}"`);
  need(p.numbers.length >= 3 && p.numbers.every((n) => n.tip), 'the numbers are label–value pairs, each with a tooltip');
  need(p.reasons.length > 0, 'the camp lists its reasons');
  const labels = ['Move to…', 'Paint (P)', 'Unpaint (U)', 'Forage', 'Pillage', 'Resupply', 'Auto-forage', 'Auto-supply', 'Disband…'];
  const names = p.buttons.map((b) => b.label);
  for (const want of labels) need(names.some((n) => n.startsWith(want)), `the one button row has ${want}`);

  // Move to… arms a click (a crosshair, the tooltip's cost), and the click sets `dest`.
  const land = await page.eval(`(() => { const v = game.view(), L = game.layout(), m = game.map, cap = v.civs[${civ}].capital;
    const steps = (a, b) => { const dq = L.q[a] - L.q[b], dr = L.r[a] - L.r[b]; return Math.max(Math.abs(dq), Math.abs(dr), Math.abs(dq + dr)); };
    const mine = new Set(v.civs[${civ}].land);
    return [...mine].filter((t) => t !== cap && steps(t, cap) >= 2).sort((a, b) => steps(a, cap) - steps(b, cap) || a - b); })()`);
  need(land.length >= 2, 'the civ has land to march over');
  const target = land[0];
  await page.button('Move to…');
  await page.eval(frames);
  const armed = await page.panel();
  need(armed.buttons.find((b) => b.label === 'Move to…').pressed === 'true', 'Move to… shows as armed');
  need((await page.eval("document.body.dataset.armed")) === 'move', 'the click is armed to move');
  need((await page.eval("document.getElementById('map').style.cursor")) === 'crosshair', 'an armed click has a crosshair cursor');
  const tip = await page.tip(target);
  need(tip && tip.includes('Move here:'), `the armed tile's tooltip says "Move here: …" (${tip})`);
  await page.click(target);
  await page.eval(frames);
  need((await page.eval(`game.view().units[${camp}].dest`)) === target, 'Move to… then a click sets dest');
  need((await page.eval("document.body.dataset.armed")) === '', 'the armed click disarms after the click');

  // Right-click moves.
  const second = land.find((t) => t !== target) ?? target;
  await page.command(second);
  need((await page.eval(`game.view().units[${camp}].dest`)) === second, 'right-click moves the camp');
  need((await page.panel()).buttons.some((b) => b.label === 'Stop'), 'Stop shows while the camp marches');

  // Escape and a second press disarm Move to….
  await page.button('Move to…');
  await page.key('Escape');
  need((await page.eval("document.body.dataset.armed")) === '', 'Escape disarms Move to…');
  await page.button('Move to…');
  await page.button('Move to…');
  need((await page.eval("document.body.dataset.armed")) === 'move', 'a second press of Move to… stays armed');
  const next = await page.eval(`(() => { const m = game.map, t = game.view().units[${camp}].tile;
    return [...Array(6).keys()].map((d) => m.nb[t * 6 + d]).find((j) => j >= 0 && game.layout().terrain[j] && game.view().civs[${civ}].land.includes(j)); })()`);
  need(next != null, 'the camp has a free neighbour to march to');
  await page.click(next);
  await page.eval(frames);
  need((await page.eval(`game.view().units[${camp}].dest`)) === next, 'Move to… pressed twice, then a click on a neighbour, sets dest');

  // Painting: P and drag paint a zone, U unpaints.
  const nb = await page.eval(`(() => { const m = game.map, t = game.view().units[${camp}].tile, v = game.view();
    const ok = [...Array(6).keys()].map((d) => m.nb[t * 6 + d]).filter((j) => j >= 0 && game.layout().terrain[j] && v.civs[${civ}].land.includes(j) && !v.units[${camp}].territory.includes(j));
    return ok.slice(0, 2); })()`);
  need(nb.length === 2, 'the camp has two free neighbours to paint');
  const zone = () => page.eval(`game.view().units[${camp}].territory.length`);
  const z0 = await zone();
  await page.key('p');
  need((await page.eval("document.body.dataset.painting")) === 'paint', 'P arms painting a zone');
  await page.click(nb[0]);
  await page.eval(frames);
  need((await zone()) > z0, 'a click while painting adds the tile to the zone');
  await page.drag(nb[0], nb[1]);
  await page.eval(frames);
  const z1 = await zone();
  // The zone holds one tile a warrior, so a camp of two warriors holds two.
  const held = Math.floor(await page.eval(`game.view().units[${camp}].people`));
  need(z1 > z0 + 1 || z1 >= Math.min(3, held), `a drag paints the zone (${z0} → ${z1} tiles, ${held} warriors)`);
  await page.key('Escape');
  await page.key('u');
  need((await page.eval("document.body.dataset.painting")) === 'unpaint', 'U arms unpainting');
  await page.click(nb[0]);
  await page.eval(frames);
  need((await zone()) < z1, 'a click while unpainting takes the tile out of the zone');
  await page.key('Escape');

  // Each action applies, or is greyed with its reason.
  for (const label of ['Forage', 'Pillage', 'Resupply', 'Auto-forage', 'Auto-supply']) {
    const now = await page.panel();
    const b = now.buttons.find((x) => x.label.startsWith(label));
    if (!b) {
      fail(`no ${label} button`);
      continue;
    }
    if (b.disabled) need(now.refused?.includes(`${b.label}:`) && b.title, `${b.label} is greyed with its reason: "${b.title}"`);
    else {
      await page.button(label);
      await page.eval(frames);
      need((await page.eval("document.getElementById('error').textContent")) === '', `${b.label} applies`);
    }
  }

  // Disband… opens a count, from one to the warriors there are.
  const count = await page.stepper('Disband…', { n: 1 });
  need(count.max >= 1 && count.go, `Disband… opens a count to ${count.max}`);
  await page.eval(frames);
  need(!(await page.panel()).text.includes('Go'), 'Cancel closes the count');
  await page.shot(join(out, 'camp.png'), 1);
  for (const e of page.errors()) fail(`page error: ${e}`);
}

/** The hold: the army raises warriors through its own Raise… stepper until it has seven, the camp marches onto the
 *  nearest rival camp's post (its tile), the ring round it is painted, and turns end until the rival's
 *  line is cut by our army and its camp goes hungry. */
async function hold(page) {
  const WARRIORS = 7;
  const me = await page.eval('game.view().player');
  const cap = await page.eval(`game.view().civs[${me}].capital`);
  const mine = () => page.eval(`(() => { const u = Object.values(game.view().units).find((u) => u.civ === ${me} && u.kind === 'camp');
    return u && { id: u.id, tile: u.tile, people: u.people, dest: u.dest, hungry: u.hungry, pack: u.store.reduce((a, b) => a + b, 0), zone: u.territory, held: u.held }; })()`);
  // Raise warriors into the army at the capital through the army's own Raise… stepper; a refused count (greyed,
  // with its reason) ends a turn.
  await selectKey(page, `unit:${(await mine()).id}`, cap);
  let raised = null;
  let refusals = 0;
  for (let turn = 0; turn < 150 && (raised = await mine()).people < WARRIORS; turn++) {
    const r = await page.stepper('Raise…', { n: 1, option: 'warriors', go: true });
    if (!r.go) {
      refusals++;
      await page.button('End turn');
    }
  }
  console.log(JSON.stringify({ raised: raised.people, refusals, turn: Number((await page.data()).turn) }));
  if (raised.people < WARRIORS) throw new Error(`raised only ${raised.people} warriors through the stepper`);
  need(true, `the army's Raise… raises warriors to the camp (${raised.people})`);

  // The nearest rival camp at its post (not at its capital): the camp marches onto it with Move to….
  const plan = await page.eval(`(() => {
    const v = game.view(), L = game.layout(), map = game.map;
    const steps = (a, b) => { const dq = L.q[a] - L.q[b], dr = L.r[a] - L.r[b]; return Math.max(Math.abs(dq), Math.abs(dr), Math.abs(dq + dr)); };
    const m = Object.values(v.units).find((u) => u.civ === ${me} && u.kind === 'camp');
    const capitals = Object.values(v.civs).map((c) => c.capital);
    const rivals = Object.values(v.units).filter((u) => u.kind === 'camp' && u.civ !== ${me} && !capitals.includes(u.tile) && u.line)
      .sort((a, b) => steps(a.tile, m.tile) - steps(b.tile, m.tile));
    const r = rivals[0];
    if (!r) return null;
    const ring = [];
    for (let d = 0; d < 6; d++) { const j = map.nb[r.tile * 6 + d]; if (j >= 0 && map.land[j] && !capitals.includes(j)) ring.push(j); }
    return { rival: r.id, civ: r.civ, name: v.civs[r.civ].name, at: r.tile, ring };
  })()`);
  if (!plan) throw new Error('no rival camp at a post');
  // Fill the packs at the capital first, then march.
  const camp = await mine();
  await selectKey(page, `unit:${camp.id}`, cap);
  for (let turn = 0; turn < 30; turn++) {
    const full = await page.eval(`(() => { const u = game.view().units[${camp.id}]; return u.store.reduce((a, b) => a + b, 0) + 0.5 >= u.pack_cap; })()`);
    if (full) break;
    await page.button('End turn');
  }
  // The capital keeps five warriors of its own while the camp is away, raised from the civ's panel as an army of
  // their own: a capital with no army of its civ falls to a rival's.
  const HOME = 5;
  const home = () => page.eval(`Object.values(game.view().units).filter((u) => u.civ === ${me} && u.kind === 'camp' && u.id !== ${camp.id}).reduce((a, u) => a + u.people, 0)`);
  for (let k = 0; k < 20 && (await home()) < HOME; k++) {
    await selectKey(page, `civ:${me}`, cap);
    if (!(await page.stepper('Raise…', { n: 1, option: 'warriors', go: true })).go) await page.button('End turn');
  }
  await selectKey(page, `unit:${camp.id}`, cap);
  await page.button('Move to…');
  await page.click(plan.at);
  for (let turn = 0; turn < 30 && (await mine()).tile !== plan.at; turn++) await page.button('End turn');
  await selectKey(page, `unit:${camp.id}`, (await mine()).tile);
  need((await mine()).tile === plan.at, `the camp marches onto ${plan.name}'s post by Move to…`);
  await page.button('Auto-forage: on');

  // Paint the ring with P, a click a tile, and U's counterpart Escape to stop.
  await page.key('p');
  // A paint click redraws the panel, which may resize the map: wait for it, as a player sees it, before the next.
  for (const t of plan.ring) {
    await page.click(t);
    await page.eval(frames);
  }
  await page.key('Escape');
  const painted = await mine();
  need(painted.zone.length >= plan.ring.length + 1, `the ring is painted (zone ${painted.zone.length} tiles)`);

  // End turns until the rival's line is cut by our army and its camp is hungry.
  const rivalState = () => page.eval(`(() => { const u = game.view().units[${plan.rival}]; return u && { hungry: u.hungry, cut_at: !!u.cut_at, tile: u.tile, people: u.people }; })()`);
  const start = await rivalState();
  // With the fight on, a stack on a rival's post fights it there: the rival retreats or falls, which is
  // the hold's outcome too (build-4 draws the fight).
  let cut = false, hungry = false, fought = false, s = null;
  for (let turn = 0; turn < 25 && !(cut && hungry) && !fought; turn++) {
    await page.button('End turn');
    s = await rivalState();
    const text = (await page.eval("[...document.querySelectorAll('#feed li')].map((e) => e.textContent).join('\\n')"));
    cut = cut || text.includes("camp's line is cut by");
    hungry = hungry || (s && s.hungry > 0);
    fought = fought || !s || s.people < start.people - 1e-6 || s.tile !== start.tile;
  }
  need((cut && hungry) || fought, `the rival's line is cut by our army and its camp is hungry, or they fight (cut ${cut}, hungry ${hungry}, fought ${fought})`);
  if (s) await selectKey(page, `unit:${plan.rival}`, s.tile);
  await page.shot(join(out, 'hold.png'), 1);
  for (const e of page.errors()) fail(`page error: ${e}`);
}

/** The line home: a camp walks three steps out on its own land and its line feeds it there; past the reach of
 *  its line it goes hungry, and back at its post it is fed again. */
async function lineHome(page) {
  const civ = await page.eval('game.view().player');
  const cap = await page.eval(`game.view().civs[${civ}].capital`);
  const camp = await page.eval(`Object.values(game.view().units).find((u) => u.civ === ${civ} && u.kind === 'camp').id`);
  // The capital keeps a warrior of its own while the camp is away (a capital with no army of its civ falls to a rival's).
  await selectKey(page, `civ:${civ}`, cap);
  await page.stepper('Raise…', { n: 1, option: 'warriors', go: true });
  await selectKey(page, `unit:${camp}`, cap);
  const post = await page.eval(`(() => { const v = game.view(), L = game.layout(), cap = v.civs[${civ}].capital;
    const steps = (a, b) => { const dq = L.q[a] - L.q[b], dr = L.r[a] - L.r[b]; return Math.max(Math.abs(dq), Math.abs(dr), Math.abs(dq + dr)); };
    return v.civs[${civ}].land.filter((i) => i !== cap).sort((a, b) => Math.abs(steps(a, cap) - 3) - Math.abs(steps(b, cap) - 3) || a - b)[0]; })()`);
  await page.command(post);
  for (let turn = 0; turn < 8; turn++) await page.button('End turn');
  const at = () => page.eval(`(() => { const u = game.view().units[${camp}]; return { tile: u.tile, line: u.line && u.line.path.length, cut_off: u.cut_off, hungry: u.hungry }; })()`);
  let s = await at();
  need(s.tile === post, `the camp walks ${post} three steps out on its own land`);
  need(s.line > 0 && !s.cut_off, `its line home feeds it there (${s.line} steps)`);
  await page.shot(join(out, 'camp-line.png'), 1);

  // Past the reach of its line: the nearest land no rival holds, seven or more steps out.
  const far = await page.eval(`(() => { const v = game.view(), L = game.layout(), cap = v.civs[${civ}].capital;
    const steps = (a, b) => { const dq = L.q[a] - L.q[b], dr = L.r[a] - L.r[b]; return Math.max(Math.abs(dq), Math.abs(dr), Math.abs(dq + dr)); };
    const rival = new Set(Object.entries(v.civs).filter(([id]) => +id !== ${civ}).flatMap(([, c]) => c.land));
    return [...Array(L.q.length).keys()].filter((i) => steps(i, cap) >= 7 && !rival.has(i)).sort((a, b) => steps(a, cap) - steps(b, cap) || a - b).slice(0, 40); })()`);
  let gone = null;
  for (const tile of far) {
    await page.command(tile);
    if (await page.eval(`game.view().units[${camp}].dest === ${tile}`)) {
      gone = tile;
      break;
    }
  }
  need(gone !== null, 'a tile past the reach to march the camp to');
  for (let turn = 0; turn < 20 && (s = await at()).hungry === 0; turn++) await page.button('End turn');
  need(s.hungry > 0, `past its reach the camp goes hungry (${s.hungry} turns)`);
  await page.shot(join(out, 'camp-hungry.png'), 1);

  // Back at its post, it is fed again.
  await page.command(post);
  for (let turn = 0; turn < 20 && !((s = await at()).tile === post && s.hungry === 0 && !s.cut_off); turn++) await page.button('End turn');
  need(s.tile === post && s.hungry === 0 && !s.cut_off, 'back at its post the camp is fed again');
  for (const e of page.errors()) fail(`page error: ${e}`);
}

{
  const page = await open('');
  try {
    await stage(page, SPEC);
    await paintClaim(page, [indexOf(-5, 0), indexOf(-5, 1)]);
    await panelChecks(page);
  } finally {
    await page.close();
  }
}
{
  const page = await open('');
  try {
    await stage(page, SPEC);
    await paintClaim(page, [indexOf(-5, 0), indexOf(-5, 1)]);
    await lineHome(page);
  } catch (e) {
    fail(e.stack ?? String(e));
  } finally {
    await page.close();
  }
}
{
  const page = await open('');
  try {
    await stage(page, HOLD_SPEC);
    await hold(page);
  } catch (e) {
    fail(e.stack ?? String(e));
  } finally {
    await page.close();
  }
}
process.exitCode = failed ? 1 : 0;
