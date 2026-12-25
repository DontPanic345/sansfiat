// The Tests screen (#546): the stage tests core lists, one of them watched on its map and held to its
// holds. Start's Tests button opens the list; the list has every test by name, the first named
// scout-crosses-a-pass with its claim. Choosing ring-starves-an-army draws its map (not blank), turn 0 of 9, every
// hold pending; Step moves it a turn; Again and Play run it to the end: Passed, every hold held, and the page's state
// says passed. A copy of it with its surrender hold moved from turn 9 to turn 8 fails at turn 8 and the result names
// that hold. Writes tests-list.png, tests-ring-passed.png and tests-ring-failed.png to --out.
//   node www/play/tests.mjs [--out DIR]
import { mkdirSync, mkdtempSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { open } from '../play.mjs';

const args = process.argv.slice(2);
const at = args.indexOf('--out');
const out = resolve(at >= 0 ? args[at + 1] : mkdtempSync(join(tmpdir(), 'play-tests-')));
mkdirSync(out, { recursive: true });

let failed = false;
const need = (ok, msg) => {
  if (!ok) {
    console.error(`tests: ${msg}`);
    failed = true;
  } else console.log(`ok      ${msg}`);
};
const frames = 'new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))';
// The share of the map's canvas that differs from its background corner, sampled.
const DRAWN = `(() => { const c = document.getElementById('tests-map'); const d = c.getContext('2d').getImageData(0, 0, c.width, c.height).data;
  const bg = [d[0], d[1], d[2]]; let diff = 0, n = 0;
  for (let i = 0; i < d.length; i += 4 * 9) { n++; if (d[i] !== bg[0] || d[i + 1] !== bg[1] || d[i + 2] !== bg[2]) diff++; }
  return diff / n; })()`;
const HOLDS = `[...document.querySelectorAll('#tests-holds li')].map((li) => li.dataset.state)`;
const NAMES = [
  'scout-crosses-a-pass',
  'scout-slips-a-fresh-zone',
  'ring-starves-an-army',
  'zones-meet-and-skirmish',
  'zone-blocks-a-march',
  'entrenched-camp-holds',
  'ringed-army-breaks-out',
  'siege-and-fall',
  'army-takes-and-cuts-a-claim',
  'settlement-founded-and-fed',
  'line-finds-another-store',
  'army-wins-a-clan',
  'nobody-wins-a-shared-home',
  'herd-grows-to-its-grass',
  'herder-holds-wide-land',
  'animals-widen-a-line',
  'horsemen-outmarch-walkers',
  'gift-at-a-settlement',
  'beer-is-not-eaten',
  'feast-draws-a-clan',
  'a-dry-feast-loses-its-clan',
  'rival-land-cuts-a-route',
  'route-walks-round-rival-land',
  'trading-makes-no-goods',
];
const TEST = 'ring-starves-an-army';
// The ring's surrender hold: by turn 9.
const SURRENDER = 4;

const page = await open('');
try {
  // Start's Tests button opens the list.
  await page.button('Tests');
  await page.until("document.body.dataset.screen === 'tests'");
  need((await page.eval('game.tests().map((t) => t.name)')).join() === NAMES.join(), 'the list holds every test in order');

  // ?tests&pace: the list, and the pace a played turn takes (20 ms, so a whole test plays in seconds).
  await page.goto('?tests&pace=20');
  await page.until("document.body.dataset.screen === 'tests'");
  const rows = await page.eval("[...document.querySelectorAll('#tests-rows .test-row')].map((b) => b.dataset.test)");
  need(rows.join() === NAMES.join(), `the list shows a row a test, the first ${NAMES[0]} (${rows.join(', ')})`);
  const claim = await page.eval(`document.querySelector('#tests-rows .test-row[data-test="${NAMES[0]}"] span').textContent`);
  need(claim === (await page.eval('game.tests()[0].claim')) && claim.length > 0, `the first row has its claim: "${claim}"`);
  await page.shot(join(out, 'tests-list.png'), 1);

  // Choosing the ring: its map is drawn, turn 0, every hold pending.
  const ring = await page.eval(`game.tests().find((t) => t.name === '${TEST}')`);
  const turns = ring.turns;
  await page.eval(`document.querySelector('[data-test="${TEST}"]').click()`);
  await page.eval(frames);
  need(await page.eval(`!document.getElementById('tests-open').hidden && document.getElementById('tests-name').textContent === '${TEST}'`), `choosing ${TEST} opens it`);
  need((await page.eval(DRAWN)) > 0.2, 'its map is drawn (its canvas is not blank)');
  need((await page.eval("document.getElementById('tests-turn').textContent")) === `0 of ${turns}`, `it reads 0 of ${turns} at the start`);
  const holds = await page.eval(HOLDS);
  need(holds.length === ring.holds.length && holds.every((s) => s === 'pending'), `all ${holds.length} holds are pending at the start`);

  // Step: one turn.
  await page.button('Step');
  await page.eval(frames);
  need((await page.eval('game.testState().turn')) === 1, 'after Step it is turn 1');

  // Again starts it afresh; Play runs it to the end.
  await page.button('Again');
  await page.eval(frames);
  need((await page.eval('game.testState().turn')) === 0, 'Again starts the test at turn 0');
  await page.button('Play');
  await page.until("document.body.dataset.testDone === 'true'", 60_000);
  await page.eval(frames);
  const passed = await page.eval('game.testState()');
  need(passed.passed === true && passed.holds.every((h) => h.state === 'held'), `played through, ${TEST} passes: every hold is held`);
  need((await page.eval("document.getElementById('tests-result').textContent")) === 'Passed', 'the result reads Passed');
  need((await page.eval(HOLDS)).every((s) => s === 'held'), 'every hold on the screen is held');
  need((await page.eval("document.getElementById('tests-play').textContent")) === 'Play', 'Play is Play again once the test is done');
  await page.shot(join(out, 'tests-ring-passed.png'), 1);

  // The pack animals' and the horsemen's tests play to their pass too.
  for (const name of ['animals-widen-a-line', 'horsemen-outmarch-walkers']) {
    await page.goto('?tests&pace=20');
    await page.until("document.body.dataset.screen === 'tests'");
    await page.eval(`document.querySelector('[data-test="${name}"]').click()`);
    await page.button('Play');
    await page.until("document.body.dataset.testDone === 'true'", 60_000);
    const s = await page.eval('game.testState()');
    need(s.passed === true && s.holds.every((h) => h.state === 'held'), `played through, ${name} passes`);
  }
  await page.goto('?tests&pace=20');
  await page.until("document.body.dataset.screen === 'tests'");
  await page.eval(`document.querySelector('[data-test="${TEST}"]').click()`);

  // A copy with the surrender hold moved from turn 9 to turn 8 fails at turn 8 and names the hold.
  await page.eval(`(() => { const t = game.tests().find((x) => x.name === '${TEST}'); const c = JSON.parse(t.json);
    c.holds[${SURRENDER}].by = 8; game.test(c); })()`);
  await page.eval(frames);
  await page.button('Play');
  await page.until("document.body.dataset.testDone === 'true'", 60_000);
  await page.eval(frames);
  const failedState = await page.eval('game.testState()');
  const hold = failedState.holds[SURRENDER];
  need(failedState.passed === false && hold.state === 'failed' && hold.turn === 8, `the copy fails: its surrender hold at turn ${hold.turn}, ${hold.state}`);
  need(/^by turn 8: /.test(hold.words), `the failed hold names its words: "${hold.words}"`);
  const result = await page.eval("document.getElementById('tests-result').textContent");
  need(result === `Failed: ${hold.words} at turn 8`, `the result reads the hold and its turn: "${result}"`);
  need((await page.eval(HOLDS))[SURRENDER] === 'failed', 'the failed hold is marked failed on the screen');
  await page.shot(join(out, 'tests-ring-failed.png'), 1);

  need(page.errors().length === 0, `the page has no errors${page.errors().length ? `: ${page.errors().join('; ')}` : ''}`);
} finally {
  await page.close();
}
if (failed) process.exit(1);
console.log(`ok: screenshots in ${out}`);
