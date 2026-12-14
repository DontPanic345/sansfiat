// P11: the scout copy with its army facts read as scout facts, so only the clan facts can fail.
import { readFileSync } from 'node:fs';
import { open } from 'file:///D:/lab/grade-648/engine/www/play.mjs';
const out = 'D:/lab/grade-648/page/tests';
const page = await open('?tests');
const t = JSON.parse(readFileSync('D:/lab/grade-648/engine/core/stage/army-wins-a-clan.json', 'utf8'));
const strip = (f) => (f.all ? { all: f.all.filter((x) => !x.armyAt && !(x.not && x.not.armyAt)).map(strip) } : f);
for (const h of t.holds) { if (h.fact) h.fact = strip(h.fact); if (h.end) h.end = strip(h.end); }
t.scouts = t.armies.map((a) => ({ civ: a.civ, at: a.at, pack: 40 }));
t.armies = [];
t.orders = t.orders.map((o) => (o.order.unit?.camp != null ? { ...o, order: { ...o.order, unit: { scout: o.order.unit.camp } } } : o));
await page.eval(`game.test(${JSON.stringify(t)})`);
await page.until("document.getElementById('tests-play') && !document.getElementById('tests-play').disabled");
await page.eval(`document.getElementById('tests-play').click()`);
await page.until("document.body.dataset.testDone === 'true'", 60000);
const s = await page.eval('game.testState()');
const result = await page.eval("document.getElementById('tests-result').textContent");
const holds = await page.eval("[...document.querySelectorAll('#tests-holds li')].map((l) => l.textContent.trim())");
const err = await page.eval("document.getElementById('tests-error')?.textContent");
console.log(`== scout copy, clan facts only: turn ${s.turn} of ${s.turns}, passed ${s.passed}\nresult line: ${result}\n${err ? 'error: ' + err + '\n' : ''}holds:\n  ${holds.join('\n  ')}`);
await page.shot(`${out}/army-wins-a-clan-scout-copy3.png`, 0.5);
await page.close();
