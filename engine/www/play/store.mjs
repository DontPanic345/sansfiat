// The store on the page: after a turn that levied, gave, fed an army, raised and spoiled, Came in and Spent name each
// amount and add up to the store's change; with less than an army and a gift both want, the army eats first and the
// gift takes what is left. Exits non-zero when any of these is missing.   node www/play/store.mjs [--out DIR]
import { mkdirSync, mkdtempSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { open } from '../play.mjs';
import { marks, plains, stage } from '../play-stage.mjs';

const args = process.argv.slice(2);
const at = args.indexOf('--out');
const out = resolve(at >= 0 ? args[at + 1] : mkdtempSync(join(tmpdir(), 'play-store-')));
mkdirSync(out, { recursive: true });

let failed = false;
const need = (ok, msg) => {
  console[ok ? 'log' : 'error'](`${ok ? 'ok      ' : 'store: '}${msg}`);
  if (!ok) failed = true;
};
const panelRows = async (page) => Object.fromEntries((await page.panel()).numbers.map((n) => [n.label, n.value]));

const R = 8;
const food = ['A', 'c', 'v'].flatMap((mark) => [0, 1, 2, 3].map((good) => ({ at: { mark }, good, amount: 40 })));
const spec = (store, armyPeople) => ({
  map: plains(R),
  marks: marks(R, { A: [-4, 0], B: [4, 0], c: [-4, 1], v: [-3, 0] }),
  civs: [{ mark: 'A' }, { mark: 'B' }],
  people: 14,
  lead: 0,
  clans: [
    { home: { mark: 'c' }, tiles: [{ mark: 'c' }], people: 8, civ: 0, market: 0 },
    { home: { mark: 'v' }, tiles: [{ mark: 'v' }], people: 6, market: 0 },
  ],
  food,
  armies: [{ civ: 0, at: { mark: 'A' }, people: armyPeople, pack: 0 }],
  stores: [{ civ: 0, food: store }],
});

/** The food in a store, its amounts in the two rows, and their sum with signs. */
const foodNow = (page, me) => page.eval(`game.view().civs[${me}].store.slice(0, 6).reduce((a, b) => a + b, 0)`);
const amounts = (text) => (text === 'nothing' ? [] : text.split(' · ').map((s) => { const m = /^(.*) (\d+\.\d)$/.exec(s); return { cause: m[1], x: Number(m[2]) }; }));

const page = await open('');
try {
  await stage(page, spec(60, 4));
  const me = await page.eval('game.view().player');
  const cap = await page.eval(`game.view().civs[${me}].capital`);
  await page.select(cap, 'civ');
  const before = await foodNow(page, me);
  const raised = await page.stepper('Raise…', { n: 1, option: 'warriors', go: true });
  need(raised.go, 'a warrior is raised from the store');
  await page.button('End turn');
  const rows = await panelRows(page);
  console.log(`      Store: ${rows.Store} | Came in: ${rows['Came in']} | Spent: ${rows.Spent}`);
  const came = amounts(rows['Came in']);
  const spent = amounts(rows.Spent);
  for (const cause of ['levy']) need(came.some((a) => a.cause === cause), `Came in names ${cause}`);
  for (const cause of ['gift', 'army', 'raise', 'spoiled']) need(spent.some((a) => a.cause === cause), `Spent names ${cause}`);
  const change = (await foodNow(page, me)) - before;
  const said = came.reduce((a, r) => a + r.x, 0) - spent.reduce((a, r) => a + r.x, 0);
  need(Math.abs(said - change) <= 0.05 * (came.length + spent.length), `the rows add up to the store's change (${said.toFixed(2)} and ${change.toFixed(2)})`);
  need(rows.Store.includes('last turn'), 'the Store row gives its change');
  await page.shot(join(out, 'store.png'), 1);

  // Keep 0, a gift of 10 and a hungry army on a store with less than both.
  await stage(page, spec(6, 4));
  const led = await page.eval('game.view().player');
  const home = await page.eval(`game.view().civs[${led}].capital`);
  await page.select(home, 'civ');
  for (let k = 0; k < 40 && (await page.eval(`game.view().civs[${led}].keep`)) > 0; k++) await page.button('Keep −1');
  for (let k = 0; k < 20 && (await page.eval(`game.view().civs[${led}].gift`)) < 10; k++) await page.button('Gift +1');
  const army = () => page.eval(`Object.values(game.view().units).find((u) => u.civ === ${led} && u.kind === 'camp')`);
  await page.button('End turn');
  const tight = await panelRows(page);
  console.log(`      Spent: ${tight.Spent} | Gift: ${tight.Gift}`);
  const gave = amounts(tight.Spent).find((a) => a.cause === 'gift')?.x ?? 0;
  need(amounts(tight.Spent).some((a) => a.cause === 'army'), 'the army is fed from the store');
  need((await army()).hungry === 0, 'the army did not go hungry');
  need(gave < 9.9, `the gift of 10 gave only the rest (${gave})`);
  for (const e of page.errors()) need(false, `page error: ${e}`);
} catch (e) {
  need(false, e.stack ?? String(e));
} finally {
  await page.close();
}
process.exitCode = failed ? 1 : 0;
