// P11: plays the two new stage tests on the page's Tests screen, then a copy of army-wins-a-clan with its army swapped for a scout.
import { readFileSync } from 'node:fs';
import { open } from 'file:///D:/lab/grade-648/engine/www/play.mjs';
const out = 'D:/lab/grade-648/page/tests';
const page = await open('?tests');
const list = await page.eval('game.tests().map((t) => t.name)');
console.log('Tests screen lists:', list.join(', '));
await page.shot(`${out}/tests-list.png`, 0.5);
const play = async (which, name) => {
  await page.eval(`game.test(${JSON.stringify(which)})`);
  await page.until("document.getElementById('tests-play') && !document.getElementById('tests-play').disabled");
  await page.eval(`document.getElementById('tests-play').click()`);
  await page.until("document.body.dataset.testDone === 'true'", 60000);
  const s = await page.eval('game.testState()');
  const result = await page.eval("document.getElementById('tests-result').textContent");
  const holds = await page.eval("[...document.querySelectorAll('#tests-holds li')].map((l) => l.textContent.trim())");
  const err = await page.eval("document.getElementById('tests-error')?.textContent");
  console.log(`\n== ${name}: turn ${s.turn} of ${s.turns}, passed ${s.passed}\nresult line: ${result}\n${err ? 'error: ' + err + '\n' : ''}holds:\n  ${holds.join('\n  ')}`);
  await page.shot(`${out}/${name}.png`, 0.5);
};
await play('army-wins-a-clan', 'army-wins-a-clan');
await play('nobody-wins-a-shared-home', 'nobody-wins-a-shared-home');
const t = JSON.parse(readFileSync('D:/lab/grade-648/engine/core/stage/army-wins-a-clan.json', 'utf8'));
t.scouts = t.armies.map((a) => ({ civ: a.civ, at: a.at, pack: 40 }));
t.armies = [];
t.orders = t.orders.map((o) => (o.order.unit?.camp != null ? { ...o, order: { ...o.order, unit: { scout: o.order.unit.camp } } } : o));
await play(t, 'army-wins-a-clan-scout-copy');
await page.close();
