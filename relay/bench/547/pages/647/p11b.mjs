import { open } from 'file:///D:/lab/grade-647/engine/www/play.mjs';
const out = 'D:/lab/grade-647/page/';
const frames = 'new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)))';
const page = await open('');
const log = (...a) => console.log(...a);
try {
  await page.button('Tests');
  await page.until("document.body.dataset.screen === 'tests'");
  await page.goto('?tests&pace=20');
  await page.until("document.body.dataset.screen === 'tests'");
  const tests = await page.eval('game.tests().map((t) => ({name: t.name, claim: t.claim, turns: t.turns}))');
  log('TESTS', JSON.stringify(tests.map((t) => t.name)));
  await page.shot(out + 'p11-tests-list.png', 1);
  for (const name of []) {
    log('CLAIM', name, tests.find((t) => t.name === name)?.claim);
    await page.eval(`document.querySelector('[data-test="${name}"]').click()`);
    await page.eval(frames);
    await page.button('Play');
    await page.until("document.body.dataset.testDone === 'true'", 120000);
    await page.eval(frames);
    const s = await page.eval('game.testState()');
    log('RESULT', name, s.passed, await page.eval("document.getElementById('tests-result').textContent"), JSON.stringify(s.holds.map((h) => h.state)));
    await page.shot(out + `p11-${name}.png`, 1);
  }
  // The copy: the army swapped for a scout of the same civ at the same mark.
  const copy = await page.eval(`(() => { const t = game.tests().find((x) => x.name === 'army-wins-a-clan'); const c = JSON.parse(t.json);
    c.name = 'army-wins-a-clan-scout-copy';
    c.scouts = c.armies.map((a) => ({ civ: a.civ, at: a.at, pack: 20 }));
    c.armies = [];
    const flat=[]; for (const h of c.holds) { const f=h.fact||h.end; if (f && f.all) { for (const x of f.all) flat.push(h.fact?{at:h.at,fact:x}:{end:x}); } else flat.push(h); } c.holds=flat; let s = JSON.stringify(c).replace(/\\{"camp":0\\}/g, '{"scout":0}').replace(/"armyAt"/g, '"scoutAt"');
    return s; })()`);
  log('COPY', copy.slice(0, 200));
  await page.eval(`game.test(${copy})`);
  await page.eval(frames);
  await page.button('Play');
  await page.until("document.body.dataset.testDone === 'true'", 120000);
  await page.eval(frames);
  const s = await page.eval('game.testState()');
  log('COPYRESULT', s.passed, await page.eval("document.getElementById('tests-result').textContent"));
  log('COPYHOLDS', JSON.stringify(s.holds.map((h) => ({ state: h.state, turn: h.turn, words: h.words }))));
  await page.shot(out + 'p11-scout-copy-split.png', 1);
  log('ERRORS', JSON.stringify(page.errors()));
} finally {
  await page.close();
}
