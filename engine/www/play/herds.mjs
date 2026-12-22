// Herds, on the page (#550, build-4): a staged game, its led civ's clan of four on an island of plains with no field
// ground. The clan's herding share starts at none: its notch takes herding up, the feed has its
// herding line and a click on it selects the clan. Then the clan's panel has a Herd row whose count equals
// `game.inspect`'s and changes over turns; the civ's Living row has a herding part and its parts add up; the herds
// layer draws on the clan's land, and View → Herds turns it off and back on with the stock unchanged. Writes
// herds-on.png, herds-off.png and herds-restored.png (the herder selected, the same view) and herds-civ.png to --out.
//   node www/play/herds.mjs [--out DIR]
import { mkdirSync, mkdtempSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { open } from '../play.mjs';
import { grid, marks, stage } from '../play-stage.mjs';

const args = process.argv.slice(2);
const at = args.indexOf('--out');
const out = resolve(at >= 0 ? args[at + 1] : mkdtempSync(join(tmpdir(), 'play-herds-')));
mkdirSync(out, { recursive: true });

/** Turns to play before the clan takes up herding. */
const CAP = 30;

let failed = false;
const fail = (msg) => {
  console.error(`herds: ${msg}`);
  failed = true;
};
const need = (ok, msg) => {
  if (!ok) fail(msg);
  else console.log(`ok      ${msg}`);
};
const frames = 'new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))';
const numberOf = (panel, label) => panel?.numbers.find((n) => n.label === label);
/** How many pixels differ between two snapshots by more than a few levels in some channel. */
const differing = (a, b) => {
  let n = 0;
  for (let k = 0; k < a.length; k += 4) if (Math.max(...[0, 1, 2].map((c) => Math.abs(a[k + c] - b[k + c]))) > 8) n++;
  return n;
};

// Radius 10, all sea but two islets for the civs' capitals (A and B) and an island of plains, two steps about P, where
// the clan of four lives with a little game, fruit and fish on every tile. No market is in its reach, as in the engine's
// herd tests: its walk to one eats the whole turn.
const R = 10;
const P = [0, 1];
const dist = (q, r) => Math.max(Math.abs(q), Math.abs(r), Math.abs(q + r));
const island = [];
for (let q = -2; q <= 2; q++) for (let r = -2; r <= 2; r++) if (dist(q, r) <= 2) island.push([P[0] + q, P[1] + r]);
const at2 = Object.fromEntries(island.map((t, k) => [String.fromCharCode(97 + k), t]));
const home = Object.keys(at2).find((k) => at2[k][0] === P[0] && at2[k][1] === P[1]);
const SPEC = {
  map: grid(R, (q, r) => (dist(q - P[0], r - P[1]) <= 2 || dist(q + 8, r) <= 1 || dist(q - 8, r) <= 1 ? '.' : '~')),
  marks: marks(R, { A: [-8, 0], B: [8, 0], ...at2 }),
  civs: [{ mark: 'A' }, { mark: 'B' }],
  people: 6,
  lead: 0,
  food: Object.keys(at2).flatMap((m) => [0, 2, 3].map((good) => ({ at: { mark: m }, good, amount: 1 }))),
  clans: [{ home: { mark: home }, tiles: Object.keys(at2).map((mark) => ({ mark })), people: 4, civ: 0 }],
};

const page = await open('');
try {
  await stage(page, SPEC);
  const me = await page.eval('game.view().player');
  const id = await page.eval(`(() => { const v = game.view(); return Object.values(v.clans).find((c) => c.civ === ${me} && c.id !== v.civs[${me}].clan).id; })()`);
  const clanView = () => page.eval(`game.view().clans[${id}]`);

  // The feed's herding line selects the clan.
  const itemOf = () => page.eval(`(() => { const f = game.feed.items.filter((i) => i.kind === 'clanHerding' && i.clan === ${id}); return f.length ? f[f.length - 1].id : null; })()`);
  let turns = 0;
  while ((await itemOf()) === null && turns < CAP) {
    await page.button('End turn');
    turns++;
  }
  const item = await itemOf();
  need(item !== null, `the feed holds clan ${id}'s clanHerding line (${turns} turns played)`);
  if (item === null) process.exit(1);
  await page.eval(`document.querySelector('#feed li[data-id="${item}"] button').click()`);
  await page.eval(frames);
  await page.until('!game.map.anim', 5000);
  need((await page.data()).selected === `clan:${id}`, `a click on the clanHerding line selects clan ${id}`);

  // The panel's Herd row, over turns, against inspect.
  const counts = [];
  for (let k = 0; k < 6; k++) {
    const panel = await page.panel();
    const row = numberOf(panel, 'Herd');
    const m = /^([\d.]+) animals · land carries ([\d.]+)$/.exec(row?.value ?? '');
    need(m !== null, `turn +${turns}: the clan's panel has a Herd row (${row?.value ?? 'none'})`);
    const stock = await page.eval(`game.inspect('#${id}').state.store[5]`);
    if (m) need(Math.abs(Number(m[1]) - stock) <= 0.05 + 1e-9, `its count is inspect's stock (${m[1]} against ${stock.toFixed(3)})`);
    counts.push(m?.[1]);
    if (k === 5) break;
    for (let t = 0; t < 2; t++) await page.button('End turn');
    turns += 2;
  }
  need(new Set(counts).size > 1, `the count changes over turns (${counts.join(', ')})`);
  const panel = await page.panel();
  const c = await clanView();
  need(/^Keeps a herd; /.test(panel.doing), `the doing line says it keeps a herd (${panel.doing})`);
  need(numberOf(panel, 'Lives by')?.value === 'herding', `it lives by herding (${numberOf(panel, 'Lives by')?.value})`);
  const food = c.store.slice(0, 6).reduce((a, b) => a + b, 0) - c.herd.animals;
  const store = numberOf(panel, 'Store');
  need(!store || Math.abs(parseFloat(store.value) - food) <= 0.005 + 1e-9, `the Store row leaves the herd out (${store?.value ?? 'no row'}, larder ${food.toFixed(2)})`);

  // The layer is on by default and draws on the clan's land; View → Herds turns it off and back on.
  const drawn = await page.eval(`import('./map/layers/herds.js').then((h) => h.marks(game.map.model, game.map).filter((m) => m.clan === ${id}).map((m) => m.tile))`);
  need(drawn.length > 0 && drawn.every((i) => c.territory.includes(i)), `its beasts stand on its territory (${drawn.length} on ${[...new Set(drawn)].join(', ')})`);
  need(await page.eval("game.map.on.herds === true && document.getElementById('v-herds').checked"), 'the herds layer is on, and its View box is checked');
  const snap = () =>
    page.eval(`(() => {
      const c = document.getElementById('map');
      return Array.from(c.getContext('2d').getImageData(0, 0, c.width, c.height).data);
    })()`);
  const stock = () => page.eval(`game.inspect('#${id}').state.store[5]`);
  const toggle = async () => {
    await page.eval("document.getElementById('v-herds').click()");
    await page.eval(frames);
    await page.eval(frames);
  };
  const before = await stock();
  const on = await snap();
  await page.shot(join(out, 'herds-on.png'), 1);
  await toggle();
  need(await page.eval("game.map.on.herds === false && !document.getElementById('v-herds').checked"), 'View → Herds turns the layer off');
  const off = await snap();
  await page.shot(join(out, 'herds-off.png'), 1);
  const gone = differing(on, off);
  need(gone >= 15, `the layer draws on the map (${gone} pixels differ with it off)`);
  await toggle();
  need(differing(on, await snap()) === 0, 'View → Herds turns it back on, as it was');
  await page.shot(join(out, 'herds-restored.png'), 1);
  need((await stock()) === before, `the stock is unchanged by the toggle (${before.toFixed(3)} animals)`);

  // The civ's Living row.
  await page.eval(`document.querySelector('#chips button[data-civ="${me}"]').click()`);
  await page.eval(frames);
  const living = numberOf(await page.panel(), 'Living');
  const m = /^gathering (\d+) · farming (\d+) · herding (\d+) · in the army (\d+)$/.exec(living?.value ?? '');
  need(m !== null, `the civ's panel has a Living row (${living?.value ?? 'none'})`);
  if (m) {
    const [g, f, h, a] = m.slice(1).map(Number);
    const civ = await page.eval(`(() => { const c = game.view().civs[${me}]; return { people: c.people, army: c.living.army, herding: c.living.herding }; })()`);
    need(civ.herding > 0 && h > 0, `its herders are counted (${civ.herding.toFixed(2)} people)`);
    need(Math.abs(g + f + h + a - (civ.people + civ.army)) <= 2, `the Living parts (${g} + ${f} + ${h} + ${a}) add up to its people and army (${(civ.people + civ.army).toFixed(2)})`);
  }
  await page.shot(join(out, 'herds-civ.png'), 1);
} finally {
  for (const e of page.errors()) fail(`page error: ${e}`);
  await page.close();
}
if (failed) process.exit(1);
console.log(`ok      herds: the page shows the herder's herd, its row and the layer (${out})`);
